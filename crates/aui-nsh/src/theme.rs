//! AUI Theme system: multi-preset `AuiTheme` (`Light`, `Dark`, `WarmPaper`, `HighContrast`,
//! `Custom(AuiPalette)`), unified semantic vocabulary (`AuiSize`, `AuiTone`, `AuiRadius`),
//! perceptual `mix_hsla`, single-hue tag derivation, and context-aware elevation helpers.

use nsh_core::prelude::*;

pub use crate::generated::theme_gen::*;

/// Unified size scale across all `aui-nsh` controls (`24 / 28 / 32 / 36px`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AuiSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

impl AuiSize {
    pub const fn control_height(self) -> f32 {
        match self {
            Self::Xs => 24.0,
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 36.0,
        }
    }

    pub const fn font_size(self) -> f32 {
        match self {
            Self::Xs => 11.5,
            Self::Sm => 12.5,
            Self::Md => 13.0,
            Self::Lg => 14.0,
        }
    }

    pub const fn icon_size(self) -> f32 {
        match self {
            Self::Xs => 12.0,
            Self::Sm => 13.5,
            Self::Md => 14.5,
            Self::Lg => 16.0,
        }
    }
}

/// Unified semantic tone across pills, badges, alerts, toasts, and risk cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AuiTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

impl AuiTone {
    /// Resolve `(fill, border, ink, dot)` for this tone against `p`.
    pub fn colors(self, p: AuiPalette) -> (Hsla, Hsla, Hsla, Hsla) {
        match self {
            Self::Neutral => (p.field, p.line, p.ink_2, p.ink_3),
            Self::Accent => (
                p.accent_tint,
                with_alpha(p.accent, if p.dark { 0.36 } else { 0.28 }),
                p.accent_ink,
                p.accent,
            ),
            Self::Success => (
                p.success_tint,
                with_alpha(p.success, if p.dark { 0.36 } else { 0.28 }),
                p.success,
                p.success,
            ),
            Self::Warning => (
                p.warning_tint,
                with_alpha(p.warning, if p.dark { 0.38 } else { 0.30 }),
                p.warning,
                p.warning,
            ),
            Self::Danger => (
                p.danger_tint,
                with_alpha(p.danger, if p.dark { 0.38 } else { 0.30 }),
                p.danger,
                p.danger,
            ),
        }
    }
}

/// Unified corner radius scale enforcing concentric nesting (`6 / 8 / 10 / 14px`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AuiRadius {
    Micro,
    Chip,
    #[default]
    Control,
    Card,
    Window,
    Modal,
    Pill,
}

impl AuiRadius {
    pub const fn px_value(self) -> f32 {
        match self {
            Self::Micro => RADIUS_MICRO,
            Self::Chip => RADIUS_CHIP,
            Self::Control => RADIUS_CONTROL,
            Self::Card => RADIUS_CARD,
            Self::Window => RADIUS_WINDOW,
            Self::Modal => RADIUS_MODAL,
            Self::Pill => RADIUS_PILL,
        }
    }
}

/// Active theme selection supporting built-in presets and arbitrary custom `AuiPalette`s.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum AuiTheme {
    Light,
    Dark,
    WarmPaper,
    HighContrast,
    Custom(AuiPalette),
}

impl Default for AuiTheme {
    fn default() -> Self {
        Self::Light
    }
}

impl AuiTheme {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Cool Slate Light",
            Self::Dark => "Cool Slate Dark",
            Self::WarmPaper => "Warm Paper",
            Self::HighContrast => "High Contrast",
            Self::Custom(_) => "Custom",
        }
    }

    pub const fn is_dark(self) -> bool {
        match self {
            Self::Light | Self::WarmPaper => false,
            Self::Dark | Self::HighContrast => true,
            Self::Custom(p) => p.dark,
        }
    }

    pub const fn palette(self) -> AuiPalette {
        match self {
            Self::Light => AuiPalette::light(),
            Self::Dark => AuiPalette::dark(),
            Self::WarmPaper => warm_paper_palette(),
            Self::HighContrast => high_contrast_dark_palette(),
            Self::Custom(p) => p,
        }
    }
}

