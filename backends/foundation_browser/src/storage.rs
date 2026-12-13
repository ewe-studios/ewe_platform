//! Set up or change browser-origin data for a test.

use serde_json::json;

use crate::{Page, Result};

/// Storage and picker fixtures for the current page origin.
pub struct OriginStorage<'page> {
    page: &'page Page<'page>,
}

impl<'page> OriginStorage<'page> {
    pub(crate) fn new(page: &'page Page<'page>) -> Self {
        Self { page }
    }

    /// Count held and pending Web Locks across this origin, in that order.
    ///
    /// # Errors
    /// The browser does not support lock queries or cannot return the counts.
    pub fn lock_counts(&self) -> Result<(usize, usize)> {
        Ok(serde_json::from_value(self.page.eval(
            "navigator.locks.query().then(({held, pending}) => [held.length, pending.length])",
        )?)?)
    }

    /// Stream the resource at `url` into a file in the page's private storage.
    ///
    /// An empty directory name selects the storage root.
    ///
    /// # Errors
    /// The browser cannot fetch the resource or write the file.
    pub fn write_file_from_url(&self, directory: &str, file: &str, url: &str) -> Result<()> {
        let input = json!([directory, file, url]);
        self.page.eval(&format!(
            r"(async ([directory, file, url]) => {{
                const response = await fetch(url);
                if (!response.ok || !response.body) throw new Error('Cannot read the fixture resource');
                const root = await navigator.storage.getDirectory();
                const folder = directory
                    ? await root.getDirectoryHandle(directory, {{ create: true }})
                    : root;
                const handle = await folder.getFileHandle(file, {{ create: true }});
                await response.body.pipeTo(await handle.createWritable());
            }})({input})"
        ))?;
        Ok(())
    }

    /// Remove a file from the page's private storage.
    ///
    /// # Errors
    /// The browser cannot find or remove the file.
    pub fn remove_file(&self, directory: &str, file: &str) -> Result<()> {
        let input = json!([directory, file]);
        self.page.eval(&format!(
            r"(async ([directory, file]) => {{
                const root = await navigator.storage.getDirectory();
                const folder = await root.getDirectoryHandle(directory);
                await folder.removeEntry(file);
            }})({input})"
        ))?;
        Ok(())
    }

    /// Supply private file handles for the next call to the page's file picker.
    ///
    /// # Errors
    /// The browser cannot open the specified files.
    pub fn provide_picker_files(&self, directory: &str, files: &[&str]) -> Result<()> {
        let input = json!([directory, files]);
        self.page.eval(&format!(
            r"(async ([directory, files]) => {{
                const root = await navigator.storage.getDirectory();
                const folder = await root.getDirectoryHandle(directory);
                const handles = await Promise.all(files.map(name => folder.getFileHandle(name)));
                const pick = window.showOpenFilePicker;
                window.showOpenFilePicker = async () => {{
                    window.showOpenFilePicker = pick;
                    return handles;
                }};
            }})({input})"
        ))?;
        Ok(())
    }

    /// Supply a private directory handle for the next call to the page's directory picker.
    ///
    /// # Errors
    /// The browser cannot open the specified directory.
    pub fn provide_picker_directory(&self, directory: &str) -> Result<()> {
        let directory = json!(directory);
        self.page.eval(&format!(
            r"(async directory => {{
                const root = await navigator.storage.getDirectory();
                const handle = await root.getDirectoryHandle(directory);
                const pick = window.showDirectoryPicker;
                window.showDirectoryPicker = async () => {{
                    window.showDirectoryPicker = pick;
                    return handle;
                }};
            }})({directory})"
        ))?;
        Ok(())
    }

    /// Remove a text key from an existing `IndexedDB` store.
    ///
    /// Returns whether the record existed. The transaction commits before the method returns.
    ///
    /// # Errors
    /// The database or store is missing, or the browser cannot commit the change.
    pub fn delete_indexed_db_record(
        &self,
        database: &str,
        version: u32,
        store: &str,
        key: &str,
    ) -> Result<bool> {
        let input = json!([database, version, store, key]);
        let deleted = self.page.eval(&format!(
            r"(([database, version, store, key]) => new Promise((resolve, reject) => {{
                const request = indexedDB.open(database, version);
                request.onupgradeneeded = () => request.transaction.abort();
                request.onerror = () => reject(request.error);
                request.onsuccess = () => {{
                    const connection = request.result;
                    try {{
                        const transaction = connection.transaction(store, 'readwrite');
                        const records = transaction.objectStore(store);
                        const existing = records.getKey(key);
                        let deleted = false;
                        existing.onsuccess = () => {{
                            deleted = existing.result !== undefined;
                            if (deleted) records.delete(key);
                        }};
                        transaction.onabort = () => reject(transaction.error);
                        transaction.oncomplete = () => resolve(deleted);
                    }} catch (error) {{
                        reject(error);
                    }} finally {{
                        connection.close();
                    }}
                }};
            }}))({input})"
        ))?;
        Ok(serde_json::from_value(deleted)?)
    }
}
