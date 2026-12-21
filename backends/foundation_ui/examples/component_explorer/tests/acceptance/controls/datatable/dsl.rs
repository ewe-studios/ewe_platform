//! Replay the Given steps and verify the visible `DataTable` result.

use super::protocol::{Action, DataTablePanel, FileRecord, Report, Target};

#[derive(Clone, Copy)]
pub(super) struct Csv {
    pub record_count: usize,
    pub header_start: &'static str,
    pub header_end: Option<&'static str>,
    pub first_record_start: &'static str,
    pub last_record_start: &'static str,
}

#[derive(Clone, Copy)]
pub(super) enum Observation {
    FocusAccepted(bool),
    Selected(Target, bool),
    Visible(Target, bool),
    Text(Report, &'static str),
    TextContains(Report, &'static str),
    SaveText(Report),
    TextChanged(Report),
    FilePrecedes(FileRecord, FileRecord),
    ErrorContains(&'static str),
    EmptyExport,
    ExportMatches(Csv),
    ExportUnchanged,
}

#[derive(Clone, Copy)]
pub(super) enum Start {
    Catalog,

    Detail,
    NarrowPreview,
    DetailWithoutDestination,
    DetailWithDestination,
    PreviewWithoutDestination,
    PreviewWithDestination,
}

pub(super) struct Step {
    pub name: Option<&'static str>,
    pub action: Action,
    pub then: &'static [Observation],
}

pub(super) struct Example {
    pub start: Start,
    pub initial: &'static [Observation],
    pub steps: &'static [Step],
}

pub(super) struct DataTableSteps<'a, D> {
    driver: &'a mut D,
    saved_text: Option<String>,
    first_export: Option<Vec<u8>>,
}

impl<'a, D: DataTablePanel> DataTableSteps<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            saved_text: None,
            first_export: None,
        }
    }

    pub(super) async fn given(&mut self, example: &Example, prefix: &[Step]) {
        self.then(example.initial, None).await;
        for step in prefix {
            let result = self.when(step).await;
            self.then(step.then, result).await;
        }
    }

    pub(super) async fn when(&mut self, step: &Step) -> Option<bool> {
        self.driver.act(step.action).await
    }

    pub(super) async fn then(&mut self, observations: &[Observation], result: Option<bool>) {
        for observation in observations {
            match *observation {
                Observation::FocusAccepted(expected) => assert_eq!(result, Some(expected)),
                Observation::Selected(target, expected) => {
                    assert_eq!(
                        self.driver.selected(target).await,
                        Some(expected),
                        "{target:?}"
                    );
                }
                Observation::Visible(target, expected) => {
                    assert_eq!(self.driver.is_visible(target).await, expected, "{target:?}");
                }
                Observation::Text(report, expected) => {
                    assert_eq!(
                        self.driver.text(report).await.as_deref(),
                        Some(expected),
                        "{report:?}"
                    );
                }
                Observation::TextContains(report, expected) => {
                    let actual = self.driver.text(report).await;
                    assert!(
                        actual
                            .as_deref()
                            .is_some_and(|text| text.contains(expected)),
                        "{report:?}: {actual:?}"
                    );
                }
                Observation::SaveText(report) => {
                    self.saved_text = Some(
                        self.driver
                            .text(report)
                            .await
                            .expect("Read the current stock value"),
                    );
                }
                Observation::TextChanged(report) => {
                    assert!(self.saved_text.is_some(), "Save the value before refresh");
                    assert_ne!(
                        self.driver.text(report).await,
                        self.saved_text,
                        "{report:?}"
                    );
                }
                Observation::FilePrecedes(first, second) => {
                    assert!(
                        self.driver.file_precedes(first, second).await,
                        "{first:?} before {second:?}"
                    );
                }
                Observation::ErrorContains(expected) => {
                    let actual = self.driver.surface_error().await;
                    assert!(
                        actual
                            .as_deref()
                            .is_some_and(|error| error.contains(expected)),
                        "{actual:?}"
                    );
                }
                Observation::EmptyExport => {
                    assert_eq!(self.driver.export_bytes().await, [] as [u8; 0]);
                }
                Observation::ExportMatches(expected) => {
                    let bytes = self.driver.export_bytes().await;
                    let rows = std::str::from_utf8(&bytes)
                        .expect("Decode the export")
                        .lines()
                        .collect::<Vec<_>>();
                    assert_eq!(
                        rows.len(),
                        expected.record_count + 1,
                        "{:?}",
                        self.driver.surface_error().await
                    );
                    assert!(rows[0].starts_with(expected.header_start), "{}", rows[0]);
                    if let Some(end) = expected.header_end {
                        assert!(rows[0].ends_with(end), "{}", rows[0]);
                    }
                    assert!(
                        rows[1].starts_with(expected.first_record_start),
                        "{}",
                        rows[1]
                    );
                    let last = rows.last().expect("Read the last record");
                    assert!(last.starts_with(expected.last_record_start), "{last}");
                    self.first_export = Some(bytes);
                }
                Observation::ExportUnchanged => {
                    let first = self.first_export.as_ref().expect("Save the first export");
                    assert_eq!(&self.driver.export_bytes().await, first);
                }
            }
        }
    }
}
