//! AUTO-GENERATED from tokens/*.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Complete AUI theme tokens, elevation shadow stacks, and tag hues for NSH.

use nsh_core::prelude::{BoxShadow, Hsla, hsla, px};

pub const RADIUS_MICRO: f32 = 4.0;
pub const RADIUS_CHIP: f32 = 6.0;
pub const RADIUS_CONTROL: f32 = 8.0;
pub const RADIUS_CARD: f32 = 10.0;
pub const RADIUS_WINDOW: f32 = 14.0;
pub const RADIUS_MODAL: f32 = 16.0;
pub const RADIUS_COMPOSER_TALL: f32 = 22.0;
pub const RADIUS_PILL: f32 = 9999.0;

pub const SIDEBAR_EXPANDED_W: f32 = 224.0;
pub const SIDEBAR_COLLAPSED_W: f32 = 52.0;
pub const HEADER_BAR_H: f32 = 44.0;
pub const ARTIFACT_PANE_W: f32 = 360.0;
pub const INSPECTOR_PANE_W: f32 = 400.0;
pub const READING_COLUMN_MAX_W: f32 = 720.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuiPalette {
    pub dark: bool,
    pub page: Hsla,
    pub canvas: Hsla,
    pub surface: Hsla,
    pub inset: Hsla,
    pub field: Hsla,
    pub hover: Hsla,
    pub hover_strong: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub on_primary: Hsla,
    pub on_accent: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub line_soft: Hsla,
    pub grid_line: Hsla,
    pub card_ring: Hsla,
    pub btn_ring: Hsla,
    pub raised_ring: Hsla,
    pub overlay_ring: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub accent_tint: Hsla,
    pub success: Hsla,
    pub success_tint: Hsla,
    pub warning: Hsla,
    pub warning_tint: Hsla,
    pub danger: Hsla,
    pub danger_tint: Hsla,
    pub tooltip_bg: Hsla,
    pub tooltip_fg: Hsla,
    pub tooltip_muted: Hsla,
    pub tooltip_border: Hsla,
    pub scrim: Hsla,
}

impl AuiPalette {
    pub const fn light() -> Self {
        Self {
            dark: false,
            page: hsla(0.6666, 0.0802, 0.9815, 1.000),
            canvas: hsla(0.5833, 0.0906, 0.9496, 1.000),
            surface: hsla(0.0000, 0.0000, 1.0000, 1.000),
            inset: hsla(0.5833, 0.1707, 0.9731, 1.000),
            field: hsla(0.6666, 0.0295, 0.9500, 1.000),
            hover: hsla(0.5833, 0.1184, 0.9613, 1.000),
            hover_strong: hsla(0.5833, 0.0786, 0.9135, 1.000),
            ink: hsla(0.6000, 0.0698, 0.1313, 1.000),
            ink_2: hsla(0.6111, 0.0432, 0.4017, 1.000),
            ink_3: hsla(0.6111, 0.0446, 0.6208, 1.000),
            on_primary: hsla(0.5833, 0.0906, 0.9496, 1.000),
            on_accent: hsla(0.0000, 0.0000, 1.0000, 1.000),
            line: hsla(0.6111, 0.0892, 0.9316, 1.000),
            line_strong: hsla(0.6000, 0.0952, 0.8883, 1.000),
            line_soft: hsla(0.6111, 0.0950, 0.9569, 1.000),
            grid_line: hsla(0.6111, 0.0892, 0.9316, 0.780),
            card_ring: hsla(0.6111, 0.0892, 0.9316, 1.000),
            btn_ring: hsla(0.6000, 0.0952, 0.8883, 1.000),
            raised_ring: hsla(0.6111, 0.0892, 0.9316, 1.000),
            overlay_ring: hsla(0.6111, 0.0892, 0.9316, 1.000),
            accent: hsla(0.5804, 1.0000, 0.5043, 1.000),
            accent_ink: hsla(0.5824, 0.9967, 0.4339, 1.000),
            accent_tint: hsla(0.5909, 0.9729, 0.9565, 1.000),
            success: hsla(0.4008, 0.7203, 0.3509, 1.000),
            success_tint: hsla(0.3974, 0.3857, 0.9352, 1.000),
            warning: hsla(0.0745, 0.8932, 0.4949, 1.000),
            warning_tint: hsla(0.0833, 0.8662, 0.9445, 1.000),
            danger: hsla(0.9947, 0.7341, 0.5843, 1.000),
            danger_tint: hsla(0.0000, 0.7115, 0.9569, 1.000),
            tooltip_bg: hsla(0.6111, 0.0757, 0.1566, 1.000),
            tooltip_fg: hsla(0.5833, 0.1488, 0.9692, 1.000),
            tooltip_muted: hsla(0.6042, 0.0468, 0.6631, 1.000),
            tooltip_border: hsla(0.6111, 0.0465, 0.2392, 1.000),
            scrim: hsla(0.0000, 0.0000, 0.0000, 0.600),
        }
    }

