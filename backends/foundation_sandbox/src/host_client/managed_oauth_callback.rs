//! Receive one valid browser response on a temporary loopback socket.

use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use foundation_context::Ctx;
use futures::channel::oneshot;
use futures::future::{select, Either};
use url::Url;

use crate::shared::managed_oauth::{
    AccessBrowser, AccessClient, AccessGrant, AccessOAuthError, AuthorizationCallback,
    AuthorizationRequest,
};
use crate::shared::Secret;

/// Configuration for a temporary native browser callback.
pub struct BrowserLogin {
    /// Maximum callback request header size in bytes.
    pub request_limit: usize,
    /// Read and write timeout for one callback connection.
    pub request_timeout: Duration,
    /// Total time to wait for the browser after launch.
    pub login_timeout: Duration,
}

impl Default for BrowserLogin {
    fn default() -> Self {
        Self::from_limits(&crate::shared::limits::SandboxLimits::default(), 180)
    }
}

impl BrowserLogin {
    /// Build the browser callback limits from the configured time in seconds.
    pub(crate) fn from_limits(
        limits: &crate::shared::limits::SandboxLimits,
        login_seconds: u64,
    ) -> Self {
        Self {
            request_limit: limits.max_error_message,
            request_timeout: limits.rpc_timeout,
            login_timeout: Duration::from_secs(login_seconds),
        }
    }

    /// Start the operator sign-in flow with the desktop browser.
    ///
    /// The operator CLI role reads this method. A standalone `native-lan`
    /// library build compiles no role, so it does not compile the method.
    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn start(
        &self,
        ctx: &Ctx,
        client: &AccessClient,
        endpoint: &str,
    ) -> Result<AccessGrant, AccessOAuthError> {
        self.start_with(ctx, client, endpoint, open_browser).await
    }

    /// Start a loopback callback and invoke the injected browser launcher.
    ///
    /// # Errors
    /// Returns an error if the browser flow or the callback cannot complete.
    pub async fn start_with(
        &self,
        ctx: &Ctx,
        client: &AccessClient,
        endpoint: &str,
        open: impl Fn(&Url) -> Result<(), AccessOAuthError> + Send + Sync,
    ) -> Result<AccessGrant, AccessOAuthError> {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| AccessOAuthError::Callback)?;
        let address = listener
            .local_addr()
            .map_err(|_| AccessOAuthError::Callback)?;
        let redirect = Url::parse(&format!("http://{address}/callback"))
            .map_err(|_| AccessOAuthError::Callback)?;
        let adapter = LoopbackBrowser {
            listener: Mutex::new(Some(listener)),
            config: self,
            open,
        };
        client.authorize(ctx, endpoint, redirect, &adapter).await
    }
}

struct LoopbackBrowser<'a, F> {
    listener: Mutex<Option<TcpListener>>,
    config: &'a BrowserLogin,
    open: F,
}

#[async_trait::async_trait]
impl<F> AccessBrowser for LoopbackBrowser<'_, F>
where
    F: Fn(&Url) -> Result<(), AccessOAuthError> + Send + Sync,
{
    async fn open_and_wait(
        &self,
        ctx: &Ctx,
        request: &AuthorizationRequest,
    ) -> Result<Secret, AccessOAuthError> {
        let listener = self
            .listener
            .lock()
            .map_err(|_| AccessOAuthError::Callback)?
            .take()
            .ok_or(AccessOAuthError::Callback)?;
        let callback = Callback::start(listener, request.callback(), self.config)?;
        (self.open)(request.authorization_url())?;
        let clock = ctx.try_clock().ok_or(AccessOAuthError::Environment)?;
        let timer = ctx.try_timer().map_err(|_| AccessOAuthError::Environment)?;
        let deadline = timer.sleep_until(ctx.clone(), clock.now() + self.config.login_timeout);
        callback.wait(deadline).await
    }
}

struct Callback {
    result: oneshot::Receiver<Result<Secret, AccessOAuthError>>,
    stop: mpsc::Sender<()>,
    connection: Arc<Mutex<Connection>>,
}

#[derive(Default)]
struct Connection {
    closed: bool,
    stream: Option<TcpStream>,
}

