use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    time::Duration,
};

use atspi::{
    CoordType, Interface, Role, State,
    object_ref::ObjectRefOwned,
    proxy::{
        accessible::AccessibleProxy, action::ActionProxy, bus::BusProxy, cache::CacheProxy,
        component::ComponentProxy, text::TextProxy,
    },
    zbus::{
        Connection, connection::Builder, fdo::DBusProxy, names::BusName, proxy::CacheProperties,
    },
};

use super::super::CheckboxState;
use super::{BoxError, ElementBounds, ElementObservation, ElementRole, WindowRequest};

pub(super) struct Accessibility {
    connection: Connection,
}

/// Result of attempting to trigger an accessibility action on one element.
pub(super) enum Activation {
    /// The element performed its primary accessibility action.
    Activated,
    /// The element is present but exposes no usable accessibility action.
    NoAction,
    /// The element disappeared before activation completed.
    NotFound,
}

fn is_stale_fdo(error: &atspi::zbus::fdo::Error) -> bool {
    match error {
        atspi::zbus::fdo::Error::UnknownObject(_)
        | atspi::zbus::fdo::Error::UnknownInterface(_)
        | atspi::zbus::fdo::Error::ServiceUnknown(_)
        | atspi::zbus::fdo::Error::NameHasNoOwner(_) => true,
        atspi::zbus::fdo::Error::ZBus(inner) => is_stale_zbus(inner),
        _ => false,
    }
}

fn is_stale_zbus(error: &atspi::zbus::Error) -> bool {
    match error {
        atspi::zbus::Error::MethodError(name, ..) => matches!(
            name.as_str(),
            "org.freedesktop.DBus.Error.UnknownObject"
                | "org.freedesktop.DBus.Error.UnknownInterface"
                | "org.freedesktop.DBus.Error.ServiceUnknown"
                | "org.freedesktop.DBus.Error.NameHasNoOwner"
        ),
        atspi::zbus::Error::FDO(fdo) => is_stale_fdo(fdo),
        _ => false,
    }
}

/// Report whether an accessibility error came from a removed node or exited peer.
pub(super) fn is_stale_error(error: &BoxError) -> bool {
    error
        .downcast_ref::<atspi::zbus::Error>()
        .is_some_and(is_stale_zbus)
        || error
            .downcast_ref::<atspi::zbus::fdo::Error>()
            .is_some_and(is_stale_fdo)
}

