//! Core reusable AUI Atoms for NSH:
//! `AuiButton`, `AuiIconButton`, `AuiSwitch`, `AuiThemeToggle`, `AuiEntityChip`,
//! `AuiValuePill`, `AuiTagPill`, `AuiStatusPill`, `AuiProgressRing`, `AuiEqualizer`,
//! `AuiCodeBlock`, and `AuiGlideList`.

use nsh_core::{
    SvgPaint,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuiButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Accent,
    Success,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuiButtonSize {
    Xs,
    Sm,
    Md,
}

/// Canonical AUI tactile button with spring press scale (`0.96`), hairline ring,
/// multi-layer `shadow_btn`, and 1px top specular highlight on filled variants.
pub fn aui_button(
    label: impl Into<String>,
    variant: AuiButtonVariant,
    size: AuiButtonSize,
    dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> View {
    aui_button_with_icon(None, label, variant, size, dark, on_press)
}

/// Canonical AUI button with an optional leading vector `AuiIcon`.
pub fn aui_button_with_icon(
    icon: Option<AuiIcon>,
    label: impl Into<String>,
    variant: AuiButtonVariant,
    size: AuiButtonSize,
    dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let label = label.into();
    let (h_px, px_pad, font_sz, radius, icon_sz) = match size {
        AuiButtonSize::Xs => (24.0, 8.0, 12.0, RADIUS_CHIP, 12.0),
        AuiButtonSize::Sm => (27.0, 11.0, 12.5, RADIUS_PILL, 13.0),
        AuiButtonSize::Md => (32.0, 12.0, 13.0, RADIUS_CONTROL, 14.0),
    };
    let hovered = signal(false);

    let fg_fn = move || {
        let p = _aui_pal.get();
        match variant {
            AuiButtonVariant::Primary => p.on_primary,
            AuiButtonVariant::Accent | AuiButtonVariant::Success | AuiButtonVariant::Danger => {
                p.on_accent
            }
            AuiButtonVariant::Secondary => p.ink,
            AuiButtonVariant::Ghost => {
                if hovered.get() {
                    p.ink
                } else {
                    p.ink_2
                }
            }
        }
    };

    let mut inner = view()
        .h(px(h_px))
        .px(px(px_pad))
        .rounded(px(radius))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .cursor(Cursor::Pointer)
        .transition_colors()
        .duration(DUR_INSTANT_MS)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(on_press)
        .style_with(move |s| {
            let p = _aui_pal.get();
            let hov = hovered.get();
            match variant {
                AuiButtonVariant::Primary => {
                    let bg = if hov {
                        mix_hsla(p.ink, p.surface, 0.12)
                    } else {
                        p.ink
                    };
                    s.bg(bg).shadow(AuiPalette::shadow_filled_highlight())
                }
                AuiButtonVariant::Accent => {
                    let bg = if hov {
                        mix_hsla(p.accent, p.ink, 0.10)
                    } else {
                        p.accent
                    };
                    s.bg(bg).shadow(AuiPalette::shadow_filled_highlight())
                }
                AuiButtonVariant::Success => {
                    let bg = if hov {
                        mix_hsla(p.success, p.ink, 0.10)
                    } else {
                        p.success
                    };
                    s.bg(bg).shadow(AuiPalette::shadow_filled_highlight())
                }
                AuiButtonVariant::Danger => {
                    let bg = if hov {
                        mix_hsla(p.danger, p.ink, 0.10)
                    } else {
                        p.danger
                    };
                    s.bg(bg).shadow(AuiPalette::shadow_filled_highlight())
                }
                AuiButtonVariant::Secondary => s
                    .bg(if hov { p.hover } else { p.surface })
                    .border_1()
                    .border_color(p.btn_ring)
                    .shadow(p.shadow_btn()),
                AuiButtonVariant::Ghost => s.bg(if hov {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                }),
            }
        });

    if let Some(ic) = icon {
        inner = inner.child(aui_icon_reactive(ic, icon_sz, fg_fn));
    }
    if !label.is_empty() {
        inner = inner.child(
            text(label)
                .text_size(px(font_sz))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(fg_fn())),
        );
    }

    aui_press(PRESS_SCALE, inner)
}

/// Canonical 28x28 square icon button with `0.94` tactile spring scale and hover fill.
pub fn aui_icon_button(
    icon: AuiIcon,
    icon_size: f32,
    box_size: f32,
    dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let hovered = signal(false);
    let inner = view()
        .w(px(box_size))
        .h(px(box_size))
        .rounded(px(RADIUS_CONTROL))
        .flex()
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .transition_colors()
        .duration(DUR_INSTANT_MS)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(on_press)
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(if hovered.get() {
                p.hover
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
        })
        .child(aui_icon_reactive(icon, icon_size, move || {
            let p = _aui_pal.get();
            if hovered.get() { p.ink } else { p.ink_3 }
        }));

    aui_press(PRESS_SCALE_ICON, inner)
}

/// Native spring-animated AUI Switch (`32x18` pill track + `14px` elevated thumb).
pub fn aui_switch(checked: Signal<bool>, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let knob_x = animated_value(if untracked(|| checked.get()) { 14.0 } else { 0.0 });

    effect(move || {
        let target = if checked.get() { 14.0 } else { 0.0 };
        if clock.is_instant() {
            knob_x.set(target);
        } else {
            let _ = knob_x.spring(target, spring_glide());
        }
    });

    view()
        .w(px(32.0))
        .h(px(18.0))
        .p(px(2.0))
        .rounded(px(RADIUS_PILL))
        .flex()
        .flex_row()
        .items_center()
        .cursor(Cursor::Pointer)
        .transition_colors()
        .duration(DUR_FAST_MS)
        .on_press(move || checked.set(!checked.get_untracked()))
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(if checked.get() {
                p.ink
            } else {
                p.hover_strong
            })
        })
        .child(
            view()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(RADIUS_PILL))
                .bind_translate_x(&knob_x)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(if checked.get() { p.on_primary } else { p.surface })
                        .shadow(p.shadow_btn())
                }),
        )
}

