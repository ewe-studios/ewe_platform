use foundation_browser::{Page, Result};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompileSample {
    pub bytes: u64,
    pub fetch_ms: f64,
    pub compile_ms: f64,
    pub import_groups: Vec<String>,
}

pub fn compile_binary(page: &Page<'_>, path: &str) -> Result<CompileSample> {
    let uri = json!(path);
    let value = page.eval(&format!(
        r"(async path => {{
            const start = performance.now();
            const response = await fetch(path, {{cache:'no-store'}});
            if (!response.ok) throw Error('Binary response '+response.status);
            const bytes = await response.arrayBuffer();
            const loaded = performance.now();
            const module = await WebAssembly.compile(bytes);
            return {{
                bytes:bytes.byteLength, fetchMs:loaded-start,
                compileMs:performance.now()-loaded,
                importGroups:[...new Set(WebAssembly.Module.imports(module).map(i=>i.module))]
            }};
        }})({uri})"
    ))?;
    Ok(serde_json::from_value(value)?)
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BufferTransport {
    Clone,
    Transfer,
    Shared,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerSample {
    pub elapsed_ms: f64,
    pub sender_bytes: usize,
    pub receipt: u16,
}

pub struct BufferWorker<'page>(&'page Page<'page>);

impl<'page> BufferWorker<'page> {
    pub fn start(page: &'page Page<'page>) -> Result<Self> {
        page.eval(
            r"(() => {
                if (!crossOriginIsolated) throw Error('The worker fixture requires an isolated origin');
                const source = 'onmessage=({data})=>{const bytes=new Uint8Array(data);postMessage(bytes[0]+bytes[bytes.length-1]);}';
                const url = URL.createObjectURL(new Blob([source],{type:'text/javascript'}));
                globalThis.diagnosticsWorker = { worker:new Worker(url), url };
            })()",
        )?;
        Ok(Self(page))
    }

    pub fn sample(&self, bytes: usize, transport: BufferTransport) -> Result<WorkerSample> {
        let input = json!([bytes, transport]);
        let value = self.0.eval(&format!(
            r"(async ([bytes,mode]) => {{
                const buffer = mode==='shared' ? new SharedArrayBuffer(bytes) : new ArrayBuffer(bytes);
                new Uint8Array(buffer).fill(61);
                const worker = diagnosticsWorker.worker;
                const start = performance.now();
                const receipt = await new Promise((resolve,reject) => {{
                    worker.onmessage = event=>resolve(event.data);
                    worker.onerror = reject;
                    worker.postMessage(buffer,mode==='transfer'?[buffer]:[]);
                }});
                return {{elapsedMs:performance.now()-start,senderBytes:buffer.byteLength,receipt}};
            }})({input})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    pub fn stop(self) -> Result<()> {
        self.0.eval(
            r"(() => {
                diagnosticsWorker.worker.terminate();
                URL.revokeObjectURL(diagnosticsWorker.url);
            })()",
        )?;
        Ok(())
    }
}
