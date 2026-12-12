use std::{collections::BTreeMap, time::Duration};

use atspi::{
    object_ref::ObjectRefOwned,
    proxy::{
        accessible::AccessibleProxy, bus::BusProxy, component::ComponentProxy, text::TextProxy,
    },
    zbus::{
        connection::Builder, fdo::DBusProxy, names::BusName, proxy::CacheProperties, Connection,
    },
    CoordType, Interface, Role,
};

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
    ) -> Result<BTreeMap<(String, ElementRole), ElementObservation>, BoxError> {
        let mut elements = BTreeMap::new();
        if request.required.is_empty() && request.absent.is_empty() {
            return Ok(elements);
        }
        let selectors = request.required.iter().chain(&request.absent);
        let mut pending = window.get_children().await?;
        while let Some(object) = pending.pop() {
            let node = self.proxy(&object).await?;
            pending.extend(node.get_children().await?);
            let role = match node.get_role().await? {
                Role::Label => ElementRole::Text,
                Role::Image => ElementRole::Image,
                _ => continue,
            };
            let id = node.accessible_id().await?;
            if selectors
                .clone()
                .any(|selector| selector.id == id && selector.role == role)
            {
                let observed = element(&node).await?;
                if elements.insert((id.clone(), role), observed).is_some() {
                    return Err(format!("More than one element has identifier {id:?}").into());
                }
            }
        }
        Ok(elements)
    }
}

async fn element(node: &AccessibleProxy<'_>) -> Result<ElementObservation, BoxError> {
    let proxy = node.inner();
    let interfaces = node.get_interfaces().await?;
    let mut text = node.name().await?;
    if text.is_empty() && interfaces.contains(Interface::Text) {
        let source = TextProxy::builder(proxy.connection())
            .destination(proxy.destination())?
            .path(proxy.path())?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        text = source.get_text(0, source.character_count().await?).await?;
    }
    let bounds = if interfaces.contains(Interface::Component) {
        let source = ComponentProxy::builder(proxy.connection())
            .destination(proxy.destination())?
            .path(proxy.path())?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        let (x, y, width, height) = source.get_extents(CoordType::Window).await?;
        (width > 0 && height > 0).then_some(ElementBounds {
            x: x.into(),
            y: y.into(),
            width: width.into(),
            height: height.into(),
        })
    } else {
        None
    };
    Ok(ElementObservation {
        text,
        bounds,
        border: None,
    })
}
