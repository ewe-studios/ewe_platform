//! Check validation and destination calls through the public table export service.

use component_explorer::table_export::{Destination, TableExport};
use foundation_core::valtron::valtron_test;
use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct Output {
    create_calls: usize,
    bytes: Vec<u8>,
}

#[derive(Clone, Default)]
struct RecordingDestination(Arc<Mutex<Output>>);

impl Destination for RecordingDestination {
    fn create(&self) -> io::Result<Box<dyn Write + Send>> {
        self.0.lock().unwrap().create_calls += 1;
        Ok(Box::new(self.clone()))
    }
}

impl Write for RecordingDestination {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn assert_rejected_without_creation(request: &str) {
    let destination = RecordingDestination::default();
    let service = TableExport(Arc::new(destination.clone()));
    {
        let output = destination.0.lock().unwrap();
        assert_eq!(output.create_calls, 0);
        assert!(output.bytes.is_empty());
    }

    let result = service.export(request.to_owned()).await;

    assert!(result.is_err(), "Reject invalid export request {request}");
    let output = destination.0.lock().unwrap();
    assert_eq!(
        output.create_calls, 0,
        "An invalid export must not call the destination to create a file"
    );
    assert!(
        output.bytes.is_empty(),
        "An invalid export must not write bytes"
    );
}

// Protect the destination from unrecognized requests.
// Check rejection before the service opens or writes the output.
#[valtron_test]
async fn unknown_export_cannot_create_a_file() {
    assert_rejected_without_creation("unknown").await;
}

// Protect the destination from an export above the supported row limit.
// Check a request for one row above the limit.
#[valtron_test]
async fn export_above_row_limit_cannot_create_a_file() {
    assert_rejected_without_creation(
        r#"stock-export:{"rows":1000001,"extra":0,"descending":false,"swapped":false,"revision":0}"#,
    )
    .await;
}

// Confirm that the recorder observes creation and writes on the real service path.
// Check one create call and the contents of a valid 100-row export.
#[valtron_test]
async fn valid_export_creates_a_file_and_writes_rows() {
    let destination = RecordingDestination::default();
    let service = TableExport(Arc::new(destination.clone()));
    let request =
        r#"stock-export:{"rows":100,"extra":0,"descending":false,"swapped":false,"revision":0}"#;

    service.export(request.to_owned()).await.unwrap();

    let output = destination.0.lock().unwrap();
    assert_eq!(output.create_calls, 1);
    let csv = std::str::from_utf8(&output.bytes).unwrap();
    let mut lines = csv.lines();
    assert!(lines.next().unwrap().starts_with("ID,Market,Name,Symbol,"));
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("1,US,\"Oak, Inc.\",OAK.US,")
    );
    assert_eq!(lines.count(), 99);
}
