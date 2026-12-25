use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{infra::DesktopNotification, spec::NotificationSpec};
use crate::simulated_message_samples::register_message_sample_modes;

register_message_sample_modes!(DesktopNotification, NotificationSpec;
    open_notification,
    default_and_types_notifications,
    titled_notifications_and_hover_pause,
    unique_and_keyed_stacking_and_limits,
    inline_action_and_lifecycle,
    placement_system_custom_and_manual,
    toolbar_menus_and_headings,
);
