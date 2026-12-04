use accesskit::{HasPopup, Invalid, Node, Role, Toggled};
use freya_core::prelude::{
    AccessibilityExt, AccessibilityId, AccessibilityIdExt, Focus, NavigationMode, Platform,
    WritableUtils,
};

use crate::{A11yRole, A11yState, Check, InputMode, focus_visible};

impl A11yRole {
    pub const fn accesskit(self) -> Role {
        match self {
            A11yRole::Button => Role::Button,
            A11yRole::Link => Role::Link,
            A11yRole::Checkbox => Role::CheckBox,
            A11yRole::Switch => Role::Switch,
            A11yRole::Radio => Role::RadioButton,
            A11yRole::Tab => Role::Tab,
            A11yRole::Option => Role::ListBoxOption,
            A11yRole::Combobox => Role::ComboBox,
            A11yRole::MenuItem => Role::MenuItem,
            A11yRole::TextField => Role::TextInput,
            A11yRole::Slider => Role::Slider,
            A11yRole::Progress => Role::ProgressIndicator,
            A11yRole::Dialog => Role::Dialog,
            A11yRole::Heading => Role::Heading,
            A11yRole::Image => Role::Image,
        }
    }

    pub fn from_accesskit(role: Role) -> Option<A11yRole> {
        A11yRole::ALL
            .into_iter()
            .find(|candidate| candidate.accesskit() == role)
    }
}

impl From<A11yRole> for Role {
    fn from(role: A11yRole) -> Self {
        role.accesskit()
    }
}

impl From<Check> for Toggled {
    fn from(check: Check) -> Self {
        match check {
            Check::Off => Toggled::False,
            Check::On => Toggled::True,
            Check::Mixed => Toggled::Mixed,
        }
    }
}

pub fn write_node(node: &mut Node, label: &str, role: A11yRole, state: &A11yState) {
    node.set_role(role.accesskit());
    if label.is_empty() {
        node.clear_label();
    } else {
        node.set_label(label);
    }
    match state.checked {
        Some(check) => node.set_toggled(check.into()),
        None => node.clear_toggled(),
    }
    match state.selected {
        Some(selected) => node.set_selected(selected),
        None => node.clear_selected(),
    }
    match state.expanded {
        Some(expanded) => node.set_expanded(expanded),
        None => node.clear_expanded(),
    }
    match state.value {
        Some(range) => {
            node.set_numeric_value(range.value);
            node.set_min_numeric_value(range.min);
            node.set_max_numeric_value(range.max);
            match range.step {
                Some(step) => node.set_numeric_value_step(step),
                None => node.clear_numeric_value_step(),
            }
        }
        None => {
            node.clear_numeric_value();
            node.clear_min_numeric_value();
            node.clear_max_numeric_value();
            node.clear_numeric_value_step();
        }
    }
    if state.disabled {
        node.set_disabled();
    } else {
        node.clear_disabled();
    }
    if state.invalid {
        node.set_invalid(Invalid::True);
    } else {
        node.clear_invalid();
    }
    if state.read_only {
        node.set_read_only();
    } else {
        node.clear_read_only();
    }
}

pub trait A11yExt: AccessibilityExt {
    fn a11y(self, label: &str, role: A11yRole, state: A11yState) -> Self {
        let element = if role.interactive() {
            self.a11y_focusable(!state.disabled)
        } else {
            self
        };
        element.a11y_builder(|node| write_node(node, label, role, &state))
    }
}

impl<T: AccessibilityExt> A11yExt for T {}

pub trait PressableExt: AccessibilityExt {
    fn pressable(self, label: impl Into<String>, role: A11yRole) -> Self {
        self.pressable_with(label, role, A11yState::new())
    }

    fn pressable_with(self, label: impl Into<String>, role: A11yRole, state: A11yState) -> Self {
        let focusable = !state.disabled;
        self.a11y(&label.into(), role, state)
            .a11y_focusable(focusable)
    }
}

impl<T: AccessibilityExt> PressableExt for T {}

pub const fn input_mode(focus: Focus, controller: bool) -> Option<InputMode> {
    match focus {
        Focus::Not => None,
        Focus::Pointer => Some(InputMode::Pointer),
        Focus::Keyboard if controller => Some(InputMode::Controller),
        Focus::Keyboard => Some(InputMode::Keyboard),
    }
}

pub const fn ring_visible(focus: Focus, text_field: bool) -> bool {
    match input_mode(focus, false) {
        Some(mode) => focus_visible(mode, text_field),
        None => false,
    }
}

pub fn mark_submenu(node: &mut Node) {
    node.set_has_popup(HasPopup::Menu);
}

pub fn focus_from_controller(id: AccessibilityId) {
    let mut mode = Platform::get().current_window().navigation_mode;
    mode.set_if_modified(NavigationMode::Keyboard);
    id.request_focus();
}
