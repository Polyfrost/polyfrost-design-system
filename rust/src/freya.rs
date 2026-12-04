mod a11y;
pub mod controller;
mod live;
mod motion;
mod ring;

pub use a11y::{
    A11yExt, PressableExt, focus_from_controller, input_mode, mark_submenu, ring_visible,
    write_node,
};
pub use live::{Announce, live_region, use_announcer};
pub use motion::{apply_motion, sync_clock};
pub use ring::{FocusRing, FocusRingExt, has_own_ring, mark_own_ring};

use freya_components::button::ButtonLayoutThemePreference;
use freya_components::input::InputLayoutThemePreference;
use freya_components::theming::component_themes::{ColorsSheet, Theme as FreyaTheme};
use freya_components::theming::macros::Preference;
use freya_components::theming::themes::{dark_theme, light_theme};
use freya_components::tooltip::TooltipThemePreference;
use freya_components::typography::TypographyThemePreference;

use crate::size::control;
use crate::{Color, ControlSize, Scheme, Theme, radius, rounded, type_scale};

fn freya_color<T: From<u32>>(color: Color) -> T {
    T::from(color.argb())
}

fn padding(size: ControlSize) -> (f32, f32) {
    (
        (size.height - type_scale::CONTROL.line_height) / 2.0,
        size.padding_x,
    )
}

pub fn colors_sheet(theme: &Theme) -> ColorsSheet {
    let c = &theme.colors;
    let shadow = theme
        .shadows
        .dropdown
        .first()
        .map_or(Color::TRANSPARENT, |layer| layer.color);
    ColorsSheet {
        primary: freya_color(c.accent_solid),
        secondary: freya_color(c.accent_pressed),
        tertiary: freya_color(c.accent_hover),
        success: freya_color(c.status_success_solid),
        warning: freya_color(c.status_warning_solid),
        error: freya_color(c.status_danger_solid),
        info: freya_color(c.status_info_solid),
        background: freya_color(c.bg_page),
        surface_primary: freya_color(c.bg_control_pressed),
        surface_secondary: freya_color(c.bg_control_hover),
        surface_tertiary: freya_color(c.bg_control),
        surface_inverse: freya_color(c.text_secondary),
        surface_inverse_secondary: freya_color(c.text_secondary_hover),
        surface_inverse_tertiary: freya_color(c.text_secondary_pressed),
        border: freya_color(c.border_subtle),
        border_focus: freya_color(c.accent_ring),
        border_disabled: freya_color(c.border_subtle),
        text_primary: freya_color(c.text_primary),
        text_secondary: freya_color(c.text_secondary),
        text_placeholder: freya_color(c.text_secondary),
        text_inverse: freya_color(c.accent_on_solid),
        text_highlight: freya_color(c.text_link),
        focus: freya_color(c.accent_ring),
        active: freya_color(c.bg_control_pressed),
        disabled: freya_color(c.bg_control_disabled),
        overlay: freya_color(c.scrim),
        shadow: freya_color(shadow),
    }
}

pub fn freya_theme(theme: &Theme) -> FreyaTheme {
    let mut out = match theme.scheme {
        Scheme::Dark => dark_theme(),
        Scheme::Light => light_theme(),
    };
    out.name = theme.id;
    out.colors = colors_sheet(theme);

    out.set(
        "typography",
        TypographyThemePreference {
            title: Preference::Specific(type_scale::TITLE.size),
            subtitle: Preference::Specific(type_scale::TITLE_SM.size),
            body: Preference::Specific(type_scale::BODY.size),
            caption: Preference::Specific(type_scale::SMALL.size),
            overline: Preference::Specific(type_scale::CAPTION.size),
        },
    );

    let corner = rounded(radius::MD, theme.radius_scale);
    let sizes = [
        ("compact_button_layout", "compact_input_layout", control::SM),
        ("button_layout", "input_layout", control::MD),
        (
            "expanded_button_layout",
            "expanded_input_layout",
            control::LG,
        ),
    ];
    for (button, input, size) in sizes {
        if let Some(layout) = out.get::<ButtonLayoutThemePreference>(button).cloned() {
            let layout = ButtonLayoutThemePreference {
                corner_radius: Preference::Specific(corner.into()),
                padding: Preference::Specific(padding(size).into()),
                ..layout
            };
            out.set(button, layout);
        }
        out.set(
            input,
            InputLayoutThemePreference {
                corner_radius: Preference::Specific(corner.into()),
                padding: Preference::Specific(padding(size).into()),
            },
        );
    }

    out.set(
        "tooltip",
        TooltipThemePreference {
            color: Preference::Reference("text_primary"),
            background: Preference::Specific(freya_color(theme.colors.bg_overlay)),
            border_fill: Preference::Reference("border"),
            font_size: Preference::Specific(type_scale::SMALL.size),
        },
    );

    out
}