/// Expanded Light/Dark segmented pill theme toggle with animated sliding indicator thumb,
/// plus compact single-icon variant for collapsed sidebar (`52px`).
pub fn aui_theme_toggle(dark: Signal<bool>, compact: bool) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    if compact {
        let hovered = signal(false);
        return aui_press(
            PRESS_SCALE_ICON,
            view()
                .w(px(32.0))
                .h(px(32.0))
                .rounded(px(RADIUS_CONTROL))
                .flex()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .transition_colors()
                .duration(DUR_INSTANT_MS)
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                .on_press(move || dark.set(!dark.get_untracked()))
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(if hovered.get() {
                        p.hover
                    } else {
                        hsla(0.0, 0.0, 0.0, 0.0)
                    })
                })
                .child(when(
                    move || dark.get(),
                    move || {
                        aui_pop_in(
                            0.0,
                            aui_icon_reactive(AuiIcon::Sun, 15.0, move || {
                                _aui_pal.get().ink_2
                            }),
                        )
                    },
                ))
                .child(when(
                    move || !dark.get(),
                    move || {
                        aui_pop_in(
                            0.0,
                            aui_icon_reactive(AuiIcon::Moon, 14.0, move || {
                                _aui_pal.get().ink_2
                            }),
                        )
                    },
                )),
        );
    }

    let thumb_x = animated_value(if untracked(|| dark.get()) { 28.0 } else { 0.0 });
    effect(move || {
        let target = if dark.get() { 28.0 } else { 0.0 };
        if clock.is_instant() {
            thumb_x.set(target);
        } else {
            let _ = thumb_x.spring(target, spring_glide());
        }
    });

    view()
        .relative()
        .w(px(62.0))
        .h(px(30.0))
        .p(px(3.0))
        .rounded(px(RADIUS_PILL))
        .flex()
        .flex_row()
        .items_center()
        .border_1()
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.field).border_color(p.line)
        })
        .child(
            // Sliding active pill thumb
            view()
                .absolute()
                .top(px(2.0))
                .left(px(2.0))
                .w(px(28.0))
                .h(px(24.0))
                .rounded(px(RADIUS_PILL))
                .bind_translate_x(&thumb_x)
                .border_1()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface)
                        .border_color(p.card_ring)
                        .shadow(p.shadow_btn())
                }),
        )
        .child(
            view()
                .w(px(28.0))
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .on_press(move || dark.set(false))
                .child(aui_icon_reactive(AuiIcon::Sun, 13.0, move || {
                    let p = _aui_pal.get();
                    if !dark.get() { p.ink } else { p.ink_3 }
                })),
        )
        .child(
            view()
                .w(px(28.0))
                .h(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .on_press(move || dark.set(true))
                .child(aui_icon_reactive(AuiIcon::Moon, 12.5, move || {
                    let p = _aui_pal.get();
                    if dark.get() { p.ink } else { p.ink_3 }
                })),
        )
}