/// Warm editorial paper theme derived per `spec/05-extensibility-meta-spec.md` §4
/// (shifted warm hue `~40deg`, restrained neutral chroma `C <= 0.012`).
pub const fn warm_paper_palette() -> AuiPalette {
    let mut p = AuiPalette::light();
    p.page = hsla(0.1111, 0.2500, 0.9760, 1.0);
    p.canvas = hsla(0.1055, 0.1900, 0.9460, 1.0);
    p.surface = hsla(0.1111, 0.3000, 0.9920, 1.0);
    p.inset = hsla(0.1055, 0.2000, 0.9640, 1.0);
    p.field = hsla(0.1000, 0.1600, 0.9380, 1.0);
    p.hover = hsla(0.1055, 0.1800, 0.9520, 1.0);
    p.hover_strong = hsla(0.1000, 0.1500, 0.9050, 1.0);
    p.ink = hsla(0.0833, 0.1000, 0.1400, 1.0);
    p.ink_2 = hsla(0.0888, 0.0700, 0.3900, 1.0);
    p.ink_3 = hsla(0.0900, 0.0600, 0.5800, 1.0);
    p.line = hsla(0.0972, 0.1400, 0.9050, 1.0);
    p.line_strong = hsla(0.0944, 0.1400, 0.8450, 1.0);
    p.line_soft = hsla(0.1000, 0.1400, 0.9400, 1.0);
    p.card_ring = hsla(0.0972, 0.1400, 0.8950, 1.0);
    p.btn_ring = hsla(0.0944, 0.1400, 0.8450, 1.0);
    p.raised_ring = hsla(0.0972, 0.1400, 0.8850, 1.0);
    p.overlay_ring = hsla(0.0972, 0.1400, 0.8700, 1.0);
    p.accent = hsla(0.0694, 0.8200, 0.4600, 1.0);
    p.accent_ink = hsla(0.0650, 0.8500, 0.3700, 1.0);
    p.accent_tint = hsla(0.0833, 0.7800, 0.9450, 1.0);
    p
}

/// WCAG AAA high-contrast dark theme for accessibility & low-glare environments.
pub const fn high_contrast_dark_palette() -> AuiPalette {
    let mut p = AuiPalette::dark();
    p.page = hsla(0.6111, 0.0400, 0.0500, 1.0);
    p.canvas = hsla(0.6111, 0.0400, 0.0700, 1.0);
    p.surface = hsla(0.6111, 0.0500, 0.1000, 1.0);
    p.inset = hsla(0.6111, 0.0400, 0.0820, 1.0);
    p.field = hsla(0.6111, 0.0500, 0.1450, 1.0);
    p.hover = hsla(0.6111, 0.0500, 0.1550, 1.0);
    p.hover_strong = hsla(0.6111, 0.0500, 0.2050, 1.0);
    p.ink = hsla(0.0000, 0.0000, 0.9900, 1.0);
    p.ink_2 = hsla(0.6000, 0.0500, 0.8000, 1.0);
    p.ink_3 = hsla(0.6000, 0.0500, 0.6200, 1.0);
    p.line = hsla(0.6000, 0.0600, 0.2800, 1.0);
    p.line_strong = hsla(0.6000, 0.0600, 0.3800, 1.0);
    p.card_ring = hsla(0.0, 0.0, 1.0, 0.22);
    p.btn_ring = hsla(0.0, 0.0, 1.0, 0.24);
    p.raised_ring = hsla(0.0, 0.0, 1.0, 0.26);
    p.overlay_ring = hsla(0.0, 0.0, 1.0, 0.30);
    p.accent = hsla(0.5600, 1.0000, 0.6600, 1.0);
    p.accent_ink = hsla(0.5600, 1.0000, 0.8200, 1.0);
    p
}

/// Ambient theme context shared by all `aui-nsh` controls and primitives.
///
/// Supports both v1.0 multi-preset `AuiTheme` (`theme` signal) and v0.1 `dark: Signal<bool>`
/// callers cleanly in sync.
#[derive(Clone, Copy)]
pub struct AuiThemeContext {
    pub dark: Signal<bool>,
    pub theme: Signal<AuiTheme>,
}

impl AuiThemeContext {
    /// Read the active `AuiPalette` reactively.
    pub fn palette(self) -> AuiPalette {
        self.theme.get().palette()
    }

    /// Read whether the active theme is dark reactively.
    pub fn is_dark(self) -> bool {
        self.theme.get().is_dark()
    }

    /// Switch to any preset or custom `AuiTheme`.
    pub fn set(self, next: AuiTheme) {
        self.theme.set(next);
        if self.dark.get_untracked() != next.is_dark() {
            self.dark.set(next.is_dark());
        }
    }

    /// Toggle between standard Cool Slate Light and Dark.
    pub fn toggle_dark(self) {
        let next = if self.theme.get_untracked().is_dark() {
            AuiTheme::Light
        } else {
            AuiTheme::Dark
        };
        self.set(next);
    }
}

/// Provide AUI theme context from a v0.1 `dark: Signal<bool>` (keeps full backward compatibility).
pub fn provide_aui_theme(dark: Signal<bool>) -> AuiThemeContext {
    let initial = if dark.get_untracked() {
        AuiTheme::Dark
    } else {
        AuiTheme::Light
    };
    let theme = signal(initial);
    effect(move || {
        let is_dark = dark.get();
        let cur = theme.get_untracked();
        if cur.is_dark() != is_dark {
            theme.set(if is_dark {
                AuiTheme::Dark
            } else {
                AuiTheme::Light
            });
        }
    });
    let ctx = AuiThemeContext { dark, theme };
    provide_context(ctx);
    ctx
}

