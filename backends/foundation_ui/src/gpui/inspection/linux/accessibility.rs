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
            if dbus
                .get_connection_unix_process_id(BusName::Unique(name.clone()))
                .await?
                != pid
            {
                continue;
            }
            let application = self.proxy(&application).await?;
            for window in application.get_children().await? {
                let window = self.proxy(&window).await?;
                if !matches!(window.get_role().await?, Role::Frame | Role::Window)
                    || window.name().await? != title
                {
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
            let id = node.accessible_id().await?;
            let exact = selectors
                .clone()
                .any(|selector| selector.id == id && selector.role == role);
            let collected = request.collect.iter().any(|group| group.matches(&id, role));
            if exact || collected {
                let observed = element(self, &node, role).await?;
                if !exact {
                    let states = node.get_state().await?;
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
        let mut pending = VecDeque::from(window.get_children().await?);
        while let Some(object) = pending.pop_front() {
            let node = self.proxy(&object).await?;
            pending.extend(node.get_children().await?);
            if node.accessible_id().await? != id {
                continue;
            }
            return component_bounds(&node).await;
        }
        Ok(None)
    }

    /// Invoke the primary accessibility action of one named element.
    pub async fn activate_element(
        &self,
        window: &AccessibleProxy<'_>,
        id: &str,
    ) -> Result<(), BoxError> {
        let mut pending = VecDeque::from(window.get_children().await?);
        while let Some(object) = pending.pop_front() {
            let node = self.proxy(&object).await?;
            pending.extend(node.get_children().await?);
            if node.accessible_id().await? != id {
                continue;
            }
            let proxy = node.inner();
            let interfaces = node.get_interfaces().await?;
            if !interfaces.contains(Interface::Action) {
                return Err(format!("The element {id:?} has no accessibility action").into());
            }
            let source = ActionProxy::builder(proxy.connection())
                .destination(proxy.destination())?
                .path(proxy.path())?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            if !source.do_action(0).await? {
                return Err(format!("The element {id:?} did not perform its action").into());
            }
            return Ok(());
        }
        Err(format!("The element {id:?} is not present").into())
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
