pub mod space {
    pub const S0: f32 = 0.0;
    pub const S2: f32 = 2.0;
    pub const S4: f32 = 4.0;
    pub const S6: f32 = 6.0;
    pub const S8: f32 = 8.0;
    pub const S10: f32 = 10.0;
    pub const S12: f32 = 12.0;
    pub const S16: f32 = 16.0;
    pub const S20: f32 = 20.0;
    pub const S24: f32 = 24.0;
    pub const S32: f32 = 32.0;
    pub const S40: f32 = 40.0;
    pub const S48: f32 = 48.0;
    pub const S64: f32 = 64.0;
}

pub mod layout {
    pub const TIGHT: f32 = 2.0;
    pub const ICON: f32 = 6.0;
    pub const INLINE: f32 = 8.0;
    pub const ROW: f32 = 12.0;
    pub const PAD: f32 = 16.0;
    pub const SECTION: f32 = 24.0;
    pub const PAGE_GUTTER: f32 = 24.0;
}

pub mod radius {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const PILL: f32 = 9999.0;
}

pub mod size {
    pub const HIT_TARGET: f32 = 32.0;

    pub mod control {
        use crate::ControlSize;

        pub const SM: ControlSize = ControlSize { height: 28.0, padding_x: 10.0, icon: 14.0 };
        pub const MD: ControlSize = ControlSize { height: 32.0, padding_x: 16.0, icon: 16.0 };
        pub const LG: ControlSize = ControlSize { height: 38.0, padding_x: 16.0, icon: 16.0 };
        pub const XL: ControlSize = ControlSize { height: 45.0, padding_x: 18.0, icon: 20.0 };
    }
}

pub mod border_width {
    pub const HAIRLINE: f32 = 1.0;
    pub const CONTROL: f32 = 1.0;
    pub const SELECTED: f32 = 2.0;
}

pub mod focus {
    pub const RING: f32 = 2.0;
    pub const GAP: f32 = 2.0;
    pub const RING_HIGH_CONTRAST: f32 = 3.0;
}

pub mod opacity {
    pub const DISABLED: f32 = 0.5;
}

pub mod duration {
    pub const INSTANT_MS: u64 = 0;
    pub const FAST_MS: u64 = 120;
    pub const STANDARD_MS: u64 = 150;
    pub const MODERATE_MS: u64 = 240;
    pub const SLOW_MS: u64 = 300;
    pub const PAGE_MS: u64 = 450;
    pub const EXIT_RATIO: f32 = 0.75;
}

pub mod easing {
    use crate::CubicBezier;

    pub const STANDARD: CubicBezier = CubicBezier { x1: 0.33, y1: 1.0, x2: 0.68, y2: 1.0 };
    pub const BRAND: CubicBezier = CubicBezier { x1: 0.39, y1: 0.21, x2: 0.12, y2: 0.96 };
    pub const LINEAR: CubicBezier = CubicBezier { x1: 0.0, y1: 0.0, x2: 1.0, y2: 1.0 };
}

pub mod spring {
    pub const STIFFNESS: f32 = 400.0;
    pub const DAMPING_RATIO: f32 = 1.0;
}

pub mod motion {
    pub const MENU_OFFSET: f32 = 6.0;
    pub const TOAST_OFFSET: f32 = 14.0;
    pub const ENTER_SCALE: f32 = 0.96;
}

pub mod layer {
    pub const BASE: u8 = 0;
    pub const RAISED: u8 = 1;
    pub const STICKY: u8 = 2;
    pub const DROPDOWN: u8 = 3;
    pub const SCRIM: u8 = 4;
    pub const DIALOG: u8 = 5;
    pub const TOAST: u8 = 6;
    pub const TOOLTIP: u8 = 7;
    pub const DRAG: u8 = 8;
    pub const SYSTEM: u8 = 9;
}
