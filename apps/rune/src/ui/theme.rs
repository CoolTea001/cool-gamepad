//! Colours and type styles sampled from the existing Vue/Nuxt UI build.

use rune::{Color, TextStyle};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub sidebar: Color,
    pub card: Color,
    pub card_soft: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_dim: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    pub hover: Color,
    pub press: Color,
    pub shadow: Color,
}

pub fn palette() -> Palette {
    Palette {
        bg: Color::srgb(0x1a1a19),
        sidebar: Color::srgb(0x1e1e1d),
        card: Color::srgb(0x1f1f1e),
        card_soft: Color::srgb(0x212120),
        border: Color::srgb(0x2c2c2b),
        border_strong: Color::srgb(0x434341),
        text: Color::srgb(0xecebe1),
        text_muted: Color::srgb(0xa6a59c),
        text_dim: Color::srgb(0x77766f),
        accent: Color::srgb(0xcc7c5e),
        accent_ink: Color::srgb(0xfff7f1),
        success: Color::srgb(0x7fbf8a),
        warning: Color::srgb(0xe0b36a),
        danger: Color::srgb(0xe4766b),
        info: Color::srgb(0x7ea8dc),
        hover: Color::WHITE.alpha(0.035),
        press: Color::WHITE.alpha(0.07),
        shadow: Color::BLACK.alpha(0.35),
    }
}

pub const TITLE: TextStyle = TextStyle::new(32.0, 600.0).lh(36.0).tracking(-0.5);
pub const KICKER: TextStyle = TextStyle::new(10.5, 500.0).lh(14.0).tracking(1.8).mono();
pub const LEDE: TextStyle = TextStyle::new(13.0, 400.0).lh(21.0);
pub const H2: TextStyle = TextStyle::new(15.0, 600.0).lh(20.0);
pub const H3: TextStyle = TextStyle::new(13.5, 600.0).lh(18.0);
pub const BODY: TextStyle = TextStyle::new(13.0, 400.0).lh(19.5);
pub const SMALL: TextStyle = TextStyle::new(11.5, 400.0).lh(17.5);
pub const SMALL_MED: TextStyle = TextStyle::new(11.5, 500.0).lh(17.5);
pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
pub const BUTTON: TextStyle = TextStyle::new(12.5, 500.0).lh(16.0);
pub const MONO_LABEL: TextStyle = TextStyle::new(10.0, 500.0).lh(14.0).tracking(1.5).mono();
pub const MONO_SMALL: TextStyle = TextStyle::new(10.5, 400.0).lh(15.0).mono();
pub const MONO_MED: TextStyle = TextStyle::new(11.0, 500.0).lh(16.0).mono();
pub const MONO_VALUE: TextStyle = TextStyle::new(15.0, 500.0).lh(20.0).mono();
pub const VALUE: TextStyle = TextStyle::new(15.0, 600.0).lh(20.0);
pub const SECTION_NUM: TextStyle = TextStyle::new(10.0, 500.0).lh(14.0).mono();