/// Entity chip (`@Sarah`, `SCOOP-412`, `scoopdata.io`) with optional colored dot or letter badge.
pub fn aui_entity_chip(
    label: impl Into<String>,
    dot_color: Option<Hsla>,
    dark: Signal<bool>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let mut chip = view()
        .h(px(22.0))
        .px(px(7.0))
        .rounded(px(RADIUS_CHIP))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .border_1()
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.surface).border_color(p.line)
        });

    if let Some(c) = dot_color {
        chip = chip.child(view().w(px(6.0)).h(px(6.0)).rounded(px(RADIUS_PILL)).bg(c));
    }

    chip.child(
        text(label.into())
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
    )
}

/// Compact mono value / metric pill (`+12 -4`, `340ms`, `2/4`).
pub fn aui_value_pill(label: impl Into<String>, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    view()
        .h(px(21.0))
        .px(px(6.0))
        .rounded(px(RADIUS_CHIP))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.field).border_color(p.line)
        })
        .child(
            text(label.into())
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
        )
}

/// Categorical single-hue derived tag pill (`Organic`, `Gelato`, `Wholesale`, etc.).
pub fn aui_tag_pill(label: impl Into<String>, hue: AuiTagHue, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let label = label.into();
    let base = hue.base_color();
    view()
        .h(px(21.0))
        .px(px(7.0))
        .rounded(px(RADIUS_CHIP))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .border_1()
        .style_with(move |s| {
            let p = _aui_pal.get();
            let (fill, border, _) = derive_tag_colors(p, base);
            s.bg(fill).border_color(border)
        })
        .child(
            text(label)
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let (_, _, ink) = derive_tag_colors(p, base);
                    s.text_color(ink)
                }),
        )
}

/// Workflow status pill (`To do`, `In progress`, `Done`) with single-hue derivation + dot.
pub fn aui_status_pill(label: impl Into<String>, base: Hsla, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let label = label.into();
    view()
        .h(px(22.0))
        .px(px(8.0))
        .rounded(px(RADIUS_PILL))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .flex_shrink_0()
        .border_1()
        .style_with(move |s| {
            let p = _aui_pal.get();
            let (fill, border, _) = derive_status_colors(p, base);
            s.bg(fill).border_color(border)
        })
        .child(view().w(px(6.0)).h(px(6.0)).rounded(px(RADIUS_PILL)).bg(base))
        .child(
            text(label)
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let (_, _, ink) = derive_status_colors(p, base);
                    s.text_color(ink)
                }),
        )
}

/// Native `canvas` circular progress / spinning ring (`TaskRows`, `AgentScreen`).
/// Uses `KeyframeAnimation::new(Keyframes::Spin)` for silky 120fps native rotation.
pub fn aui_progress_ring(
    size: f32,
    stroke: f32,
    track_color: Hsla,
    arc_color: Hsla,
    spinning: bool,
    fraction: f32,
) -> View {
    let clock = use_aui_clock();
    let r = (size - stroke) * 0.5;
    let cx = size * 0.5;
    let cy = size * 0.5;
    let sweep = std::f32::consts::TAU * fraction.clamp(0.12, 1.0);
    let start = -std::f32::consts::FRAC_PI_2;

    let painter = Painter::new()
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        .line_width(stroke)
        .begin_path()
        .arc(cx, cy, r, 0.0, std::f32::consts::TAU)
        .stroke_color(track_color)
        .stroke()
        .begin_path()
        .arc(cx, cy, r, start, start + sweep)
        .stroke_color(arc_color)
        .stroke();

    let mut box_v = view()
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(canvas(painter).w(px(size)).h(px(size)));

    if spinning && !clock.is_instant() && !reduce_motion() {
        box_v = box_v.animation(
            KeyframeAnimation::new(Keyframes::Spin).duration(DUR_SPIN_MS),
        );
    }
    box_v
}