fn ignore_stale<T>(result: atspi::zbus::Result<T>) -> Result<Option<T>, BoxError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_stale_zbus(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

impl Accessibility {
    pub async fn connect(timeout: Duration) -> Result<Self, BoxError> {
        let session = Builder::session()?.method_timeout(timeout).build().await?;
        let bus = BusProxy::new(&session).await?;
        let address = bus.get_address().await?;
        let connection = Builder::address(address.as_str())?
            .method_timeout(timeout)
            .build()
            .await?;
        Ok(Self { connection })
    }

    pub async fn window(
        &self,
        pid: u32,
        title: &str,
    ) -> Result<Option<AccessibleProxy<'_>>, BoxError> {
        let registry = AccessibleProxy::builder(&self.connection)
            .destination("org.a11y.atspi.Registry")?
            .path("/org/a11y/atspi/accessible/root")?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        let dbus = DBusProxy::new(&self.connection).await?;
        let mut selected = None;
        for application in registry.get_children().await? {
            let Some(name) = application.name() else {
                continue;
            };
            let owner = match dbus
                .get_connection_unix_process_id(BusName::Unique(name.clone()))
                .await
            {
                Ok(owner) => owner,
                Err(error) if is_stale_fdo(&error) => continue,
                Err(error) => return Err(error.into()),
            };
            if owner != pid {
                continue;
            }
            let application = self.proxy(&application).await?;
            let Some(windows) = ignore_stale(application.get_children().await)? else {
                continue;
            };
            for window in windows {
                let window = self.proxy(&window).await?;
                let Some(role) = ignore_stale(window.get_role().await)? else {
                    continue;
                };
                let Some(window_name) = ignore_stale(window.name().await)? else {
                    continue;
                };
                if !matches!(role, Role::Frame | Role::Window) || window_name != title {
                    continue;
                }
                if selected.replace(window).is_some() {
                    return Err(format!(
                        "Process {pid} has ambiguous accessibility windows named {title:?}"
                    )
                    .into());
                }
            }
        }
        Ok(selected)
    }

    async fn proxy(&self, object: &ObjectRefOwned) -> Result<AccessibleProxy<'_>, BoxError> {
        let destination = object
            .name()
            .ok_or("Accessibility node has no service name")?;
        Ok(AccessibleProxy::builder(&self.connection)
            .destination(destination.clone())?
            .path(object.path().clone())?
            .cache_properties(CacheProperties::No)
            .build()
            .await?)
    }

    pub async fn elements(
        &self,
        window: &AccessibleProxy<'_>,
        request: &WindowRequest,
        frame: ElementBounds,
    ) -> Result<BTreeMap<(String, ElementRole), ElementObservation>, BoxError> {
        let mut elements = BTreeMap::new();
        if request.required.is_empty() && request.absent.is_empty() && request.collect.is_empty() {
            return Ok(elements);
        }
        let selectors = request.required.iter().chain(&request.absent);
        let cache = CacheProxy::builder(&self.connection)
            .destination(window.inner().destination())?
            .build()
            .await?;
        let snapshot = cache.get_items().await?;
        let descendants = window_descendants(window, &snapshot)?;
        for item in descendants {
            let atspi_role = item.role;
            let role = match atspi_role {
                Role::Label | Role::Heading => ElementRole::Text,
                Role::Image => ElementRole::Image,
                Role::Entry => ElementRole::TextField,
                Role::Button
                | Role::ToggleButton
                | Role::MenuItem
                | Role::RadioMenuItem
                | Role::CheckMenuItem => ElementRole::Button,
                Role::CheckBox => ElementRole::Checkbox,
                Role::RadioButton => ElementRole::RadioButton,
                _ => continue,
            };
            if !selectors.clone().any(|selector| selector.role == role)
                && !request.collect.iter().any(|group| group.role == role)
            {
                continue;
            }
            // The cache has roles and names. Only the live node has the author identifier.
            let node = self.proxy(&item.object).await?;
            let Some(id) = ignore_stale(node.accessible_id().await)? else {
                continue;
            };
            let exact = selectors
                .clone()
                .any(|selector| selector.id == id && selector.role == role);
            let collected = request.collect.iter().any(|group| group.matches(&id, role));
            if exact || collected {
                let observed = match element(self, &node, role).await {
                    Ok(observed) => observed,
                    Err(error) if is_stale_error(&error) => continue,
                    Err(error) => return Err(error),
                };
                if !exact {
                    let Some(states) = ignore_stale(node.get_state().await)? else {
                        continue;
                    };
                    if !states.contains(State::Showing)
                        || !states.contains(State::Visible)
                        || !observed.bounds.is_some_and(|rect| {
                            rect.x < frame.width
                                && rect.y < frame.height
                                && rect.x + rect.width > 0.0
                                && rect.y + rect.height > 0.0
                        })
                    {
                        continue;
                    }
                }
                if elements.insert((id.clone(), role), observed).is_some() {
                    return Err(format!("More than one element has identifier {id:?}").into());
                }
            }
        }
        Ok(elements)
    }

    /// Read the window-relative bounds of one named element, regardless of its role.
    pub async fn element_window_bounds(
        &self,
        window: &AccessibleProxy<'_>,
        id: &str,
    ) -> Result<Option<ElementBounds>, BoxError> {
        let Some(children) = ignore_stale(window.get_children().await)? else {
            return Ok(None);
        };
        let mut pending = VecDeque::from(children);
        while let Some(object) = pending.pop_front() {
            let node = self.proxy(&object).await?;
            let Some(children) = ignore_stale(node.get_children().await)? else {
                continue;
            };
            pending.extend(children);
            let Some(node_id) = ignore_stale(node.accessible_id().await)? else {
                continue;
            };
            if node_id != id {
                continue;
            }
            return match component_bounds(&node).await {
                Ok(bounds) => Ok(bounds),
                Err(error) if is_stale_error(&error) => Ok(None),
                Err(error) => Err(error),
            };
        }
        Ok(None)
    }

    /// Invoke the primary accessibility action of one named element when available.
    pub async fn activate_element(
        &self,
        window: &AccessibleProxy<'_>,
        id: &str,
    ) -> Result<Activation, BoxError> {
        let Some(children) = ignore_stale(window.get_children().await)? else {
            return Ok(Activation::NotFound);
        };
        let mut pending = VecDeque::from(children);
        while let Some(object) = pending.pop_front() {
            let node = self.proxy(&object).await?;
            let Some(children) = ignore_stale(node.get_children().await)? else {
                continue;
            };
            pending.extend(children);
            let Some(node_id) = ignore_stale(node.accessible_id().await)? else {
                continue;
            };
            if node_id != id {
                continue;
            }
            let proxy = node.inner();
            let Some(interfaces) = ignore_stale(node.get_interfaces().await)? else {
                return Ok(Activation::NotFound);
            };
            if !interfaces.contains(Interface::Action) {
                return Ok(Activation::NoAction);
            }
            let source = ActionProxy::builder(proxy.connection())
                .destination(proxy.destination())?
                .path(proxy.path())?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            let Some(performed) = ignore_stale(source.do_action(0).await)? else {
                return Ok(Activation::NotFound);
            };
            if !performed {
                return Ok(Activation::NoAction);
            }
            return Ok(Activation::Activated);
        }
        Ok(Activation::NotFound)
    }
}

