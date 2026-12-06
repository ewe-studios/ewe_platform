//! Compile-fail: `&mut Ctx` is not a supported `#[task]` first argument.
use foundation_macros::task;

#[task]
fn bad_ctx_mut_ref(ctx: &mut Ctx, state: u32) -> Option<(u32, TaskStatus<u32, ()>)> {
    let _ = ctx;
    None
}

fn main() {}