    pub const fn dark() -> Self {
        Self {
            dark: true,
            page: hsla(0.6111, 0.0578, 0.0961, 1.000),
            canvas: hsla(0.6111, 0.0491, 0.1161, 1.000),
            surface: hsla(0.6250, 0.0563, 0.1448, 1.000),
            inset: hsla(0.6111, 0.0454, 0.1271, 1.000),
            field: hsla(0.6250, 0.0476, 0.1765, 1.000),
            hover: hsla(0.6250, 0.0485, 0.1726, 1.000),
            hover_strong: hsla(0.6333, 0.0471, 0.2021, 1.000),
            ink: hsla(0.5833, 0.0983, 0.9535, 1.000),
            ink_2: hsla(0.6042, 0.0468, 0.6631, 1.000),
            ink_3: hsla(0.6111, 0.0400, 0.4410, 1.000),
            on_primary: hsla(0.6111, 0.0491, 0.1161, 1.000),
            on_accent: hsla(0.0000, 0.0000, 1.0000, 1.000),
            line: hsla(0.6000, 0.0511, 0.1898, 1.000),
            line_strong: hsla(0.6111, 0.0465, 0.2392, 1.000),
            line_soft: hsla(0.6000, 0.0588, 0.1606, 1.000),
            grid_line: hsla(0.6000, 0.0511, 0.1898, 0.780),
            card_ring: hsla(0.0, 0.0, 1.0, 0.11),
            btn_ring: hsla(0.0, 0.0, 1.0, 0.10),
            raised_ring: hsla(0.0, 0.0, 1.0, 0.13),
            overlay_ring: hsla(0.0, 0.0, 1.0, 0.15),
            accent: hsla(0.5867, 1.0000, 0.6190, 1.000),
            accent_ink: hsla(0.5813, 1.0000, 0.7467, 1.000),
            accent_tint: hsla(0.5867, 1.0000, 0.6190, 0.160),
            success: hsla(0.4037, 0.5123, 0.4849, 1.000),
            success_tint: hsla(0.4037, 0.5123, 0.4849, 0.140),
            warning: hsla(0.0744, 0.9105, 0.5996, 1.000),
            warning_tint: hsla(0.0744, 0.9105, 0.5996, 0.140),
            danger: hsla(0.9944, 0.8103, 0.6474, 1.000),
            danger_tint: hsla(0.9944, 0.8103, 0.6474, 0.140),
            tooltip_bg: hsla(0.6111, 0.0741, 0.0724, 1.000),
            tooltip_fg: hsla(0.5833, 0.0983, 0.9535, 1.000),
            tooltip_muted: hsla(0.6042, 0.0468, 0.6631, 1.000),
            tooltip_border: hsla(0.6000, 0.0511, 0.1898, 1.000),
            scrim: hsla(0.0000, 0.0000, 0.0000, 0.750),
        }
    }