/// Pure-Y compositor vertical pill waveform bars rendered on native Canvas with constant bar width.
/// Uses `LineCap::Round` vertical strokes driven by `AnimatedValue` so bars scale purely along Y
/// (never thinning horizontally!). Color updates reactively via `SvgPaint::CurrentColor`.
pub fn aui_waveform_bars(
    peaks: &[f32],
    active: impl Fn() -> bool + Copy + 'static,
    bar_w: f32,
    gap: f32,
    canvas_h: f32,
    color_fn: impl Fn() -> Hsla + Copy + 'static,
) -> View {
    let clock = use_aui_clock();
    let count = peaks.len().max(1);
    let total_w = (count as f32) * bar_w + ((count.saturating_sub(1)) as f32) * gap;
    let mid_y = canvas_h * 0.5;
    let max_half = ((canvas_h - bar_w) * 0.5).max(1.5);
    let min_half = (max_half * 0.18).max(1.0);

    let mut painter = Painter::new()
        .line_cap(LineCap::Round)
        .line_width(bar_w)
        .stroke_style_from_view(SvgPaint::CurrentColor);

    let mut bars: Vec<(AnimatedValue, Animation, f32)> = Vec::with_capacity(count);
    for (idx, &peak) in peaks.iter().enumerate() {
        let peak_half = (max_half * peak.clamp(0.25, 1.0)).max(min_half + 0.5);
        let init_half = if untracked(active) {
            peak_half * 0.65
        } else {
            min_half
        };
        let half_h = animated_value(init_half);
        let up_ms = 240.0 + ((idx % 5) as f32) * 52.0;
        let dn_ms = 240.0 + ((idx % 4) as f32) * 44.0;
        let anim = Animation::sequence([
            Animation::timing(&half_h, peak_half, Timing::new(up_ms, Easing::EaseInOut)),
            Animation::timing(&half_h, min_half, Timing::new(dn_ms, Easing::EaseInOut)),
        ])
        .looped(None);

        let x = bar_w * 0.5 + (idx as f32) * (bar_w + gap);
        let y_top = half_h.mul(-1.0).add(mid_y);
        let y_bot = half_h.add(mid_y);
        painter = painter
            .begin_path()
            .move_to(x, &y_top)
            .line_to(x, &y_bot)
            .stroke();

        bars.push((half_h, anim, peak_half));
    }

    effect(move || {
        let on = active();
        for (half_h, anim, peak_half) in &bars {
            if on && !clock.is_instant() && !reduce_motion() {
                let _ = anim.start();
            } else {
                anim.stop();
                let target = if on { *peak_half * 0.65 } else { min_half };
                if clock.is_instant() {
                    half_h.set(target);
                } else {
                    let _ = half_h.timing(target, DUR_FAST_MS, EASE_OUT_STRONG);
                }
            }
        }
    });

    view()
        .w(px(total_w))
        .h(px(canvas_h))
        .flex_shrink_0()
        .child(
            canvas(painter)
                .w(px(total_w))
                .h(px(canvas_h))
                .transition_colors()
                .duration(DUR_FAST_MS)
                .style_with(move |s| s.text_color(color_fn())),
        )
}

/// 3-bar native compositor pure-Y bouncing equalizer (`PromptBar` live dictation state).
pub fn aui_equalizer(color_fn: impl Fn() -> Hsla + Copy + 'static) -> View {
    aui_waveform_bars(&[0.72, 1.0, 0.80], || true, 2.5, 2.5, 14.0, color_fn)
}