/// Provide AUI theme context from a multi-preset `Signal<AuiTheme>`.
pub fn provide_aui_theme_signal(theme: Signal<AuiTheme>) -> AuiThemeContext {
    let dark = signal(theme.get_untracked().is_dark());
    effect(move || {
        let is_dark = theme.get().is_dark();
        if dark.get_untracked() != is_dark {
            dark.set(is_dark);
        }
    });
    effect(move || {
        let is_dark = dark.get();
        let cur = theme.get_untracked();
        if cur.is_dark() != is_dark {
            theme.set(if is_dark {
                AuiTheme::Dark
            } else {
                AuiTheme::Light
            });
        }
    });
    let ctx = AuiThemeContext { dark, theme };
    provide_context(ctx);
    ctx
}

/// Read the active AUI theme context (falling back to a default light context if none provided).
pub fn use_aui_theme() -> AuiThemeContext {
    use_context::<AuiThemeContext>().unwrap_or_else(|| AuiThemeContext {
        dark: signal(false),
        theme: signal(AuiTheme::Light),
    })
}

/// Read the current `AuiPalette` reactively from context.
pub fn use_aui_palette() -> AuiPalette {
    use_aui_theme().palette()
}

/// Lightweight `Copy` reactive palette handle captured at component construction time.
///
/// Reads the full ambient `AuiThemeContext` (`Light`, `Dark`, `WarmPaper`, `HighContrast`,
/// `Custom`) whenever mounted inside `AuiRoot`, while honoring standalone or overridden
/// `dark: Signal<bool>` signals without walking reactive context frames inside style closures.
#[derive(Clone, Copy)]
pub struct AuiPaletteHandle {
    ctx: Option<AuiThemeContext>,
    dark: Signal<bool>,
}

impl AuiPaletteHandle {
    /// Resolve the active `AuiPalette` reactively.
    pub fn get(self) -> AuiPalette {
        let d = self.dark.get();
        if let Some(ctx) = self.ctx {
            let t = ctx.theme.get();
            if t.is_dark() == d {
                return t.palette();
            }
        }
        AuiPalette::for_dark(d)
    }
}

/// Capture an `AuiPaletteHandle` in the current reactive scope so `.style_with(...)`,
/// `canvas(...)`, and `aui_icon_reactive(...)` closures react to all 4 themes + `Custom`.
pub fn aui_palette_handle(dark: Signal<bool>) -> AuiPaletteHandle {
    AuiPaletteHandle {
        ctx: use_context::<AuiThemeContext>(),
        dark,
    }
}

/// Convert `Hsla` to RGBA `(r, g, b, a)` in `0.0..=1.0`.
pub fn hsla_to_rgba(c: Hsla) -> (f32, f32, f32, f32) {
    let h = ((c.h % 1.0) + 1.0) % 1.0;
    let s = c.s.clamp(0.0, 1.0);
    let l = c.l.clamp(0.0, 1.0);
    if s <= 1e-6 {
        return (l, l, l, c.a);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue_to_rgb = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (
        hue_to_rgb(h + 1.0 / 3.0),
        hue_to_rgb(h),
        hue_to_rgb(h - 1.0 / 3.0),
        c.a,
    )
}

/// Convert RGBA `(r, g, b, a)` in `0.0..=1.0` back to `Hsla`.
pub fn rgba_to_hsla(r: f32, g: f32, b: f32, a: f32) -> Hsla {
    let r = r.clamp(0.0, 1.0);
    let g = g.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d <= 1e-6 {
        return hsla(0.0, 0.0, l, a.clamp(0.0, 1.0));
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - r).abs() <= 1e-6 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() <= 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h /= 6.0;
    hsla(h, s, l, a.clamp(0.0, 1.0))
}

/// Linear sRGB mix of `a` (weight `1 - t`) and `b` (weight `t`), matching CSS `color-mix()`.
pub fn mix_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let (ar, ag, ab, aa) = hsla_to_rgba(a);
    let (br, bg, bb, ba) = hsla_to_rgba(b);
    rgba_to_hsla(
        ar + (br - ar) * t,
        ag + (bg - ag) * t,
        ab + (bb - ab) * t,
        aa + (ba - aa) * t,
    )
}

/// Return `c` with its alpha multiplied/overridden to `alpha`.
pub fn with_alpha(c: Hsla, alpha: f32) -> Hsla {
    hsla(c.h, c.s, c.l, alpha.clamp(0.0, 1.0))
}

