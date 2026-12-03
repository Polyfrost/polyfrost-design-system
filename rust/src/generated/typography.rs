pub mod font {
    pub mod family {
        pub const SANS: &str = "Poppins";
        pub const DISPLAY: &str = "Poppins";
        pub const MONO: &str = "JetBrains Mono";
        pub const PIXEL: &str = "Minecraft";
    }

    pub mod weight {
        pub const REGULAR: u16 = 400;
        pub const MEDIUM: u16 = 500;
        pub const SEMIBOLD: u16 = 600;
        pub const BOLD: u16 = 700;
    }
}

pub mod type_scale {
    use crate::TypeRole;

    pub const CAPTION: TypeRole = TypeRole { size: 11.0, line_height: 17.0, weight: 400, letter_spacing: 0.0 };
    pub const SMALL: TypeRole = TypeRole { size: 12.0, line_height: 18.0, weight: 400, letter_spacing: 0.0 };
    pub const CONTROL: TypeRole = TypeRole { size: 14.0, line_height: 21.0, weight: 500, letter_spacing: 0.0 };
    pub const BODY: TypeRole = TypeRole { size: 14.0, line_height: 21.0, weight: 400, letter_spacing: 0.0 };
    pub const BODY_LG: TypeRole = TypeRole { size: 16.0, line_height: 24.0, weight: 400, letter_spacing: 0.0 };
    pub const HEADING: TypeRole = TypeRole { size: 16.0, line_height: 21.0, weight: 600, letter_spacing: 0.0 };
    pub const TITLE_SM: TypeRole = TypeRole { size: 18.0, line_height: 23.0, weight: 600, letter_spacing: 0.0 };
    pub const TITLE: TypeRole = TypeRole { size: 24.0, line_height: 28.0, weight: 600, letter_spacing: 0.0 };
    pub const DISPLAY_SM: TypeRole = TypeRole { size: 30.0, line_height: 35.0, weight: 700, letter_spacing: 0.0 };
    pub const DISPLAY: TypeRole = TypeRole { size: 36.0, line_height: 41.0, weight: 700, letter_spacing: 0.0 };
    pub const DISPLAY_LG: TypeRole = TypeRole { size: 48.0, line_height: 55.0, weight: 700, letter_spacing: 0.0 };
    pub const HERO: TypeRole = TypeRole { size: 56.0, line_height: 64.0, weight: 700, letter_spacing: 0.0 };
}
