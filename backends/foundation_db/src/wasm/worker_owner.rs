//! A browser handle elects one worker owner for each named resource.
//! Only that owner can dispatch requests. Each reply identifies its original owner.

use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    rc::Rc,
};

use async_channel::{Receiver, Sender};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/wasm/worker_owner.js")]
extern "C" {
    #[derive(Clone)]
    type Bridge;
    #[wasm_bindgen(catch, js_name = openBridge)]
    fn open_bridge(
        module: &str,
        adapter: &str,
        options: JsValue,
        notify: JsValue,
    ) -> Result<Bridge, JsValue>;
    #[wasm_bindgen(method, catch)]
    async fn ready(this: &Bridge) -> Result<(), JsValue>;
    #[wasm_bindgen(method)]
    fn accept(this: &Bridge);
    #[wasm_bindgen(method, catch)]
    fn broadcast(this: &Bridge, message: JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn run(this: &Bridge, body: JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(method)]
    fn credit(this: &Bridge, more: bool);
    #[wasm_bindgen(method)]
    fn alarm(this: &Bridge, delay: u32) -> i32;
    #[wasm_bindgen(method)]
    fn release(this: &Bridge);
    #[wasm_bindgen(method, catch)]
    async fn finish(this: &Bridge) -> Result<(), JsValue>;
    #[wasm_bindgen(method)]
    fn abort(this: &Bridge);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout(id: i32);
}

struct Alarm(i32);
impl Drop for Alarm {
    fn drop(&mut self) {
        clear_timeout(self.0);
    }
}

type ResultValue = Result<JsValue, JsValue>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Address {
    generation: String,
    client: String,
    sequence: u32,
}

#[derive(Debug, Serialize, Deserialize)]
enum Message {
    Discover,
    Owner(String),
    Run(
        Address,
        u32,
        u32,
        #[serde(with = "serde_wasm_bindgen::preserve")] JsValue,
    ),
    Credit(Address, bool),
    Reply(
        Address,
        Status,
        #[serde(with = "serde_wasm_bindgen::preserve")] JsValue,
    ),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Status {
    Row,
    Done,
    Error,
}

struct Job {
    address: Address,
    body: JsValue,
    idle: u32,
    timer: Option<Alarm>,
    cancelled: bool,
}

#[derive(Clone)]
pub(super) struct WorkerOwner(Rc<RefCell<State>>);

struct State {
    bridge: Bridge,
    client: String,
    generation: String,
    sequence: u32,
    pending: HashMap<u32, Sender<ResultValue>>,
    queue: VecDeque<Job>,
    active: Option<Job>,
    closing: bool,
    failure: Option<JsValue>,
    lock: u32,
    idle: u32,
    capacity: usize,
}

pub(super) struct Reply {
    owner: WorkerOwner,
    receiver: Receiver<ResultValue>,
    first: RefCell<Option<(JsValue, Sender<ResultValue>)>>,
    address: Address,
}

pub(super) async fn connect(
    module: &str,
    adapter: &str,
    options: JsValue,
    caller: &str,
    lock: u32,
    idle: u32,
    capacity: usize,
) -> Result<WorkerOwner, JsValue> {
    let weak = Rc::new(RefCell::new(std::rc::Weak::<RefCell<State>>::new()));
    let callback = Rc::clone(&weak);
    let notify = Closure::wrap(Box::new(move |kind: String, value: JsValue| {
        if let Some(owner) = callback.borrow().upgrade() {
            let mut state = owner.borrow_mut();
            if let Err(error) = state.notify(&kind, value) {
                state.fail(error);
            }
        }
    }) as Box<dyn FnMut(String, JsValue)>);
    let bridge = open_bridge(module, adapter, options, notify.into_js_value())?;
    let state = Rc::new(RefCell::new(State {
        bridge: bridge.clone(),
        client: caller.into(),
        generation: String::new(),
        sequence: 0,
        pending: HashMap::new(),
        queue: VecDeque::new(),
        active: None,
        closing: false,
        failure: None,
        lock,
        idle,
        capacity,
    }));
    weak.replace(Rc::downgrade(&state));
    state.borrow().broadcast(&Message::Discover)?;
    if let Err(err) = bridge.ready().await {
        bridge.abort();
        return Err(err);
    }
    Ok(WorkerOwner(state))
}

impl WorkerOwner {
    pub(super) fn request(&self, body: JsValue) -> Result<Reply, JsValue> {
        let mut state = self.0.borrow_mut();
        state.available()?;
        state.sequence = state
            .sequence
            .checked_add(1)
            .ok_or("The request counter is full.")?;
        let address = Address {
            client: state.client.clone(),
            generation: state.generation.clone(),
            sequence: state.sequence,
        };
        // One row and a terminal error can arrive before the caller reads again.
        let (sender, receiver) = async_channel::bounded(2);
        Ok(Reply {
            owner: self.clone(),
            address,
            receiver,
            first: RefCell::new(Some((body, sender))),
        })
    }

    pub(super) async fn close(&self) -> Result<(), JsValue> {
        let bridge = {
            let mut state = self.0.borrow_mut();
            if !state.closing {
                if state.generation != state.client {
                    for sequence in state.pending.keys() {
                        let address = Address {
                            client: state.client.clone(),
                            generation: state.generation.clone(),
                            sequence: *sequence,
                        };
                        state.broadcast(&Message::Credit(address, false))?;
                    }
                }
                state.closing = true;
                state.invalidate();
                for job in state.queue.drain(..).collect::<Vec<_>>() {
                    state.reply(job.address, Status::Error, "The owner is closing.".into())?;
                }
                if state.generation == state.client {
                    if let Some(job) = state.active.as_mut() {
                        job.timer = None;
                        job.cancelled = true;
                        state.bridge.credit(false);
                    } else {
                        state.bridge.release();
                    }
                } else {
                    state.bridge.abort();
                }
            }
            state.bridge.clone()
        };
        bridge.finish().await
    }
}

impl Reply {
    pub(super) async fn next(&self) -> ResultValue {
        {
            let mut state = self.owner.0.borrow_mut();
            state.available()?;
            let address = self.address.clone();
            if let Some((body, sender)) = self.first.take() {
                if address.generation != state.generation {
                    return Err("The owner changed before dispatch.".into());
                }
                if state.pending.len() >= state.capacity {
                    return Err("queue-full".into());
                }
                state.pending.insert(address.sequence, sender);
                let request = Message::Run(address, state.lock, state.idle, body);
                state.send(request)?;
            } else if state.pending.contains_key(&address.sequence) {
                state.send(Message::Credit(address, true))?;
            }
        }
        self.receiver
            .recv()
            .await
            .map_err(|_| JsValue::from_str("The worker reply channel closed."))?
    }
}

impl Drop for Reply {
    fn drop(&mut self) {
        let mut state = self.owner.0.borrow_mut();
        if state.pending.remove(&self.address.sequence).is_some() {
            if let Err(error) = state.send(Message::Credit(self.address.clone(), false)) {
                tracing::warn!(?error, "Cancel the worker request");
            }
        }
    }
}

impl State {
    fn available(&self) -> Result<(), JsValue> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.closing {
            return Err("The worker is closed.".into());
        }
        Ok(())
    }

    fn fail(&mut self, error: JsValue) {
        self.failure = Some(error);
        self.queue.clear();
        self.active = None;
        self.invalidate();
        self.bridge.abort();
    }

    fn invalidate(&mut self) {
        for (_, sender) in self.pending.drain() {
            if let Err(error) = sender.try_send(Err("uncertain".into())) {
                tracing::trace!(%error, "The caller no longer waits for the worker");
            }
        }
    }

    fn install(&mut self, generation: String) {
        if self.generation != generation {
            self.invalidate();
            self.generation = generation;
            self.bridge.accept();
        }
    }

    fn broadcast(&self, message: &Message) -> Result<(), JsValue> {
        self.bridge
            .broadcast(serde_wasm_bindgen::to_value(message)?)
    }

    fn send(&mut self, message: Message) -> Result<(), JsValue> {
        if self.generation == self.client {
            self.receive(message)
        } else {
            self.broadcast(&message)
        }
    }

    fn reply(&mut self, address: Address, status: Status, value: JsValue) -> Result<(), JsValue> {
        let local = address.client == self.client;
        let message = Message::Reply(address, status, value);
        if local {
            self.receive(message)
        } else {
            self.broadcast(&message)
        }
    }

    fn receive(&mut self, message: Message) -> Result<(), JsValue> {
        let owner = self.generation == self.client;
        match message {
            Message::Discover if owner && !self.closing => {
                self.broadcast(&Message::Owner(self.client.clone()))?;
            }
            Message::Owner(id) if !owner => self.install(id),
            Message::Reply(address, status, value)
                if address.client == self.client && address.generation == self.generation =>
            {
                let sequence = address.sequence;
                if let Some(sender) = self.pending.get(&sequence) {
                    let result = if status == Status::Error {
                        Err(value)
                    } else {
                        Ok(value)
                    };
                    if let Err(err) = sender.try_send(result) {
                        tracing::trace!(%err, "The caller drops the worker reply");
                    }
                    if status != Status::Row {
                        self.pending.remove(&sequence);
                    }
                }
            }
            Message::Run(address, lock, idle, body)
                if owner && address.generation == self.client =>
            {
                if self.closing {
                    return self.reply(address, Status::Error, "The owner is closing.".into());
                }
                if self.queue.len()
                    + usize::from(self.active.as_ref().is_some_and(|job| !job.cancelled))
                    >= self.capacity
                {
                    return self.reply(address, Status::Error, "queue-full".into());
                }
                self.queue.push_back(Job {
                    address,
                    body,
                    idle,
                    timer: self.active.as_ref().map(|_| Alarm(self.bridge.alarm(lock))),
                    cancelled: false,
                });
                self.drain()?;
            }
            Message::Credit(address, more) if owner && address.generation == self.client => {
                if let Some(job) = self.active.as_mut().filter(|job| job.address == address) {
                    job.timer = None;
                    if job.cancelled {
                        return Ok(());
                    }
                    job.cancelled = !more;
                    self.bridge.credit(more);
                } else if !more {
                    self.queue.retain(|job| job.address != address);
                }
            }
            _ => {} // Ignore messages for another caller or an earlier owner.
        }
        Ok(())
    }

    fn drain(&mut self) -> Result<(), JsValue> {
        if self.active.is_none() {
            if self.closing {
                self.bridge.release();
            } else if let Some(mut job) = self.queue.pop_front() {
                job.timer = None;
                self.bridge.run(std::mem::take(&mut job.body))?;
                self.active = Some(job);
            }
        }
        Ok(())
    }

    fn timeout(&mut self, id: i32) -> Result<(), JsValue> {
        let due = |job: &Job| job.timer.as_ref().is_some_and(|alarm| alarm.0 == id);
        if let Some(job) = self.active.as_mut().filter(|job| due(job)) {
            job.timer = None;
            job.cancelled = true;
            let address = job.address.clone();
            self.bridge.credit(false);
            return self.reply(address, Status::Error, "expired".into());
        }
        if let Some(index) = self.queue.iter().position(due) {
            if let Some(job) = self.queue.remove(index) {
                return self.reply(job.address, Status::Error, "timeout".into());
            }
        }
        Ok(())
    }

    fn notify(&mut self, kind: &str, value: JsValue) -> Result<(), JsValue> {
        match kind {
            "channel" => self.receive(serde_wasm_bindgen::from_value(value)?)?,
            "ready" => {
                self.install(self.client.clone());
                self.broadcast(&Message::Owner(self.client.clone()))?;
            }
            "timeout" => self.timeout(serde_wasm_bindgen::from_value(value)?)?,
            "fatal" => return Err(value),
            "row" => {
                let job = self.active.as_mut().ok_or("A row has no request.")?;
                if job.cancelled {
                    self.bridge.credit(false);
                } else {
                    job.timer = Some(Alarm(self.bridge.alarm(job.idle)));
                    let address = job.address.clone();
                    self.reply(address, Status::Row, value)?;
                }
            }
            "done" | "error" => {
                let job = self.active.take().ok_or("A result has no request.")?;
                if !job.cancelled {
                    let status = if kind == "done" {
                        Status::Done
                    } else {
                        Status::Error
                    };
                    self.reply(job.address, status, value)?;
                }
                self.drain()?;
            }
            _ => return Err("Unknown worker event.".into()),
        }
        Ok(())
    }
}
