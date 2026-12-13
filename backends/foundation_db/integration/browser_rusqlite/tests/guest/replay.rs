//! Deliver an old owner's reply while the successor waits for a cursor.

use foundation_db::{QueryStore, RusqliteStore, StorageError, StorageResult};
use futures_lite::StreamExt;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{
    js_sys::{Array, Object, Promise, Reflect},
    JsFuture,
};
use web_sys::{BroadcastChannel, MessageEvent};

use super::{failure, open, require};

const CHANNEL: &str = "foundation-db:worker:SqliteWorker:contract";

pub(super) fn binding_error(value: &JsValue) -> StorageError {
    failure(&format!("Observe a browser message: {value:?}"))
}

async fn receive(channel: &BroadcastChannel, property: &'static str) -> Result<JsValue, JsValue> {
    let mut listener = None;
    let promise = Promise::new(&mut |resolve, reject| {
        let callback = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            let data = event.data();
            if data.is_object() {
                let result = match Reflect::get(&data, &property.into()) {
                    Ok(value) if !value.is_undefined() => {
                        resolve.call1(&JsValue::UNDEFINED, &value)
                    }
                    Err(error) => reject.call1(&JsValue::UNDEFINED, &error),
                    Ok(_) => return,
                };
                assert!(result.is_ok(), "Resolve the broker fixture event.");
            }
        });
        channel.set_onmessage(Some(callback.as_ref().unchecked_ref()));
        listener = Some(callback);
    });
    let result = JsFuture::from(promise).await;
    channel.set_onmessage(None);
    drop(listener);
    result
}

pub(super) async fn generation() -> Result<JsValue, JsValue> {
    let channel = BroadcastChannel::new(CHANNEL)?;
    channel.post_message(&"Discover".into())?;
    let owner = receive(&channel, "Owner").await?;
    channel.close();
    Ok(owner)
}

async fn inject(channel: &BroadcastChannel, old_owner: &JsValue) -> Result<(), JsValue> {
    let request = receive(channel, "Run").await?.dyn_into::<Array>()?;
    let address = request.get(0);
    let active = Reflect::get(&address, &"generation".into())?;
    if active == *old_owner || !old_owner.is_string() {
        return Err("Expected two different worker generations.".into());
    }
    // Keep the live client and sequence. Change only the owner generation.
    if !Reflect::set(&address, &"generation".into(), old_owner)? {
        return Err("Cannot change the fixture generation.".into());
    }
    let packet = Object::new();
    let reply = Array::of3(&address, &"Error".into(), &"stale reply".into());
    if !Reflect::set(&packet, &"Reply".into(), &reply)? {
        return Err("Cannot create the stale reply.".into());
    }
    channel.post_message(&packet)?;
    // The discovery response confirms that the channel processes the earlier message.
    channel.post_message(&"Discover".into())?;
    if receive(channel, "Owner").await? != active {
        return Err("The worker changes during the replay.".into());
    }
    Ok(())
}

pub(super) async fn verify(db: &RusqliteStore, old_owner: &JsValue) -> StorageResult<()> {
    let peer = open().await?;
    let channel = BroadcastChannel::new(CHANNEL).map_err(|err| binding_error(&err))?;
    let mut held = db.query("SELECT 1 UNION ALL SELECT 2", &[]).await?;
    require(
        held.next().await.transpose()?.is_some(),
        "Cannot hold a cursor for the stale reply.",
    )?;
    let mut update = std::pin::pin!(peer.execute("UPDATE writes SET value = value + 1", &[]));
    require(
        futures_lite::future::poll_once(&mut update).await.is_none(),
        "The write bypassed a held cursor.",
    )?;
    inject(&channel, old_owner)
        .await
        .map_err(|err| binding_error(&err))?;
    require(
        futures_lite::future::poll_once(&mut update).await.is_none(),
        "The caller accepted the old reply.",
    )?;
    drop(held);
    require(update.await? == 1, "The caller lost the current reply.")?;
    channel.close();
    peer.close().await
}
