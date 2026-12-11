use std::sync::Arc;
use std::time::Duration;

use foundation_context::{Ctx, MonotonicClock};
use foundation_nativeapis::ipc::{
    join, BytesMessage, Label, LabelOp, MemoryRegion, Message, Options, Selector,
};

#[test]
fn forwards_large_message_and_shared_memory_to_both_endpoints() {
    let bus = format!("com.ewe.test.mach-forward.{}", std::process::id());
    let timeout = Some(Duration::from_secs(5));
    let join_endpoint = |label, controller| {
        let options = Options::new(&bus, Label::new(label)).controller_affinity(controller);
        join::<BytesMessage, BytesMessage>(
            options,
            timeout,
            Ctx::fixed(Arc::new(MonotonicClock::new())),
        )
        .expect("join Mach message bus")
    };

    let (_controller, _controller_receiver) = join_endpoint("controller", true);
    let (sender, _sender_receiver) = join_endpoint("sender", false);
    let (_first, mut first_receiver) = join_endpoint("first", false);
    let (_second, mut second_receiver) = join_endpoint("second", false);

    let mut region = MemoryRegion::new(4096).expect("allocate shared region");
    region.map(..).expect("map shared region")[..4].copy_from_slice(b"Mach");
    let data = vec![0x2A; 8193];
    let mut message = Message::new(
        Selector::multicast(LabelOp::True),
        BytesMessage {
            format: 1,
            data: data.clone(),
        },
    );
    message.memory_regions.push(region);
    sender.send(message).expect("send message");

    for receiver in [&mut first_receiver, &mut second_receiver] {
        let mut message = receiver.recv(timeout).expect("receive forwarded message");
        assert_eq!(message.payload.format, 1);
        assert_eq!(message.payload.data, data);
        assert_eq!(message.memory_regions.len(), 1);
        let memory = message.memory_regions[0]
            .map(..)
            .expect("map forwarded region");
        assert_eq!(&memory[..4], b"Mach");
    }
}