impl Callback {
    fn start(
        listener: TcpListener,
        verifier: AuthorizationCallback,
        config: &BrowserLogin,
    ) -> Result<Self, AccessOAuthError> {
        listener
            .set_nonblocking(true)
            .map_err(|_| AccessOAuthError::Callback)?;
        let host = listener
            .local_addr()
            .map_err(|_| AccessOAuthError::Callback)?
            .to_string();
        let (done, result) = oneshot::channel();
        let (stop, cancelled) = mpsc::channel();
        let connection = Arc::new(Mutex::new(Connection::default()));
        let active = connection.clone();
        let limit = config.request_limit;
        let timeout = config.request_timeout;
        let accept_interval =
            foundation_http::native::server::ServerConfig::defaults().would_block_sleep();
        std::thread::Builder::new()
            .name("managed-oauth-loopback".into())
            .spawn(move || loop {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        {
                            let Ok(mut connection) = active.lock() else {
                                return;
                            };
                            if connection.closed {
                                return;
                            }
                            let Ok(read_side) = stream.try_clone() else {
                                let _ = done.send(Err(AccessOAuthError::Callback));
                                return;
                            };
                            connection.stream = Some(read_side);
                        }
                        let reply = receive(&mut stream, &host, &verifier, limit, timeout);
                        if let Ok(mut connection) = active.lock() {
                            connection.stream = None;
                        }
                        if let Some(result) = reply {
                            let _ = done.send(result);
                            return;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(_) => {
                        let _ = done.send(Err(AccessOAuthError::Callback));
                        return;
                    }
                }
                if !matches!(
                    cancelled.recv_timeout(accept_interval),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
                    return;
                }
            })
            .map_err(|_| AccessOAuthError::Callback)?;
        Ok(Self {
            result,
            stop,
            connection,
        })
    }

    async fn wait(
        mut self,
        deadline: foundation_context::env::TimerFuture,
    ) -> Result<Secret, AccessOAuthError> {
        match select(&mut self.result, deadline).await {
            Either::Left((result, _)) => result.map_err(|_| AccessOAuthError::Callback)?,
            Either::Right(_) => Err(AccessOAuthError::Callback),
        }
    }
}

impl Drop for Callback {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Ok(mut connection) = self.connection.lock() {
            connection.closed = true;
            if let Some(stream) = connection.stream.take() {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }
}

fn receive(
    stream: &mut TcpStream,
    host: &str,
    verifier: &AuthorizationCallback,
    limit: usize,
    timeout: Duration,
) -> Option<Result<Secret, AccessOAuthError>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(timeout)).ok()?;
    stream.set_write_timeout(Some(timeout)).ok()?;
    let mut reader = BufReader::new((&mut *stream).take(limit as u64));
    let mut raw = zeroize::Zeroizing::new(String::new());
    loop {
        let offset = raw.len();
        if reader.read_line(&mut raw).ok()? == 0 {
            return None;
        }
        if raw.get(offset..) == Some("\r\n") {
            break;
        }
    }
    let reply = parse(&raw, host).and_then(|target| {
        let callback = Secret::new(format!("http://{host}{target}"));
        match verifier.callback_code(&callback) {
            Ok(_) => Some(Ok(callback)),
            Err(AccessOAuthError::Reauthenticate) => Some(Err(AccessOAuthError::Reauthenticate)),
            Err(_) => None,
        }
    });
    let status = if reply.as_ref().is_some_and(Result::is_ok) {
        "200 OK"
    } else {
        "400 Bad Request"
    };
    let message = "Return to the terminal for the result.\n";
    if write!(stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\n\r\n{message}",
        message.len()
    ).is_err() && reply.is_none() {
        return None;
    }
    reply
}

fn parse<'a>(raw: &'a str, host: &str) -> Option<&'a str> {
    let mut lines = raw.split("\r\n");
    let mut request = lines.next()?.split(' ');
    if request.next()? != "GET" {
        return None;
    }
    let target = request.next()?;
    if !target.starts_with("/callback?")
        || request.next()? != "HTTP/1.1"
        || request.next().is_some()
    {
        return None;
    }
    let mut hosts = lines.filter_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("host").then_some(value.trim())
    });
    if hosts.next()? != host || hosts.next().is_some() {
        return None;
    }
    Some(target)
}

#[cfg(feature = "deploy-cloudflare-cli")]
fn open_browser(url: &Url) -> Result<(), AccessOAuthError> {
    // Pass the URL as one argument. No shell interprets the URL.
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(windows)]
    let mut command = {
        let mut command = std::process::Command::new("rundll32.exe");
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    let mut child = command
        .arg(url.as_str())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| AccessOAuthError::Browser)?;
    std::thread::Builder::new()
        .name("managed-oauth-browser".into())
        .spawn(move || {
            let _ = child.wait();
        })
        .map_err(|_| AccessOAuthError::Browser)?;
    Ok(())
}
