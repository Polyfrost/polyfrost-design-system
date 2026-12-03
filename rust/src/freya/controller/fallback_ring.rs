use accesskit::{Node, Role};
use freya_core::integration::ACCESSIBILITY_ROOT_ID;
use freya_core::prelude::{
    AccessibilityId, ChildrenExt, Component, ContainerPositionExt, ContainerSizeExt, DecorationExt,
    Interactive, InteractiveExt, IntoElement, Layer, LayerExt, NavigationMode, Platform, rect,
    use_hook,
};
use torin::prelude::{Position, Size};

use super::plugin;
use crate::freya::{FocusRing, FocusRingExt, has_own_ring};
use crate::radius;

pub fn draws_own_ring(node: &Node) -> bool {
    has_own_ring(node)
        || matches!(
            node.role(),
            Role::TextInput | Role::MultilineTextInput | Role::PasswordInput
        )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingFrame {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn ring_frame(
    keyboard: bool,
    focused: AccessibilityId,
    node: &Node,
    scale: f64,
) -> Option<RingFrame> {
    if !keyboard || focused == ACCESSIBILITY_ROOT_ID || draws_own_ring(node) {
        return None;
    }
    let bounds = node.bounds()?;
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let frame = RingFrame {
        x: (bounds.x0 / scale) as f32,
        y: (bounds.y0 / scale) as f32,
        width: ((bounds.x1 - bounds.x0) / scale) as f32,
        height: ((bounds.y1 - bounds.y0) / scale) as f32,
    };
    (frame.width > 0.0 && frame.height > 0.0).then_some(frame)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallbackRing {
    ring: FocusRing,
    layer: Layer,
    radius: f32,
}

impl FallbackRing {
    pub const fn new(ring: FocusRing) -> Self {
        Self {
            ring,
            layer: Layer::OverlayLevel(u8::MAX),
            radius: radius::SM,
        }
    }

    pub const fn layer(mut self, layer: Layer) -> Self {
        self.layer = layer;
        self
    }

    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl Component for FallbackRing {
    fn render(&self) -> impl IntoElement {
        let window = use_hook(|| Platform::get().current_window());
        let keyboard = *window.navigation_mode.read() == NavigationMode::Keyboard;
        let focused = *window.focused_accessibility_id.read();
        let scale = *window.scale_factor.read();
        let frame = ring_frame(
            keyboard,
            focused,
            &window.focused_accessibility_node.read(),
            scale,
        );
        let Some(frame) = frame else {
            return rect().into_element();
        };
        let radius = plugin::snapshot_for(window.id)
            .and_then(|nav| nav.target(focused).map(|target| target.radius))
            .filter(|radius| *radius > 0.0)
            .unwrap_or(self.radius);

        rect()
            .layer(self.layer)
            .interactive(Interactive::No)
            .child(
                rect()
                    .position(Position::new_global().left(frame.x).top(frame.y))
                    .width(Size::px(frame.width))
                    .height(Size::px(frame.height))
                    .corner_radius(radius)
                    .layer(Layer::Relative(i16::MAX))
                    .interactive(Interactive::No)
                    .focus_ring(&self.ring, true),
            )
            .into_element()
    }
}