/// Read a single window from the application snapshot. A partial tree cannot prove absence.
fn window_descendants<'a>(
    window: &AccessibleProxy<'_>,
    snapshot: &'a [atspi::CacheItem],
) -> Result<Vec<&'a atspi::CacheItem>, BoxError> {
    let mut children = HashMap::<_, Vec<_>>::new();
    let mut root = None;
    let mut objects = std::collections::HashSet::new();
    let destination = window.inner().destination().as_str();
    for item in snapshot {
        if item.object.name_as_str() != Some(destination) || !objects.insert(&item.object) {
            return Err("Invalid object in the application accessibility cache".into());
        }
        if item.object.path() == window.inner().path() {
            root = Some(item);
        }
        children.entry(&item.parent).or_default().push(item);
    }
    let root = root.ok_or("The accessibility snapshot does not contain the selected window")?;
    let mut pending = vec![root];
    let mut result = Vec::new();
    while let Some(parent) = pending.pop() {
        let descendants = children.remove(&parent.object).unwrap_or_default();
        if usize::try_from(parent.children)? != descendants.len() {
            return Err("The accessibility snapshot has missing or extra children".into());
        }
        result.extend_from_slice(&descendants);
        pending.extend(descendants);
    }
    Ok(result)
}

async fn element(
    accessibility: &Accessibility,
    node: &AccessibleProxy<'_>,
    role: ElementRole,
) -> Result<ElementObservation, BoxError> {
    let interfaces = node.get_interfaces().await?;
    let mut text = if role == ElementRole::TextField {
        text_content(node).await?
    } else {
        node.name().await?
    };
    if role == ElementRole::TextField && text.is_empty() {
        // AccessKit stores a text input value as its description on Linux.
        text = node.description().await?;
    }
    if role == ElementRole::TextField && text.is_empty() {
        // AccessKit exposes a text input value through its rendered text child.
        for child in node.get_children().await? {
            let child = accessibility.proxy(&child).await?;
            let value = text_content(&child).await?;
            if !value.is_empty() {
                text = value;
                break;
            }
            let name = child.name().await?;
            if !name.is_empty() {
                text = name;
                break;
            }
        }
    }
    if role != ElementRole::TextField && text.is_empty() && interfaces.contains(Interface::Text) {
        text = text_content(node).await?;
    }
    let bounds = component_bounds(node).await?;
    let states = node.get_state().await?;
    let state = if matches!(role, ElementRole::Checkbox | ElementRole::RadioButton) {
        Some(if states.contains(State::Indeterminate) {
            CheckboxState::Indeterminate
        } else if states.contains(State::Checked) {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    } else {
        None
    };
    Ok(ElementObservation {
        role: Some(role),
        text,
        bounds,
        border: None,
        state,
        enabled: Some(states.contains(State::Enabled)),
    })
}

async fn component_bounds(node: &AccessibleProxy<'_>) -> Result<Option<ElementBounds>, BoxError> {
    let proxy = node.inner();
    if !node.get_interfaces().await?.contains(Interface::Component) {
        return Ok(None);
    }
    let source = ComponentProxy::builder(proxy.connection())
        .destination(proxy.destination())?
        .path(proxy.path())?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let (x, y, width, height) = source.get_extents(CoordType::Window).await?;
    Ok((width > 0 && height > 0).then_some(ElementBounds {
        x: x.into(),
        y: y.into(),
        width: width.into(),
        height: height.into(),
    }))
}

async fn text_content(node: &AccessibleProxy<'_>) -> Result<String, BoxError> {
    let interfaces = node.get_interfaces().await?;
    if !interfaces.contains(Interface::Text) {
        return Ok(String::new());
    }
    let proxy = node.inner();
    let source = TextProxy::builder(proxy.connection())
        .destination(proxy.destination())?
        .path(proxy.path())?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok(source.get_text(0, source.character_count().await?).await?)
}