/// Derive `(fill, border, ink)` from a single mid-lightness tag hue per `palette.tags.tokens.json`.
pub fn derive_tag_colors(p: AuiPalette, base: Hsla) -> (Hsla, Hsla, Hsla) {
    if p.dark {
        let fill = mix_hsla(p.surface, base, 0.34);
        let border = fill;
        let ink = mix_hsla(hsla(0.0, 0.0, 1.0, 1.0), base, 0.86);
        (fill, border, ink)
    } else {
        let fill = mix_hsla(p.surface, base, 0.18);
        let border = mix_hsla(p.surface, base, 0.32);
        let ink = mix_hsla(p.ink, base, 0.92);
        (fill, border, ink)
    }
}

/// Derive `(fill, border, ink)` for workflow status pills (`To do`, `In progress`, `Done`).
pub fn derive_status_colors(p: AuiPalette, base: Hsla) -> (Hsla, Hsla, Hsla) {
    if p.dark {
        let fill = mix_hsla(p.surface, base, 0.34);
        let border = fill;
        let ink = mix_hsla(hsla(0.0, 0.0, 1.0, 1.0), base, 0.86);
        (fill, border, ink)
    } else {
        let fill = mix_hsla(p.surface, base, 0.20);
        let border = mix_hsla(p.surface, base, 0.34);
        let ink = mix_hsla(p.ink, base, 0.92);
        (fill, border, ink)
    }
}

/// Map a supplier category / flavor tag name deterministically to an `AuiTagHue`.
pub fn tag_hue_for_name(name: &str) -> AuiTagHue {
    match name.to_lowercase().as_str() {
        "organic" | "mint" | "vegan" | "pistachio" | "dairy-free" => AuiTagHue::Green,
        "gelato" | "artisan" | "small-batch" | "berry" => AuiTagHue::Purple,
        "wholesale" | "cold-chain" | "import" | "regional" => AuiTagHue::Cyan,
        "waffle" | "cones" | "caramel" | "honey" | "vanilla" => AuiTagHue::Amber,
        "chocolate" | "cocoa" | "roaster" | "spiced" => AuiTagHue::Orange,
        "citrus" | "sorbet" | "lemon" | "mango" => AuiTagHue::Yellow,
        "strawberry" | "cherry" | "fruit" | "seasonal" => AuiTagHue::Pink,
        "priority" | "urgent" | "alert" => AuiTagHue::Red,
        "packaging" | "cups" | "eco" | "compostable" => AuiTagHue::Lime,
        "specialty" | "matcha" | "espresso" | "limited" => AuiTagHue::Magenta,
        _ => {
            let hash = name
                .bytes()
                .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
            const ALL: [AuiTagHue; 10] = [
                AuiTagHue::Amber,
                AuiTagHue::Lime,
                AuiTagHue::Yellow,
                AuiTagHue::Purple,
                AuiTagHue::Orange,
                AuiTagHue::Cyan,
                AuiTagHue::Red,
                AuiTagHue::Magenta,
                AuiTagHue::Green,
                AuiTagHue::Pink,
            ];
            ALL[hash % ALL.len()]
        }
    }
}

/// Context-aware resting card chrome (`surface` bg, `RADIUS_CARD`, `card_ring`, `shadow_card`).
/// Automatically tracks `AuiTheme` from `AuiRoot` / `provide_aui_theme*`.
pub fn aui_surface_card() -> View {
    let ctx = use_aui_theme();
    view()
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .border_1()
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface)
                .border_color(p.card_ring)
                .shadow(p.shadow_card())
        })
}

/// Context-aware floating popover/menu chrome (`surface` bg, `RADIUS_CARD`, `overlay_ring`, `shadow_overlay`).
pub fn aui_surface_popover() -> View {
    let ctx = use_aui_theme();
    view()
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .border_1()
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface)
                .border_color(p.overlay_ring)
                .shadow(p.shadow_overlay())
        })
}

/// Apply canonical AUI resting card chrome (v0.1 compat signature taking explicit `dark`).
pub fn aui_card_box(dark: Signal<bool>) -> View {
    let pal = aui_palette_handle(dark);
    view()
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .border_1()
        .style_with(move |s| {
            let p = pal.get();
            s.bg(p.surface)
                .border_color(p.card_ring)
                .shadow(p.shadow_card())
        })
}

/// Apply canonical AUI floating popover/menu chrome (v0.1 compat signature taking explicit `dark`).
pub fn aui_popover_box(dark: Signal<bool>) -> View {
    let pal = aui_palette_handle(dark);
    view()
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .border_1()
        .style_with(move |s| {
            let p = pal.get();
            s.bg(p.surface)
                .border_color(p.overlay_ring)
                .shadow(p.shadow_overlay())
        })
}
