use accesskit::Node;
use freya_core::prelude::{
    AccessibilityExt, Border, BorderAlignment, Color as FreyaColor, ContainerExt, DecorationExt,
    Rect, rect,
};

use crate::{Color, Contrast, Prefs, RingSpec, Theme, concentric, focus_ring};

fn freya_color(color: Color) -> FreyaColor {
    FreyaColor::from(color.argb())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusRing {
    pub spec: RingSpec,
    pub color: Color,
    pub gap_color: Color,
}

impl FocusRing {
    pub fn of(theme: &Theme, prefs: &Prefs) -> Self {
        Self {
            spec: focus_ring(prefs, theme.contrast == Contrast::High),
            color: theme.colors.accent_ring,
            gap_color: theme.colors.bg_page,
        }
    }

    pub fn borders(&self) -> [Border; 2] {
        [
            Border::new()
                .fill(freya_color(self.color))
                .width(self.spec.outset())
                .alignment(BorderAlignment::Outer),
            Border::new()
                .fill(freya_color(self.gap_color))
                .width(self.spec.gap)
                .alignment(BorderAlignment::Outer),
        ]
    }

    pub fn border(&self) -> Border {
        Border::new()
            .fill(freya_color(self.color))
            .width(self.spec.width)
            .alignment(BorderAlignment::Outer)
    }

    pub fn wrapper(&self, visible: bool, radius: f32) -> Rect {
        let wrapper = rect()
            .padding(self.spec.gap)
            .corner_radius(concentric(radius, self.spec.gap));
        if visible {
            wrapper.border(self.border())
        } else {
            wrapper
        }
    }
}

const OWN_RING_TAG: &str = "focus-ring";

pub fn mark_own_ring(node: &mut Node) {
    node.set_html_tag(OWN_RING_TAG);
}

pub fn has_own_ring(node: &Node) -> bool {
    node.html_tag() == Some(OWN_RING_TAG)
}

pub trait FocusRingExt: DecorationExt + AccessibilityExt {
    fn focus_ring(self, ring: &FocusRing, visible: bool) -> Self {
        let marked = self.a11y_builder(mark_own_ring);
        if !visible {
            return marked;
        }
        let [outer, gap] = ring.borders();
        marked.border(outer).border(gap)
    }
}

impl<T: DecorationExt + AccessibilityExt> FocusRingExt for T {}
