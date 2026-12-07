//! `aui-nsh`: Production Agentic UI Standard (AUI) theme, 90 vector icons, compositor motion,
//! Track A general controls, and Track B agent primitives for Native Shell (NSH).

pub mod atoms;
#[cfg(feature = "controls")]
pub mod controls;
#[cfg(all(feature = "fixtures", feature = "primitives"))]
pub mod fixtures;
pub mod generated;
pub mod icons;
pub mod motion;
#[cfg(feature = "primitives")]
pub mod primitives;
pub mod shell;
pub mod theme;

pub use atoms::*;
#[cfg(feature = "controls")]
pub use controls::*;
pub use icons::{
    AuiIcon, aui_chevron_animated, aui_icon, aui_icon_colored, aui_icon_reactive, aui_icon_stroke,
};
pub use motion::*;
#[cfg(feature = "primitives")]
pub use primitives::*;
pub use shell::*;
pub use theme::*;

/// Ergonomic v1.0 prelude re-exporting core AUI theme, shell, icon, motion, control, and primitive builders.
pub mod prelude {
    pub use crate::atoms::{AuiButtonSize, AuiButtonVariant};
    #[cfg(feature = "controls")]
    pub use crate::controls::*;
    pub use crate::icons::{
        AuiIcon, aui_chevron_animated, aui_icon, aui_icon_colored, aui_icon_reactive,
        aui_icon_stroke,
    };
    pub use crate::motion::{
        AuiClock, aui_backdrop_overlay, aui_collapsible, aui_fade_up, aui_follow_transition,
        aui_home_reveal, aui_hover_card, aui_overlay_presence, aui_pop_in, aui_pop_presence,
        aui_popover, aui_presence, aui_press, aui_press_when, aui_pulse_dot, aui_rolling_digit,
        aui_scrim_presence, aui_shimmer_text, aui_slide_in, aui_slide_presence, provide_aui_clock,
        use_aui_clock,
    };
    #[cfg(feature = "primitives")]
    pub use crate::primitives::*;
    pub use crate::shell::{AuiRoot, AuiThreadViewport, AuiWindow, AuiWorkspaceShell};
    pub use crate::theme::{
        AuiPalette, AuiPaletteHandle, AuiRadius, AuiSize, AuiTagHue, AuiTheme, AuiThemeContext,
        AuiTone, aui_palette_handle, aui_surface_card, aui_surface_popover, provide_aui_theme,
        provide_aui_theme_signal, use_aui_palette, use_aui_theme,
    };
}
