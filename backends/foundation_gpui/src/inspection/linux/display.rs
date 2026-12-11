use std::{env, ffi::OsStr, io, time::Duration};

use async_io::Timer;
use async_process::Command;
use serde::Deserialize;

#[derive(Clone, Copy)]
pub(super) enum Display {
    X11,
    Sway,
}

pub(super) struct Window {
    pub id: u64,
    pub title: String,
    pub region: Option<String>,
    pub focused: bool,
}

impl Display {
    pub fn from_environment() -> io::Result<Self> {
        let session = env::var("XDG_SESSION_TYPE").ok();
        if session.as_deref() == Some("wayland")
            || (session.as_deref() != Some("x11") && env::var_os("WAYLAND_DISPLAY").is_some())
        {
            return env::var_os("SWAYSOCK").map(|_| Self::Sway).ok_or_else(|| {
                io::Error::other("A Sway compositor socket is required for Wayland window capture")
            });
        }
        env::var_os("DISPLAY").map(|_| Self::X11).ok_or_else(|| {
            io::Error::other("Set up an X11 or Wayland display before observing a window")
        })
    }

    pub async fn windows(self, pid: u32, command_timeout: Duration) -> io::Result<Vec<Window>> {
        match self {
            Self::X11 => x11_windows(pid, command_timeout).await,
            Self::Sway => {
                let tree = tool("swaymsg", ["-t", "get_tree", "-r"], command_timeout).await?;
                let root: SwayNode = serde_json::from_slice(&tree)?;
                Ok(sway_windows(root, pid))
            }
        }
    }
}

impl Window {
    pub async fn capture(&self, command_timeout: Duration) -> io::Result<Vec<u8>> {
        if let Some(region) = &self.region {
            tool("grim", ["-g", region.as_str(), "-"], command_timeout).await
        } else {
            let address = format!("{:#x}", self.id);
            tool("import", ["-window", &address, "png:-"], command_timeout).await
        }
    }
}

async fn x11_windows(pid: u32, timeout: Duration) -> io::Result<Vec<Window>> {
    let list = tool("xprop", ["-root", "_NET_CLIENT_LIST"], timeout).await?;
    let mut windows = Vec::new();
    for address in String::from_utf8_lossy(&list).split(|c: char| c == ',' || c.is_whitespace()) {
        let Some(id) = address
            .strip_prefix("0x")
            .and_then(|hex| u64::from_str_radix(hex, 16).ok())
        else {
            continue;
        };
        let properties = tool(
            "xprop",
            [
                "-id",
                address,
                "_NET_WM_PID",
                "_NET_WM_NAME",
                "_NET_WM_STATE",
            ],
            timeout,
        )
        .await?;
        let properties = String::from_utf8_lossy(&properties);
        let owner = property(&properties, "_NET_WM_PID(CARDINAL)")
            .and_then(|value| value.parse::<u32>().ok());
        if owner != Some(pid) || properties.contains("_NET_WM_STATE_HIDDEN") {
            continue;
        }
        let title = property(&properties, "_NET_WM_NAME(UTF8_STRING)")
            .and_then(|value| value.strip_prefix('"')?.strip_suffix('"'))
            .unwrap_or_default()
            .to_owned();
        windows.push(Window {
            id,
            title,
            region: None,
            focused: true,
        });
    }
    Ok(windows)
}

fn property<'a>(properties: &'a str, name: &str) -> Option<&'a str> {
    properties.lines().find_map(|line| {
        let (key, value) = line.split_once(" = ")?;
        (key == name).then_some(value)
    })
}

#[derive(Deserialize)]
struct Rectangle {
    x: i64,
    y: i64,
    width: i64,
    height: i64,
}

#[derive(Deserialize)]
struct SwayNode {
    id: u64,
    name: Option<String>,
    pid: Option<u32>,
    window: Option<u64>,
    #[serde(default)]
    visible: bool,
    #[serde(default)]
    focused: bool,
    rect: Rectangle,
    window_rect: Rectangle,
    nodes: Vec<Self>,
    floating_nodes: Vec<Self>,
}

fn sway_windows(root: SwayNode, pid: u32) -> Vec<Window> {
    let mut pending = vec![root];
    let mut windows = Vec::new();
    while let Some(node) = pending.pop() {
        pending.extend(node.nodes);
        pending.extend(node.floating_nodes);
        let client = node.window_rect;
        if node.pid == Some(pid)
            && node.window.is_none()
            && node.visible
            && client.width > 0
            && client.height > 0
        {
            let x = node.rect.x + client.x;
            let y = node.rect.y + client.y;
            windows.push(Window {
                id: node.id,
                title: node.name.unwrap_or_default(),
                region: Some(format!("{x},{y} {}x{}", client.width, client.height)),
                focused: node.focused,
            });
        }
    }
    windows
}

async fn tool(
    program: &str,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    timeout: Duration,
) -> io::Result<Vec<u8>> {
    let mut command = Command::new(program);
    command.args(args).kill_on_drop(true);
    let output = futures_lite::future::race(command.output(), async {
        Timer::after(timeout).await;
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("{program} timed out"),
        ))
    })
    .await?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(io::Error::other(format!(
            "{program} exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
        )))
    }
}