/// Canonical AUI `CodeBlock` with file/language header, copy button (`Copy` -> `Copied` green check),
/// and clean monospace code listing.
pub fn aui_code_block(
    filename: impl Into<String>,
    language: impl Into<String>,
    code: impl Into<String>,
    dark: Signal<bool>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let filename = filename.into();
    let language = language.into();
    let code_str = code.into();
    let code_copy = code_str.clone();
    let copied = signal(false);

    let mut lines_col = view().p(px(12.0)).flex().flex_col().gap(px(2.0));
    for (idx, line) in code_str.lines().enumerate() {
        let line_no = format!("{:>2}", idx + 1);
        let line_text = line.to_string();
        lines_col = lines_col.child(
            view()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .child(
                    text(line_no)
                        .w(px(18.0))
                        .text_size(px(12.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                )
                .child(
                    text(line_text)
                        .flex_1()
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        );
    }

    aui_card_box(dark)
        .w_full()
        .flex()
        .flex_col()
        .child(
            view()
                .px(px(12.0))
                .py(px(8.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .border_b_1()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.inset).border_color(p.line)
                })
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(aui_icon_reactive(AuiIcon::FileCode, 14.0, move || {
                            _aui_pal.get().ink_3
                        }))
                        .child(
                            text(filename)
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(aui_value_pill(language, dark)),
                )
                .child({
                    let copy_hov = signal(false);
                    aui_press(
                        PRESS_SCALE,
                        view()
                            .h(px(26.0))
                            .px(px(8.0))
                            .rounded(px(RADIUS_CHIP))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .cursor(Cursor::Pointer)
                            .transition_colors()
                            .duration(DUR_INSTANT_MS)
                            .on_mouse_enter(move |_: &MouseEvent| copy_hov.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| copy_hov.set(false))
                            .on_press(move || {
                                let _ = set_clipboard(code_copy.clone());
                                copied.set(true);
                                let _ = aui_after(1500, move || copied.set(false));
                            })
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(if copied.get() {
                                    p.success_tint
                                } else if copy_hov.get() {
                                    p.hover_strong
                                } else {
                                    p.hover
                                })
                            })
                            .child(when(
                                move || copied.get(),
                                move || {
                                    aui_pop_in(
                                        0.0,
                                        aui_icon_reactive(AuiIcon::Check, 13.0, move || {
                                            _aui_pal.get().success
                                        }),
                                    )
                                },
                            ))
                            .child(when(
                                move || !copied.get(),
                                move || {
                                    aui_icon_reactive(AuiIcon::Copy, 13.0, move || {
                                        _aui_pal.get().ink_2
                                    })
                                },
                            ))
                            .child(
                                text(move || {
                                    if copied.get() {
                                        "Copied".to_string()
                                    } else {
                                        "Copy".to_string()
                                    }
                                })
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    s.text_color(if copied.get() { p.success } else { p.ink_2 })
                                }),
                            ),
                    )
                }),
        )
        .child(lines_col)
}

/// Real compositor-sliding GlideMenu container: renders an animated background pill that
/// glides smoothly via `AnimatedValue` + `spring_glide()` to whichever row index is hovered!
pub fn aui_glide_menu(
    row_height: f32,
    row_gap: f32,
    dark: Signal<bool>,
    items: Vec<AnyElement>,
    hovered_idx: Signal<Option<usize>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let pill_y = animated_value(0.0);
    let pill_op = animated_value(0.0);

    effect(move || {
        match hovered_idx.get() {
            Some(idx) => {
                let target_y = (idx as f32) * (row_height + row_gap);
                if clock.is_instant() {
                    pill_y.set(target_y);
                    pill_op.set(1.0);
                } else {
                    let _ = pill_y.spring(target_y, spring_glide());
                    let _ = pill_op.timing(1.0, DUR_INSTANT_MS, EASE_OUT_STRONG);
                }
            }
            None => {
                if clock.is_instant() {
                    pill_op.set(0.0);
                } else {
                    let _ = pill_op.timing(0.0, DUR_FAST_MS, EASE_OUT_STRONG);
                }
            }
        }
    });

    let mut list = view().flex().flex_col().gap(px(row_gap));
    for (idx, item) in items.into_iter().enumerate() {
        list = list.child(
            view()
                .h(px(row_height))
                .w_full()
                .on_mouse_enter(move |_: &MouseEvent| hovered_idx.set(Some(idx)))
                .child(item),
        );
    }

    view()
        .relative()
        .w_full()
        .on_mouse_leave(move |_: &MouseEvent| hovered_idx.set(None))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(row_height))
                .rounded(px(RADIUS_CONTROL))
                .pointer_events(PointerEvents::None)
                .bind_translate_y(&pill_y)
                .bind_opacity(&pill_op)
                .style_with(move |s| s.bg(_aui_pal.get().hover)),
        )
        .child(list)
}
