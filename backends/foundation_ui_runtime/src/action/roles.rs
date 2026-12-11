//! Expand eligible action methods in the consumer of this runtime.

#[cfg(ewe_action_browser)]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_browser {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
}

#[cfg(not(ewe_action_browser))]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_browser {
    (@enabled) => {
        false
    };
    (@items $($item:item)*) => {};
}

#[cfg(ewe_action_mobile)]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_mobile {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
}

#[cfg(not(ewe_action_mobile))]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_mobile {
    (@enabled) => {
        false
    };
    (@items $($item:item)*) => {};
}

#[cfg(ewe_action_desktop)]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_desktop {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
}

#[cfg(not(ewe_action_desktop))]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_desktop {
    (@enabled) => {
        false
    };
    (@items $($item:item)*) => {};
}

#[cfg(ewe_action_server)]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_server {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
}

#[cfg(not(ewe_action_server))]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_server {
    (@enabled) => {
        false
    };
    (@items $($item:item)*) => {};
}

#[cfg(ewe_action_host)]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_host {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
    (@not_items $($item:item)*) => {};
}

#[cfg(not(ewe_action_host))]
#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_host {
    (@enabled) => {
        false
    };
    (@items $($item:item)*) => {};
    (@not_items $($item:item)*) => { $($item)* };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ewe_action_all {
    (@enabled) => { true };
    (@items $($item:item)*) => { $($item)* };
}

/// Keep the items in browser and mobile builds.
#[macro_export]
macro_rules! host {
    ($($item:item)*) => {
        $crate::__ewe_action_host! { @items $($item)* }
    };
}

/// Keep the items in builds that are not hosts.
#[macro_export]
macro_rules! not_host {
    ($($item:item)*) => {
        $crate::__ewe_action_host! { @not_items $($item)* }
    };
}

/// Keep the items in server builds.
#[macro_export]
macro_rules! server {
    ($($item:item)*) => {
        $crate::__ewe_action_server! { @items $($item)* }
    };
}

/// Keep the items in browser builds.
#[macro_export]
macro_rules! browser {
    ($($item:item)*) => {
        $crate::__ewe_action_browser! { @items $($item)* }
    };
}

/// Keep the items in mobile builds.
#[macro_export]
macro_rules! mobile {
    ($($item:item)*) => {
        $crate::__ewe_action_mobile! { @items $($item)* }
    };
}

/// Return `true` on a host build.
#[macro_export]
macro_rules! host_enabled {
    () => {
        $crate::__ewe_action_host! { @enabled }
    };
}

/// Return `true` on a server build.
#[macro_export]
macro_rules! server_enabled {
    () => {
        $crate::__ewe_action_server! { @enabled }
    };
}
