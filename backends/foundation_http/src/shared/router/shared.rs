//! Shared ownership for an application's live route table.

use std::sync::{Arc, PoisonError, RwLock, Weak};

use foundation_netio::shared::http::SimpleMethod;

use super::{IntoHandler, MethodHandler, Route, RouteOp, RouteParams, RouteResult, Router};

/// Shared ownership of the live route table for an HTTP application.
pub type RouterHandle<S> = Arc<RwLock<Router<S>>>;

/// Access to the live route table while the application owns it.
pub type WeakRouterHandle<S> = Weak<RwLock<Router<S>>>;

/// A handle to the live route table used by an HTTP application.
///
/// Registration through this handle is visible to subsequent lookups.
pub struct SharedRouter<S>(RouterHandle<S>);

impl<S> Clone for SharedRouter<S> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<S> Default for SharedRouter<S> {
    fn default() -> Self {
        Self(Arc::new(RwLock::new(Router::new())))
    }
}

/// The outcome of a route lookup with no matching handler.
pub(crate) enum RouteMiss {
    NotFound,
    MethodNotAllowed(Vec<String>),
}

impl<S> SharedRouter<S> {
    /// Get the shared table for registration of several routes under one guard.
    #[must_use]
    pub fn handle(&self) -> RouterHandle<S> {
        Arc::clone(&self.0)
    }

    /// Register a fallback handler.
    pub fn set_fallback(&mut self, handler: S) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .set_fallback(handler);
    }
}

impl<S: Clone> SharedRouter<S> {
    /// Register a handler for one method.
    ///
    /// # Panics
    /// Panics when the path is an invalid route pattern.
    pub fn add_route(&mut self, method: SimpleMethod, path: &str, handler: S) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .add_route(method, path, handler);
    }

    /// Register a handler for all methods at this path.
    ///
    /// # Panics
    /// Panics when the path is an invalid route pattern.
    pub fn add_route_any(&mut self, path: &str, handler: &S) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .add_route_any(path, handler);
    }

    /// Register a handler with an explicit method and path.
    ///
    /// # Errors
    /// Returns a route error when the path is invalid.
    pub fn at<H: IntoHandler<K, S>, K>(
        &mut self,
        path: &str,
        handler: MethodHandler<H>,
    ) -> RouteResult<()> {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .at(path, handler)
    }

    /// Register the declared paths for a handler.
    ///
    /// # Errors
    /// Returns a route error when a declared path is invalid.
    pub fn mount<H: Route + IntoHandler<K, S>, K>(&mut self, handler: H) -> RouteResult<()> {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .mount(handler)
    }

    /// Clone the matching handler and leave the route table unlocked.
    #[must_use]
    pub fn dispatch(&self, method: &SimpleMethod, path: &str) -> Option<S> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .dispatch(method, path)
    }

    /// Clone the matching handler with its extracted [`RouteParams`].
    #[must_use]
    pub fn dispatch_with_params(&self, method: &SimpleMethod, path: &str) -> Option<(S, RouteParams)> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .dispatch_with_params(method, path)
    }

    pub(crate) fn lookup_with_params(
        &self,
        method: &SimpleMethod,
        path: &str,
    ) -> Result<(S, RouteParams), RouteMiss> {
        let router = self.0.read().unwrap_or_else(PoisonError::into_inner);
        match router.dispatch_result_with_params(method, path) {
            Ok((handler, params)) => Ok((handler, params)),
            Err(RouteOp::MethodNotAllowed) => {
                Err(RouteMiss::MethodNotAllowed(router.allowed_methods(path)))
            }
            Err(_) => Err(RouteMiss::NotFound),
        }
    }

    /// Register a writer handler for one method.
    pub fn add_route_writer(&mut self, method: SimpleMethod, path: &str, handler: S) {
        self.add_route(method, path, handler);
    }

    /// Register a writer handler for all methods.
    pub fn add_route_any_writer(&mut self, path: &str, handler: &S) {
        self.add_route_any(path, handler);
    }

    /// Register a Cloudflare handler for one method.
    pub fn add_route_cf(&mut self, method: SimpleMethod, path: &str, handler: S) {
        self.add_route(method, path, handler);
    }

    /// Register a Cloudflare handler for all methods.
    pub fn add_route_any_cf(&mut self, path: &str, handler: &S) {
        self.add_route_any(path, handler);
    }

    /// Register a browser handler for one method.
    pub fn add_route_web(&mut self, method: SimpleMethod, path: &str, handler: S) {
        self.add_route(method, path, handler);
    }

    /// Register a browser handler for all methods.
    pub fn add_route_any_web(&mut self, path: &str, handler: &S) {
        self.add_route_any(path, handler);
    }
}
