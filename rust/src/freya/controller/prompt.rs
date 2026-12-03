use freya_core::prelude::{
    BackgroundExt, Border, BorderAlignment, ChildrenExt, Color as FreyaColor, Component,
    ContainerConstraintsExt, ContainerExt, ContainerSizeExt, ContainerWithContentExt,
    DecorationExt, FontWeight, IntoElement, TextStyleExt, label, rect,
};
use torin::prelude::{Alignment, Gaps, Size};

use super::ControllerContext;
use crate::controller::{Glyphs, PromptButton};
use crate::{Color, ControllerButton, Palette, border_width, layout, radius, type_scale};

const CAP_SIZE: f32 = 22.0;

pub fn use_controller_glyphs() -> Glyphs {
    ControllerContext::get().glyphs()
}

#[derive(Clone, PartialEq)]
pub struct ButtonPrompt {
    button: PromptButton,
    palette: Palette,
    label: Option<String>,
}

fn freya_color(color: Color) -> FreyaColor {
    FreyaColor::from(color.argb())
}

impl ButtonPrompt {
    pub const fn new(button: ControllerButton, palette: Palette) -> Self {
        Self {
            button: PromptButton::Button(button),
            palette,
            label: None,
        }
    }

    pub const fn confirm(palette: Palette) -> Self {
        Self {
            button: PromptButton::Confirm,
            palette,
            label: None,
        }
    }

    pub const fn cancel(palette: Palette) -> Self {
        Self {
            button: PromptButton::Cancel,
            palette,
            label: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Component for ButtonPrompt {
    fn render(&self) -> impl IntoElement {
        let glyphs = use_controller_glyphs();
        let palette = self.palette;
        let size = type_scale::SMALL.size;
        let cap = rect()
            .center()
            .min_width(Size::px(CAP_SIZE))
            .height(Size::px(CAP_SIZE))
            .padding(Gaps::new_symmetric(0., layout::ICON))
            .corner_radius(radius::SM)
            .background(freya_color(palette.component))
            .border(
                Border::new()
                    .fill(freya_color(
                        palette.border_control.unwrap_or(palette.border),
                    ))
                    .width(border_width::CONTROL)
                    .alignment(BorderAlignment::Inner),
            )
            .child(
                label()
                    .text(glyphs.label(self.button))
                    .font_size(size)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .max_lines(1)
                    .color(freya_color(palette.text)),
            );

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(layout::ICON)
            .child(cap)
            .maybe_child(self.label.clone().map(|text| {
                label()
                    .text(text)
                    .font_size(size)
                    .max_lines(1)
                    .color(freya_color(palette.text_secondary))
            }))
    }
}
