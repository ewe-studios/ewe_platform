use std::{env, ffi::OsStr, io, time::Duration};

use super::ElementBounds;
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
    pub bounds: ElementBounds,
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "The pointer command needs a whole pixel after rounding"
)]
fn pointer_pixel(position: f64) -> i64 {
    position.round() as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "The display reports integer dimensions and the window model uses floating point bounds"
)]
fn display_extent(pixels: i64) -> f64 {
    pixels as f64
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

    /// Bring the selected native window to the foreground.
    pub async fn focus(self, id: u64, timeout: Duration) -> io::Result<()> {
        let id = id.to_string();
        match self {
            Self::X11 => {
                tool(
                    "xdotool",
                    ["windowactivate", "--sync", id.as_str()],
                    timeout,
                )
                .await?;
            }
            Self::Sway => {
                let selector = format!("[con_id={id}]");
                tool("swaymsg", [selector.as_str(), "focus"], timeout).await?;
            }
        }
        Ok(())
    }

    /// Send one mouse button or wheel event relative to the selected window.
    pub async fn pointer(
        self,
        id: u64,
        origin: Option<(f64, f64)>,
        (x, y): (f64, f64),
        button: &str,
        timeout: Duration,
    ) -> io::Result<()> {
        let id = id.to_string();
        let x_relative = pointer_pixel(x).to_string();
        let y_relative = pointer_pixel(y).to_string();
        match self {
            Self::X11 => {
                tool(
                    "xdotool",
                    [
                        "mousemove",
                        "--window",
                        id.as_str(),
                        x_relative.as_str(),
                        y_relative.as_str(),
                        "click",
                        button,
                    ],
                    timeout,
                )
                .await?;
            }
            Self::Sway => {
                let (origin_x, origin_y) = origin
                    .ok_or_else(|| io::Error::other("The Sway window has no screen origin"))?;
                let x = (origin_x + x).round().to_string();
                let y = (origin_y + y).round().to_string();
                tool(
                    "swaymsg",
                    ["seat", "-", "cursor", "set", x.as_str(), y.as_str()],
                    timeout,
                )
                .await?;
                let button = format!("button{button}");
                tool(
                    "swaymsg",
                    ["seat", "-", "cursor", "press", &button],
                    timeout,
                )
                .await?;
                tool(
                    "swaymsg",
                    ["seat", "-", "cursor", "release", &button],
                    timeout,
                )
                .await?;
            }
        }
        Ok(())
    }

    /// Type text through the host keyboard interface.
    pub async fn type_text(self, text: &str, timeout: Duration) -> io::Result<()> {
        match self {
            Self::X11 => {
                tool(
                    "xdotool",
                    ["type", "--delay", "20", "--clearmodifiers", "--", text],
                    timeout,
                )
                .await?;
            }
            Self::Sway => {
                tool("wtype", ["-s", "400", "-d", "20", "--", text], timeout).await?;
            }
        }
        Ok(())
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
    /// The top-left screen position when the display service reports it.
    pub fn origin(&self) -> Option<(f64, f64)> {
        let (coordinates, _) = self.region.as_deref()?.split_once(' ')?;
        let (x, y) = coordinates.split_once(',')?;
        Some((x.parse().ok()?, y.parse().ok()?))
    }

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
        let geometry = tool(
            "xdotool",
            ["getwindowgeometry", "--shell", address],
            timeout,
        )
        .await?;
        let geometry = std::str::from_utf8(&geometry)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let dimension = |key: &str| {
            geometry
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .and_then(|value| value.parse::<u32>().ok())
                .filter(|value| *value > 0)
                .map(f64::from)
                .ok_or_else(|| io::Error::other(format!("Invalid {key} for X11 window {address}")))
        };
        windows.push(Window {
            id,
            bounds: ElementBounds {
                x: 0.0,
                y: 0.0,
                width: dimension("WIDTH=")?,
                height: dimension("HEIGHT=")?,
            },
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
                bounds: ElementBounds {
                    x: 0.0,
                    y: 0.0,
                    width: display_extent(client.width),
                    height: display_extent(client.height),
                },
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
