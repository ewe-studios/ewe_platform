/// Throughput benchmark — sends messages of varying sizes and reports messages/sec.
///
/// Run `cargo run -p foundation_nativeapis --features ipc --example ipc_bench --release`.
#[cfg(all(target_os = "linux", feature = "ipc"))]
fn main() {
    use foundation_nativeapis::ipc::{
        self, BytesMessage, Label, LabelOp, Message, Options, Selector,
    };
    use std::{
        thread,
        time::{Duration, Instant},
    };

    let bus = format!(
        "com.ewe.bench.{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );

    let opts = Options::new(&bus, Label::new("bench")).controller_affinity(true);
    let (sender, mut receiver) = ipc::join::<BytesMessage, BytesMessage>(
        opts,
        Some(Duration::from_secs(5)),
        foundation_context::Ctx::host(),
    )
    .expect("join");

    println!("{:>10} {:>12} {:>14}", "msg size", "msgs/sec", "throughput");
    println!("{}", "-".repeat(40));

    for (msg_size, count) in [
        (16, 100_000),
        (64, 50_000),
        (1024, 10_000),
        (4096, 5_000),
        (16384, 1_000),
    ] {
        let payload_data = vec![0xABu8; msg_size];
        let s = sender.clone();
        let data = payload_data.clone();

        let send_handle = thread::spawn(move || {
            for _ in 0..count {
                let msg = Message::new(
                    Selector::multicast(LabelOp::True),
                    BytesMessage {
                        format: 0,
                        data: data.clone(),
                    },
                );
                s.send(msg).expect("send");
            }
        });

        let start = Instant::now();
        let mut delivered = 0;
        while delivered < count {
            match receiver.recv(Some(Duration::from_secs(10))) {
                Ok(_) => delivered += 1,
                Err(e) => {
                    eprintln!("recv error after {delivered}/{count}: {e:?}");
                    break;
                }
            }
        }
        let elapsed = start.elapsed().as_secs_f64();
        send_handle.join().expect("send thread");

        let msgs_sec = f64::from(delivered) / elapsed;
        let size = f64::from(u32::try_from(msg_size).expect("Benchmark sizes fit in u32"));
        let bytes_sec = msgs_sec * size;

        println!(
            "{:>10} {:>12.0} {:>12}/s",
            format_size(size),
            msgs_sec,
            format_size(bytes_sec.trunc()),
        );
    }
}

#[cfg(all(target_os = "linux", feature = "ipc"))]
fn format_size(bytes: f64) -> String {
    if bytes >= 1_048_576.0 {
        format!("{:.1}MB", bytes / 1_048_576.0)
    } else if bytes >= 1024.0 {
        format!("{:.1}KB", bytes / 1024.0)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(not(all(target_os = "linux", feature = "ipc")))]
fn main() {
    eprintln!("This example requires Linux and the 'ipc' feature.");
}
