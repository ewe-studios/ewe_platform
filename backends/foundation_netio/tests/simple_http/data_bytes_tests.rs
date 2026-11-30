//! The `SendSafeBody` to `SimpleBody` conversion must not loop on a retry.
//!
//! WHY: the conversion used `DataBytesIterator`, which absorbs `Data::Retry` in
//! a loop. A wasm response body reports `Data::Retry` until the JavaScript event
//! loop runs, so one poll could never return and the Worker burned its CPU
//! budget (issue #1375).
//!
//! WHAT: a stream that reports one retry, then one chunk. Converting it must
//! surface the retry as an error after exactly one poll.
//!
//! HOW: the converted `SimpleBody::Stream` is pulled once and the source's poll
//! count is checked.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use foundation_core::extensions::result_ext::BoxedError;
use foundation_core::io::readers::Data;
use foundation_netio::shared::http::{SendSafeBody, SimpleBody};

/// One `Data::Retry`, then one chunk.
struct RetryThenBytes {
    polls: Arc<AtomicUsize>,
    retried: bool,
}

impl Iterator for RetryThenBytes {
    type Item = Result<Data, BoxedError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.polls.fetch_add(1, Ordering::SeqCst);
        if self.retried {
            Some(Ok(Data::Bytes(b"late".to_vec())))
        } else {
            self.retried = true;
            Some(Ok(Data::Retry))
        }
    }
}

#[test]
fn simple_body_conversion_reports_a_retry_without_looping() {
    let polls = Arc::new(AtomicUsize::new(0));
    let body = SendSafeBody::Stream(Some(Box::new(RetryThenBytes {
        polls: Arc::clone(&polls),
        retried: false,
    })));

    let converted = SimpleBody::from(body);
    let SimpleBody::Stream(Some(mut stream)) = converted else {
        panic!("a stream body must stay a stream: {converted:?}");
    };

    let first = stream.next().expect("the retry is one item");
    assert!(
        first.is_err(),
        "the retry must be visible as an error, not absorbed: {first:?}"
    );
    assert_eq!(
        polls.load(Ordering::SeqCst),
        1,
        "the conversion must poll the source once, not run past the retry"
    );
}
