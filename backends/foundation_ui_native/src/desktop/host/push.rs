//! Deliver local frame pushes to the window that owns the core.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use gpui::{Context, Task, Window};

use super::{verify_reply_frame, DesktopError, DesktopUpdate, NativeCore, Surface};
use crate::FrameListener;

struct Listener {
    frames: PipeSender<Vec<u8>>,
    overflow: Arc<AtomicBool>,
}

impl FrameListener for Listener {
    fn on_frame(&self, frame: Vec<u8>) {
        if self
            .frames
            .try_send(frame)
            .is_err_and(|error| error.is_full())
        {
            self.overflow.store(true, Ordering::Release);
            let _closed = self.frames.close();
        }
    }
}

pub(super) struct MountedPushes {
    core: Arc<NativeCore>,
    listener: Arc<dyn FrameListener>,
    receiver: PipeReceiver<Vec<u8>>,
    _task: Task<()>,
}

impl Drop for MountedPushes {
    fn drop(&mut self) {
        discard_pending(&self.receiver);
        self.core.detach_desktop_listener(&self.listener);
    }
}

pub(super) fn attach(
    core: Arc<NativeCore>,
    capacity: usize,
    window: &Window,
    cx: &mut Context<Surface>,
) -> Option<MountedPushes> {
    let (frames, receiver) = Pipe::with_depth(capacity);
    let overflow = Arc::new(AtomicBool::new(false));
    let listener: Arc<dyn FrameListener> = Arc::new(Listener {
        frames,
        overflow: Arc::clone(&overflow),
    });
    if !core.attach_desktop_listener(Arc::clone(&listener)) {
        return None;
    }
    let task_core = Arc::clone(&core);
    let task_listener = Arc::clone(&listener);
    let task_receiver = receiver.clone();
    let limits = *core.limits();
    let task = cx.spawn_in(window, async move |surface, cx| {
        let result = async {
            let mut cursor = None::<u64>;
            while let Some(bytes) = task_receiver.receive().await {
                if overflow.load(Ordering::Acquire) {
                    return Err(failure("The local desktop update queue is full"));
                }
                let frame = verify_reply_frame(bytes, &limits)?;
                let header = frame.view();
                let sequence = header.sequence_id();
                if header.stream_id() != 0
                    || sequence == 0
                    || cursor.is_some_and(|previous| previous.checked_add(1) != Some(sequence))
                {
                    return Err(failure("The local desktop update is out of sequence"));
                }
                let update = DesktopUpdate::from_frame(&frame, &limits)?;
                let Ok(applied) = surface.update_in(cx, |surface, window, cx| {
                    surface.apply_update(update, None, window, cx)?;
                    cx.notify();
                    Ok::<(), DesktopError>(())
                }) else {
                    return Ok(());
                };
                applied?;
                cursor = Some(sequence);
            }
            if overflow.load(Ordering::Acquire) {
                return Err(failure("The local desktop update queue is full"));
            }
            Ok(())
        }
        .await;
        // Close before detaching so a producer with an earlier queued callback cannot retain frames.
        discard_pending(&task_receiver);
        task_core.detach_desktop_listener(&task_listener);
        if let Err(error) = result {
            let _closed_surface = surface.update_in(cx, |surface, _, cx| {
                surface.error = Some(error.to_string());
                cx.notify();
            });
        }
    });
    Some(MountedPushes {
        core,
        listener,
        receiver,
        _task: task,
    })
}

fn discard_pending(receiver: &PipeReceiver<Vec<u8>>) {
    let _closed = receiver.close();
    while receiver.try_recv().is_ok() {}
}

fn failure(detail: &str) -> DesktopError {
    DesktopError::Window {
        detail: detail.into(),
    }
}
