use std::fmt::Write;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub const TOOLTIP_DELAY_MS: u64 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum A11yRole {
    Button,
    Link,
    Checkbox,
    Switch,
    Radio,
    Tab,
    Option,
    Combobox,
    MenuItem,
    TextField,
    Slider,
    Progress,
    Dialog,
    Heading,
    Image,
}

impl A11yRole {
    pub const ALL: [A11yRole; 15] = [
        A11yRole::Button,
        A11yRole::Link,
        A11yRole::Checkbox,
        A11yRole::Switch,
        A11yRole::Radio,
        A11yRole::Tab,
        A11yRole::Option,
        A11yRole::Combobox,
        A11yRole::MenuItem,
        A11yRole::TextField,
        A11yRole::Slider,
        A11yRole::Progress,
        A11yRole::Dialog,
        A11yRole::Heading,
        A11yRole::Image,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            A11yRole::Button => "button",
            A11yRole::Link => "link",
            A11yRole::Checkbox => "checkbox",
            A11yRole::Switch => "switch",
            A11yRole::Radio => "radio",
            A11yRole::Tab => "tab",
            A11yRole::Option => "option",
            A11yRole::Combobox => "combobox",
            A11yRole::MenuItem => "menu-item",
            A11yRole::TextField => "text-field",
            A11yRole::Slider => "slider",
            A11yRole::Progress => "progress",
            A11yRole::Dialog => "dialog",
            A11yRole::Heading => "heading",
            A11yRole::Image => "image",
        }
    }

    pub const fn aria(self) -> &'static str {
        match self {
            A11yRole::Button => "button",
            A11yRole::Link => "link",
            A11yRole::Checkbox => "checkbox",
            A11yRole::Switch => "switch",
            A11yRole::Radio => "radio",
            A11yRole::Tab => "tab",
            A11yRole::Option => "option",
            A11yRole::Combobox => "combobox",
            A11yRole::MenuItem => "menuitem",
            A11yRole::TextField => "textbox",
            A11yRole::Slider => "slider",
            A11yRole::Progress => "progressbar",
            A11yRole::Dialog => "dialog",
            A11yRole::Heading => "heading",
            A11yRole::Image => "img",
        }
    }

    pub const fn spoken(self) -> &'static str {
        match self {
            A11yRole::Button => "button",
            A11yRole::Link => "link",
            A11yRole::Checkbox => "checkbox",
            A11yRole::Switch => "switch",
            A11yRole::Radio => "radio button",
            A11yRole::Tab => "tab",
            A11yRole::Option => "option",
            A11yRole::Combobox => "combo box",
            A11yRole::MenuItem => "menu item",
            A11yRole::TextField => "edit box",
            A11yRole::Slider => "slider",
            A11yRole::Progress => "progress bar",
            A11yRole::Dialog => "dialog",
            A11yRole::Heading => "heading",
            A11yRole::Image => "image",
        }
    }

    pub const fn interactive(self) -> bool {
        !matches!(
            self,
            A11yRole::Progress | A11yRole::Dialog | A11yRole::Heading | A11yRole::Image
        )
    }

    pub fn from_id(id: &str) -> Option<A11yRole> {
        A11yRole::ALL.into_iter().find(|role| role.id() == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum Check {
    Off,
    On,
    Mixed,
}

impl From<bool> for Check {
    fn from(value: bool) -> Self {
        if value { Check::On } else { Check::Off }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Range {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
}

impl Range {
    pub const fn new(value: f64, min: f64, max: f64) -> Self {
        Self {
            value,
            min,
            max,
            step: None,
        }
    }

    pub const fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct A11yState {
    pub disabled: bool,
    pub checked: Option<Check>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    pub value: Option<Range>,
    pub invalid: bool,
    pub read_only: bool,
}

impl A11yState {
    pub const fn new() -> Self {
        Self {
            disabled: false,
            checked: None,
            selected: None,
            expanded: None,
            value: None,
            invalid: false,
            read_only: false,
        }
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn checked(mut self, checked: impl Into<Check>) -> Self {
        self.checked = Some(checked.into());
        self
    }

    pub const fn mixed(mut self) -> Self {
        self.checked = Some(Check::Mixed);
        self
    }

    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub const fn value(mut self, value: Range) -> Self {
        self.value = Some(value);
        self
    }

    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub const fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

pub fn describe(label: &str, role: A11yRole, state: &A11yState) -> String {
    let mut out = String::from(label);
    out.push_str(", ");
    out.push_str(role.spoken());
    if state.selected == Some(true) {
        out.push_str(", selected");
    }
    match state.checked {
        Some(Check::On) => out.push_str(", checked"),
        Some(Check::Off) => out.push_str(", not checked"),
        Some(Check::Mixed) => out.push_str(", partially checked"),
        None => {}
    }
    match state.expanded {
        Some(true) => out.push_str(", expanded"),
        Some(false) => out.push_str(", collapsed"),
        None => {}
    }
    if let Some(range) = state.value {
        let _ = write!(out, ", {}", range.value);
    }
    if state.invalid {
        out.push_str(", invalid");
    }
    if state.read_only {
        out.push_str(", read only");
    }
    if state.disabled {
        out.push_str(", disabled");
    }
    out
}
