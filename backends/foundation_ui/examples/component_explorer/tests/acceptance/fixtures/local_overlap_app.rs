//! Instrument the generated local dispatcher for the overlap verification.
#![cfg(all(feature = "web", target_family = "wasm"))]

use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_ui_runtime::action::{
    Action, ActionFuture, ActionRegistry, Context, Interaction, Origin, RawInteraction, Scope,
    TransportFuture,
};
use foundation_ui_wire::{MountSurface, WireLimits, read_frame};
use foundation_wasm_ui::actions::{self, LocalApp};
use std::{cell::Cell, rc::Rc, sync::Arc};
use wasm_bindgen::{closure::Closure, prelude::*};

struct BackgroundRefresh(Arc<ActionRegistry>);

impl Action<Vec<u8>> for BackgroundRefresh {
    type State = ();
    const NAME: &'static str = "overlap_background_refresh";

    fn origin() -> Option<Origin> {
        Some(Origin::Host)
    }

    fn scope() -> Scope {
        Scope::Web
    }

    fn call<'a>(&'a self, ctx: &'a Context, event: Interaction<(), Vec<u8>>) -> ActionFuture<'a> {
        let refresh = self
            .0
            .get(Origin::Host, "refresh_language_files", MountSurface::Web)
            .expect("The explorer registers its file refresh action");
        refresh.call_raw(
            ctx,
            RawInteraction {
                node_id: event.node_id,
                event_name: event.event_name,
                input_value: "".into(),
                state_body: None,
            },
        )
    }
}

struct Gate {
    files_first: Cell<bool>,
    file_waiting: Cell<bool>,
    language_waiting: Cell<bool>,
    file_open: PipeSender<()>,
    file_release: PipeReceiver<()>,
    language_open: PipeSender<()>,
    language_release: PipeReceiver<()>,
}

impl Gate {
    fn new() -> Self {
        let (file_open, file_release) = Pipe::with_depth(1);
        let (language_open, language_release) = Pipe::with_depth(1);
        Self {
            files_first: Cell::new(false),
            file_waiting: Cell::new(false),
            language_waiting: Cell::new(false),
            file_open,
            file_release,
            language_open,
            language_release,
        }
    }

    fn step(&self, name: &str) -> bool {
        match name {
            "hold-language" => {
                self.files_first.set(true);
                true
            }
            "file-waiting" => self.file_waiting.get(),
            "language-waiting" => self.language_waiting.get(),
            "release-files" => self.file_open.try_send(()).is_ok(),
            "release-language" => self.language_open.try_send(()).is_ok(),
            _ => false,
        }
    }

    fn hold(
        self: Rc<Self>,
        request: &[u8],
        action: TransportFuture<'static>,
    ) -> TransportFuture<'static> {
        let frame = read_frame(request, &WireLimits::default()).ok();
        let name = frame
            .as_ref()
            .and_then(|frame| frame.kind_as_frame_request())
            .and_then(|frame| frame.action())
            .and_then(|action| action.action());
        let hold_refresh = name == Some("host:overlap_background_refresh");
        let hold_language = self.files_first.get() && name == Some("host:change_language");
        Box::pin(async move {
            if hold_refresh {
                self.file_waiting.set(true);
                self.file_release
                    .receive()
                    .await
                    .expect("Release the local file producer");
            }
            let result = action.await;
            if hold_language {
                self.language_waiting.set(true);
                self.language_release
                    .receive()
                    .await
                    .expect("Release the rendered language reply");
            }
            result
        })
    }
}

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn ewe_ui_action_done(call: u64, reply: u64);
}

#[wasm_bindgen]
pub fn init_component_explorer() -> u32 {
    let Ok(ctx) = foundation_core::env::try_host() else {
        return 1;
    };
    component_explorer::install(&ctx);
    let Ok(mut actions) = component_explorer::registry::<false>() else {
        return 2;
    };
    let Ok(mut probe_actions) = component_explorer::registry::<false>() else {
        return 2;
    };
    let Ok(explorer) = component_explorer::registry::<false>() else {
        return 2;
    };
    let explorer = Arc::new(explorer);
    if actions
        .register(BackgroundRefresh(Arc::clone(&explorer)))
        .is_err()
        || probe_actions.register(BackgroundRefresh(explorer)).is_err()
    {
        return 2;
    }
    LocalApp::builder(ctx.clone(), actions).install();
    let dispatcher = Arc::new(
        LocalApp::builder(ctx, probe_actions)
            .build()
            .into_dispatcher(),
    );
    let gate = Rc::new(Gate::new());
    let controls = Rc::clone(&gate);
    let step = Closure::<dyn FnMut(String) -> bool>::new(move |name: String| controls.step(&name));
    if !js_sys::Reflect::set(&js_sys::global(), &"eweOverlap".into(), step.as_ref())
        .unwrap_or(false)
    {
        return 3;
    }
    step.forget();
    actions::install_action_bridge(
        move |bytes| Rc::clone(&gate).hold(bytes, dispatcher.clone().submit_owned(bytes)),
        |call, reply| unsafe { ewe_ui_action_done(call, reply) },
    );
    0
}
