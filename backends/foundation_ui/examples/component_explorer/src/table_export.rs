//! Stream comma-separated values (CSV) for the stock sample to a client destination.

pub(crate) const TITLES: [&str; 45] = [
    "ID",
    "Market",
    "Name",
    "Symbol",
    "Chg",
    "Chg%",
    "Volume",
    "Turnover",
    "Market Cap",
    "TTM",
    "5m Ranking",
    "60d Ranking",
    "Year Chg%",
    "Bid",
    "Bid Vol",
    "Ask",
    "Ask Vol",
    "Open",
    "Prev Close",
    "High",
    "Low",
    "Turnover Rate",
    "Rise Rate",
    "Amplitude",
    "P/E",
    "P/B",
    "Volume Ratio",
    "Bid Ask Ratio",
    "Latest Pre Close",
    "Latest Post Close",
    "Pre Mkt Cap",
    "Pre Mkt%",
    "Pre Mkt Chg",
    "Post Mkt Cap",
    "Post Mkt%",
    "Post Mkt Chg",
    "Float Cap",
    "Shares",
    "Float Shares",
    "5d Ranking",
    "10d Ranking",
    "30d Ranking",
    "120d Ranking",
    "250d Ranking",
    "Price",
];

/// This description generates the same records on both hosts.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Snapshot {
    pub rows: usize,
    pub extra: usize,
    pub descending: bool,
    pub swapped: bool,
    pub revision: u32,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            rows: 5000,
            extra: 0,
            descending: false,
            swapped: false,
            revision: 0,
        }
    }
}

impl Snapshot {
    pub fn columns(&self) -> usize {
        TITLES.len() + self.extra
    }
    pub fn source(&self, position: usize) -> usize {
        match position {
            1 if self.swapped => 2,
            2 if self.swapped => 1,
            p if p + 1 == self.columns() => 44,
            p if p >= 44 => p + 1,
            p => p,
        }
    }
    pub fn key(&self, index: usize) -> usize {
        if self.descending {
            self.rows - index
        } else {
            index + 1
        }
    }
    pub fn position(&self, key: usize) -> usize {
        if self.descending {
            self.rows - key
        } else {
            key - 1
        }
    }
    pub fn title(source: usize) -> String {
        TITLES.get(source).map_or_else(
            || format!("Column {}", source - 44),
            std::string::ToString::to_string,
        )
    }
    pub fn value(&self, key: usize, source: usize) -> String {
        let (market, name, symbol) = match key % 4 {
            1 => ("US", "Oak, Inc.", "OAK"),
            2 => ("HK", "Harbor", "HBR"),
            3 => ("US", "Atlas", "ATL"),
            _ => ("SG", "River", "RVR"),
        };
        let quote = (key as u64 * 13 + source as u64 * 7 + u64::from(self.revision)) % 10000;
        match source {
            0 => key.to_string(),
            1 => market.to_owned(),
            2 => name.to_owned(),
            3 => format!("{symbol}.{market}"),
            4 | 32 | 35 => format!("{:+}.{:02}", (quote % 11) as i32 - 5, quote % 100),
            5 | 12 | 21..=23 | 31 | 34 => format!("{}.{:02}%", quote % 10, quote % 100),
            6..=9 | 14 | 16 | 30 | 33 | 36..=38 => format!("{}", quote * 1000),
            10 | 11 | 39..=43 => quote.to_string(),
            45.. => "--".to_owned(),
            _ => format!("{}.{:02}", quote / 100, quote % 100),
        }
    }

    pub fn token(&self) -> String {
        format!(
            "stock-export:{}",
            serde_json::to_string(self).expect("Encode numeric stock settings")
        )
    }
}

#[cfg(feature = "desktop")]
pub use desktop::{configure, Destination, TableExport};

#[cfg(feature = "desktop")]
mod desktop {
    use super::Snapshot;
    use foundation_context::Ctx;
    use foundation_ui_native::desktop::LaunchAssets;
    use std::{
        io::{self, Write},
        sync::Arc,
    };

    /// A desktop destination opens a new file for a single export.
    pub trait Destination: Send + Sync {
        /// Open a fresh output stream.
        ///
        /// # Errors
        /// Return the destination error if the file cannot be created.
        fn create(&self) -> io::Result<Box<dyn Write + Send>>;
    }

    /// The local host supplies this service through its context.
    pub struct TableExport(pub Arc<dyn Destination>);

    fn field(writer: &mut dyn Write, value: &str) -> io::Result<()> {
        if value.contains([',', '"', '\r', '\n']) {
            write!(writer, "\"{}\"", value.replace('"', "\"\""))
        } else {
            writer.write_all(value.as_bytes())
        }
    }

    impl TableExport {
        /// Check the model before opening a file. Write one field at a time.
        ///
        /// # Errors
        /// Report invalid settings, creation failures, write failures or flush failures.
        #[expect(
            clippy::unused_async,
            clippy::unused_async_trait_impl,
            reason = "The export callback requires a future. The local destination writes synchronously when the caller polls it."
        )]
        pub async fn export(&self, value: String) -> Result<(), String> {
            let invalid = "Invalid stock export settings";
            let model: Snapshot =
                serde_json::from_str(value.strip_prefix("stock-export:").ok_or(invalid)?)
                    .map_err(|_| invalid)?;
            if !(matches!(model.rows, 10000 | 1_000_000)
                || (100..=6000).contains(&model.rows) && matches!(model.rows % 200, 0 | 100))
                || !matches!(model.extra, 0 | 4 | 8 | 16 | 32)
                || model.token() != value
            {
                return Err(invalid.to_owned());
            }
            self.write(&model).map_err(|e| e.to_string())
        }

        fn write(&self, model: &Snapshot) -> io::Result<()> {
            let mut output = io::BufWriter::new(self.0.create()?);
            for line in 0..=model.rows {
                for column in 0..model.columns() {
                    if column > 0 {
                        output.write_all(b",")?;
                    }
                    let source = model.source(column);
                    let value = if line == 0 {
                        Snapshot::title(source)
                    } else {
                        model.value(model.key(line - 1), source)
                    };
                    field(&mut output, &value)?;
                }
                output.write_all(b"\r\n")?;
            }
            output.flush()
        }
    }

    /// Register the local destination for a successful stock export in either delivery mode.
    #[must_use]
    pub fn configure(assets: LaunchAssets, ctx: Ctx) -> LaunchAssets {
        let write = move |value: String| {
            let service = ctx.get::<TableExport>();
            async move {
                let service =
                    service.ok_or("Set the export directory with EWE_EXPLORER_EXPORT_DIR")?;
                service.export(value).await
            }
        };
        assets
            .with_export("stock-export", write.clone())
            .with_export("gallery-stock-export", write)
    }
}