    pub fn for_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    pub fn shadow_btn(self) -> Vec<BoxShadow> {
        if self.dark { vec![BoxShadow { offset_x: px(0.00), offset_y: px(1.00), blur: px(2.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000004C)), inset: false }] } else { vec![BoxShadow { offset_x: px(0.00), offset_y: px(0.00), blur: px(4.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000000A)), inset: false }] }
    }

    pub fn shadow_card(self) -> Vec<BoxShadow> {
        if self.dark { vec![BoxShadow { offset_x: px(0.00), offset_y: px(1.00), blur: px(2.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000033)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(2.00), blur: px(6.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000033)), inset: false }] } else { vec![BoxShadow { offset_x: px(0.00), offset_y: px(18.00), blur: px(47.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000008)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(7.50), blur: px(19.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000005)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(4.00), blur: px(10.50), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000005)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(2.30), blur: px(5.80), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000003)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(1.20), blur: px(3.10), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000003)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(0.50), blur: px(1.30), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000003)), inset: false }] }
    }

    pub fn shadow_raised(self) -> Vec<BoxShadow> {
        if self.dark { vec![BoxShadow { offset_x: px(0.00), offset_y: px(2.00), blur: px(10.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000038)), inset: false }] } else { vec![BoxShadow { offset_x: px(0.00), offset_y: px(17.54), blur: px(23.39), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000000A)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(9.40), blur: px(12.50), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000008)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(5.25), blur: px(7.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000005)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(2.79), blur: px(3.72), spread: px(-2.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000003)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(1.16), blur: px(1.50), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000003)), inset: false }] }
    }

    pub fn shadow_overlay(self) -> Vec<BoxShadow> {
        if self.dark { vec![BoxShadow { offset_x: px(0.00), offset_y: px(8.00), blur: px(28.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000057)), inset: false }] } else { vec![BoxShadow { offset_x: px(0.00), offset_y: px(25.00), blur: px(50.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000000D)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(12.00), blur: px(24.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000000A)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(6.00), blur: px(12.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000008)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(3.00), blur: px(6.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000005)), inset: false }, BoxShadow { offset_x: px(0.00), offset_y: px(1.50), blur: px(3.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000005)), inset: false }] }
    }

    pub fn shadow_inset_field(self) -> Vec<BoxShadow> {
        if self.dark { vec![BoxShadow { offset_x: px(0.00), offset_y: px(1.00), blur: px(2.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x00000066)), inset: true }] } else { vec![BoxShadow { offset_x: px(0.00), offset_y: px(1.00), blur: px(2.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0x0000001F)), inset: true }] }
    }

    pub fn shadow_filled_highlight() -> Vec<BoxShadow> {
        vec![BoxShadow { offset_x: px(0.00), offset_y: px(1.00), blur: px(0.00), spread: px(0.00), color: nsh_core::Color::from(nsh_core::prelude::rgba(0xFFFFFF24)), inset: true }]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuiTagHue {
    Amber,
    Lime,
    Yellow,
    Purple,
    Orange,
    Cyan,
    Red,
    Magenta,
    Green,
    Pink,
}

impl AuiTagHue {
    pub const fn base_color(self) -> Hsla {
        match self {
            AuiTagHue::Amber => hsla(0.0933, 0.7513, 0.5961, 1.000),
            AuiTagHue::Lime => hsla(0.2069, 0.5266, 0.5070, 1.000),
            AuiTagHue::Yellow => hsla(0.1461, 0.6389, 0.5216, 1.000),
            AuiTagHue::Purple => hsla(0.7122, 0.7183, 0.6623, 1.000),
            AuiTagHue::Orange => hsla(0.0612, 0.8518, 0.5869, 1.000),
            AuiTagHue::Cyan => hsla(0.5391, 0.5775, 0.5697, 1.000),
            AuiTagHue::Red => hsla(0.0087, 0.7844, 0.5976, 1.000),
            AuiTagHue::Magenta => hsla(0.8145, 0.6383, 0.6070, 1.000),
            AuiTagHue::Green => hsla(0.4307, 0.4864, 0.4831, 1.000),
            AuiTagHue::Pink => hsla(0.9440, 0.8182, 0.6378, 1.000),
        }
    }
}

pub const STATUS_TODO_BASE: Hsla = hsla(0.0925, 0.8672, 0.5621, 1.000);
pub const STATUS_PROGRESS_BASE: Hsla = hsla(0.5311, 0.7977, 0.4337, 1.000);
pub const STATUS_DONE_BASE: Hsla = hsla(0.4388, 0.6347, 0.4032, 1.000);
