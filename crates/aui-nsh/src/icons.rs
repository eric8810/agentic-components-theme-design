//! High-DPI native vector icon renderer backed by `tokens/icons.tokens.json`.
//!
//! Parses each normalized SVG `d` string ONCE into a cached `nsh_core::canvas::Path`
//! and paints directly onto NSH's native `CanvasView` (`CGContext` on macOS) with
//! crisp rounded caps/joins and reactive `currentColor` or explicit color support.
//! Zero Unicode placeholder glyphs anywhere.

use std::{collections::HashMap, sync::{Mutex, OnceLock}};

use nsh_core::{
    SvgPaint,
    canvas::{FillRule, LineCap, LineJoin, Path, svg_path},
    prelude::*,
};

pub use crate::generated::icons_gen::{AuiIcon, IconGlyph};

static PATH_CACHE: OnceLock<Mutex<HashMap<&'static str, Path>>> = OnceLock::new();

fn cached_path(d: &'static str) -> Path {
    let map = PATH_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().expect("icon path cache poisoned");
    if let Some(existing) = guard.get(d) {
        return existing.clone();
    }
    let parsed = svg_path(d);
    guard.insert(d, parsed.clone());
    parsed
}

/// Build a `Painter` for `icon` at `size` points, using `currentColor` inherited
/// from the element's `.text_color(...)` (updates automatically on theme or hover changes!).
pub fn icon_painter_current_color(icon: AuiIcon, size: f32, stroke_override: Option<f32>) -> Painter {
    let g = icon.glyph();
    let scale = size / g.view_box;
    let mut p = Painter::new()
        .save()
        .scale(scale, scale)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);

    if !g.fills.is_empty() {
        p = p.fill_style_from_view(SvgPaint::CurrentColor);
        for d in g.fills {
            let path = cached_path(d);
            p = p.fill_path(&path, FillRule::NonZero);
        }
    }

    if !g.strokes.is_empty() {
        let sw = stroke_override.unwrap_or(g.stroke_width).max(0.5);
        p = p
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_width(sw);
        for d in g.strokes {
            let path = cached_path(d);
            p = p.stroke_path(&path);
        }
    }

    p.restore()
}

/// Build a `Painter` for `icon` at `size` points with an explicit `Hsla` color.
pub fn icon_painter_colored(
    icon: AuiIcon,
    size: f32,
    color: Hsla,
    stroke_override: Option<f32>,
) -> Painter {
    let g = icon.glyph();
    let scale = size / g.view_box;
    let mut p = Painter::new()
        .save()
        .scale(scale, scale)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);

    if !g.fills.is_empty() {
        p = p.fill_color(color);
        for d in g.fills {
            let path = cached_path(d);
            p = p.fill_path(&path, FillRule::NonZero);
        }
    }

    if !g.strokes.is_empty() {
        let sw = stroke_override.unwrap_or(g.stroke_width).max(0.5);
        p = p.stroke_color(color).line_width(sw);
        for d in g.strokes {
            let path = cached_path(d);
            p = p.stroke_path(&path);
        }
    }

    p.restore()
}

/// Render an `AuiIcon` inheriting its parent/own `text_color` (`currentColor`).
pub fn aui_icon(icon: AuiIcon, size: f32) -> CanvasView {
    canvas(icon_painter_current_color(icon, size, None))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
}

/// Render an `AuiIcon` with a custom stroke weight, inheriting `currentColor`.
pub fn aui_icon_stroke(icon: AuiIcon, size: f32, stroke_width: f32) -> CanvasView {
    canvas(icon_painter_current_color(icon, size, Some(stroke_width)))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
}

/// Render an `AuiIcon` with an explicit static `Hsla` color.
pub fn aui_icon_colored(icon: AuiIcon, size: f32, color: Hsla) -> CanvasView {
    canvas(icon_painter_colored(icon, size, color, None))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
}

/// Render an `AuiIcon` whose color updates reactively from `color_fn` (e.g. light/dark toggle).
pub fn aui_icon_reactive(
    icon: AuiIcon,
    size: f32,
    color_fn: impl Fn() -> Hsla + 'static,
) -> CanvasView {
    canvas(icon_painter_current_color(icon, size, None))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .style_with(move |s| s.text_color(color_fn()))
}

/// Render a smooth compositor-rotated chevron (`0deg` closed -> `open_deg` open).
pub fn aui_chevron_animated(
    icon: AuiIcon,
    size: f32,
    open: impl Fn() -> bool + 'static,
    open_deg: f32,
    color_fn: impl Fn() -> Hsla + 'static,
) -> View {
    let initial = if untracked(&open) { open_deg } else { 0.0 };
    let angle = animated_value(initial);
    let clock = crate::motion::use_aui_clock();
    effect(move || {
        let target = if open() { open_deg } else { 0.0 };
        if clock.is_instant() {
            angle.set(target);
        } else {
            let _ = angle.timing(target, crate::motion::DUR_FAST_MS, crate::motion::EASE_OUT_STRONG);
        }
    });
    view()
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bind_rotate(&angle)
        .child(aui_icon_reactive(icon, size, color_fn))
}
