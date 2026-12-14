//! Route a system menu item to a named application command.

/// A desktop menu action that has a matching command in the mounted view.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = foundation_ui, no_json)]
pub struct NativeMenuCommand {
    name: String,
    reference: String,
    value: String,
}

impl NativeMenuCommand {
    /// Define the command name, action reference, and stable application value.
    #[must_use]
    pub fn new(name: String, reference: String, value: String) -> Self {
        Self {
            name,
            reference,
            value,
        }
    }

    /// Return the matching named control.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.name
    }

    /// Return the action binding.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// Return the application value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}
