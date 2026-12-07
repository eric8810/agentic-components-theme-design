//! `InsightCards` — 3-page analytical insight carousel (`Compare`, `Anomaly`, `Allocation`)
//! featuring native `canvas(painter)` smooth Catmull-Rom dual curves, interactive scrub
//! crosshair readout, Spend/Usage metric toggle, and interactive 3-segment Allocation bar.

use std::f32::consts::TAU;

use nsh_core::{
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    atoms::aui_icon_button,
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

const COMPARE_MINT: &[f32] = &[-2.9, -3.4, -3.05, -3.86, -3.52, -4.1, -3.82, -4.41];
const COMPARE_PISTACHIO: &[f32] = &[0.22, 0.58, 0.42, 0.91, 0.76, 1.08, 0.96, 1.15];
const MONTHS: &[&str] = &["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

const ANOMALY_SPEND: &[f32] = &[274.0, 289.0, 264.0, 307.0, 331.0, 1210.0, 1718.0, 2112.0];
const ANOMALY_USAGE: &[f32] = &[18.0, 19.0, 17.0, 21.0, 22.0, 58.0, 81.0, 96.0];

const ALLOC_SEGMENTS: &[(&str, &str, f32, &str)] = &[
    ("VAN", "Vanilla", 72.5, "$51,785"),
    ("CHOC", "Chocolate", 22.8, "$16,278"),
    ("MINT", "Mint", 4.7, "$3,357"),
];

const FOLLOW_PILLS: &[&str] = &[
    "Should I rebalance flavors?",
    "Get tips on cutting freezer costs",
    "If we look at seasonals, what changes?",
];

/// Catmull-Rom dense spline resampling matching `InsightCards.vue` 1:1.
fn catmull_rom(values: &[f32], per_segment: usize) -> Vec<f32> {
    if values.len() < 3 {
        return values.to_vec();
    }
    let mut out = Vec::with_capacity((values.len() - 1) * per_segment + 1);
    let n = values.len();
    for i in 0..(n - 1) {
        let p0 = values[i.saturating_sub(1)];
        let p1 = values[i];
        let p2 = values[i + 1];
        let p3 = values[(i + 2).min(n - 1)];
        for s in 0..per_segment {
            let t = (s as f32) / (per_segment as f32);
            let t2 = t * t;
            let t3 = t2 * t;
            out.push(
                0.5 * (2.0 * p1
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(values[n - 1]);
    out
}

/// Render `InsightCards` 3-page interactive carousel.
pub fn insight_cards(
    dark: Signal<bool>,
    on_follow_up: Option<Box<dyn Fn(String) + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let page = signal(0usize);
    let page_dir = stored(0.0f32);
    let compare_idx = signal(7usize);
    let anomaly_usage = signal(false);
    let anomaly_idx = signal(7usize);
    let alloc_active = signal(0usize);
    let follow_cb = stored(on_follow_up);

    let header = view()
        .px(px(12.0))
        .py(px(9.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .style_with(move |s| s.border_color(_aui_pal.get().line))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text("Insights")
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                )
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(2.0))
                        .child(aui_rolling_digit(
                            move || page.get() + 1,
                            move || _aui_pal.get().ink_2,
                            11.5,
                        ))
                        .child(
                            text("/ 3")
                                .text_size(px(11.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                        ),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(aui_icon_button(AuiIcon::ChevronLeft, 13.0, 24.0, dark, move || {
                    page_dir.replace(-1.0);
                    page.set((page.get_untracked() + 2) % 3);
                }))
                .child(aui_icon_button(AuiIcon::ChevronRight, 13.0, 24.0, dark, move || {
                    page_dir.replace(1.0);
                    page.set((page.get_untracked() + 1) % 3);
                })),
        );

    // Page 0: Compare (smooth dual Catmull-Rom Canvas curve + scrubbable crosshair)
    let page_compare = move || {
        let chart_w = 336.0f32;
        let chart_h = 152.0f32;
        let dense_mint = catmull_rom(COMPARE_MINT, 8);
        let dense_pist = catmull_rom(COMPARE_PISTACHIO, 8);
        let min_v = -5.0f32;
        let max_v = 1.9f32;
        let map_y = move |v: f32| -> f32 {
            let ratio = (v - min_v) / (max_v - min_v);
            18.0 + (1.0 - ratio) * (chart_h - 36.0)
        };
        let n_pts = dense_mint.len();
        let map_x = move |i: usize| -> f32 { (i as f32 / (n_pts - 1) as f32) * chart_w };

        let chart_canvas = canvas(move || {
            let p = _aui_pal.get();
            let sel = compare_idx.get().min(MONTHS.len() - 1);
            let sel_dense = (sel * 8).min(n_pts - 1);
            let sx = map_x(sel_dense);
            let sy_mint = map_y(dense_mint[sel_dense]);
            let sy_pist = map_y(dense_pist[sel_dense]);
            let zero_y = map_y(0.0);

            let mut pt = Painter::new()
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round)
                // Zero dashed baseline
                .stroke_color(p.line_strong)
                .line_width(1.0)
                .line_dash(&[px(4.0), px(4.0)])
                .begin_path()
                .move_to(0.0, zero_y)
                .line_to(chart_w, zero_y)
                .stroke()
                .line_dash(&[]);

            // Pistachio curve (accent blue)
            pt = pt.begin_path().move_to(map_x(0), map_y(dense_pist[0]));
            for i in 1..n_pts {
                pt = pt.line_to(map_x(i), map_y(dense_pist[i]));
            }
            pt = pt.stroke_color(p.accent).line_width(2.2).stroke();

            // Mint Chip curve (warning orange)
            pt = pt.begin_path().move_to(map_x(0), map_y(dense_mint[0]));
            for i in 1..n_pts {
                pt = pt.line_to(map_x(i), map_y(dense_mint[i]));
            }
            pt = pt.stroke_color(p.warning).line_width(2.2).stroke();

            // Vertical crosshair at selected month
            pt = pt
                .stroke_color(p.line_strong)
                .line_width(1.0)
                .begin_path()
                .move_to(sx, 8.0)
                .line_to(sx, chart_h - 8.0)
                .stroke();

            // Highlight dots
            pt = pt
                .begin_path()
                .arc(sx, sy_pist, 4.0, 0.0, TAU)
                .fill_color(p.accent)
                .fill()
                .begin_path()
                .arc(sx, sy_mint, 4.0, 0.0, TAU)
                .fill_color(p.warning)
                .fill();

            pt
        })
        .w(px(chart_w))
        .h(px(chart_h));

        // Interactive month scrub buttons underneath
        let mut month_row = view().flex().flex_row().justify_between().pt(px(2.0));
        for (i, &m) in MONTHS.iter().enumerate() {
            month_row = month_row.child(
                view()
                    .px(px(5.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| compare_idx.set(i))
                    .on_press(move || compare_idx.set(i))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(if compare_idx.get() == i {
                            p.hover
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.0)
                        })
                    })
                    .child(
                        text(m)
                            .text_size(px(10.5))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.text_color(if compare_idx.get() == i { p.ink } else { p.ink_3 })
                            }),
                    ),
            );
        }

        view()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .child(
                                text("Pistachio vs. Mint Chip")
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            )
                            .child(
                                text(move || {
                                    let idx = compare_idx.get();
                                    format!(
                                        "{} · Pistachio {:+.2}% · Mint Chip {:+.2}%",
                                        MONTHS[idx], COMPARE_PISTACHIO[idx], COMPARE_MINT[idx]
                                    )
                                })
                                .text_size(px(11.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                            ),
                    ),
            )
            .child(chart_canvas)
            .child(month_row)
    };

    // Page 1: Anomaly (Spend / Usage toggleable canvas curve + spike halo)
    let page_anomaly = move || {
        let chart_w = 336.0f32;
        let chart_h = 148.0f32;

        let chart_canvas = canvas(move || {
            let p = _aui_pal.get();
            let use_kwh = anomaly_usage.get();
            let raw = if use_kwh { ANOMALY_USAGE } else { ANOMALY_SPEND };
            let thresh = if use_kwh { 82.0 } else { 1500.0 };
            let min_v = raw.iter().copied().fold(f32::INFINITY, f32::min) * 0.65;
            let max_v = raw.iter().copied().fold(0.0f32, f32::max).max(thresh) * 1.12;
            let map_y = |v: f32| -> f32 {
                let r = (v - min_v) / (max_v - min_v);
                18.0 + (1.0 - r) * (chart_h - 34.0)
            };
            let map_x = |i: usize| -> f32 { (i as f32 / (raw.len() - 1) as f32) * chart_w };

            let mut pt = Painter::new()
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round);

            // Soft area fill under curve
            pt = pt.begin_path().move_to(0.0, chart_h - 14.0);
            for (i, &v) in raw.iter().enumerate() {
                pt = pt.line_to(map_x(i), map_y(v));
            }
            pt = pt
                .line_to(chart_w, chart_h - 14.0)
                .close_path()
                .fill_color(with_alpha(p.danger, 0.12))
                .fill();

            // Threshold dashed line
            let ty = map_y(thresh);
            pt = pt
                .stroke_color(with_alpha(p.danger, 0.45))
                .line_width(1.0)
                .line_dash(&[px(4.0), px(4.0)])
                .begin_path()
                .move_to(0.0, ty)
                .line_to(chart_w, ty)
                .stroke()
                .line_dash(&[]);

            // Line curve
            pt = pt.begin_path().move_to(map_x(0), map_y(raw[0]));
            for (i, &v) in raw.iter().enumerate().skip(1) {
                pt = pt.line_to(map_x(i), map_y(v));
            }
            pt = pt.stroke_color(p.danger).line_width(2.2).stroke();

            // Selected dot + halo
            let sel = anomaly_idx.get().min(raw.len() - 1);
            let sx = map_x(sel);
            let sy = map_y(raw[sel]);
            pt = pt
                .begin_path()
                .arc(sx, sy, 8.0, 0.0, TAU)
                .fill_color(with_alpha(p.danger, 0.22))
                .fill()
                .begin_path()
                .arc(sx, sy, 4.0, 0.0, TAU)
                .fill_color(p.danger)
                .fill();

            pt
        })
        .w(px(chart_w))
        .h(px(chart_h));

        let mut month_row = view().flex().flex_row().justify_between();
        for (i, &m) in MONTHS.iter().enumerate() {
            month_row = month_row.child(
                view()
                    .px(px(5.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .cursor(Cursor::Pointer)
                    .on_mouse_enter(move |_: &MouseEvent| anomaly_idx.set(i))
                    .on_press(move || anomaly_idx.set(i))
                    .child(
                        text(m)
                            .text_size(px(10.5))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.text_color(if anomaly_idx.get() == i { p.ink } else { p.ink_3 })
                            }),
                    ),
            );
        }

        view()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .child(
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        text("Freezer spike detected")
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink)
                                            }),
                                    )
                                    .child(aui_icon_reactive(AuiIcon::ArrowUp, 12.0, move || {
                                        _aui_pal.get().danger
                                    })),
                            )
                            .child(
                                text(move || {
                                    let idx = anomaly_idx.get();
                                    if anomaly_usage.get() {
                                        format!("{} · {} kWh (threshold 82 kWh)", MONTHS[idx], ANOMALY_USAGE[idx] as i32)
                                    } else {
                                        format!("{} · ${} (threshold $1,500)", MONTHS[idx], ANOMALY_SPEND[idx] as i32)
                                    }
                                })
                                .text_size(px(11.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                            ),
                    )
                    // Spend / Usage spring-gliding segmented toggle
                    .child({
                        let spend_ref = element_ref();
                        let usage_ref = element_ref();
                        view()
                            .relative()
                            .p(px(2.0))
                            .rounded(px(RADIUS_PILL))
                            .border_1()
                            .flex()
                            .flex_row()
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(
                                view()
                                    .absolute()
                                    .top(px(2.0))
                                    .bottom(px(2.0))
                                    .pointer_events(PointerEvents::None)
                                    .rounded(px(RADIUS_PILL))
                                    .follow(move || {
                                        Some(if anomaly_usage.get() {
                                            usage_ref
                                        } else {
                                            spend_ref
                                        })
                                    })
                                    .follow_transition(move || aui_follow_transition())
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        s.bg(p.surface).shadow(p.shadow_btn())
                                    }),
                            )
                            .child(
                                view()
                                    .element_ref(&spend_ref)
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(RADIUS_PILL))
                                    .cursor(Cursor::Pointer)
                                    .on_press(move || anomaly_usage.set(false))
                                    .child(
                                        text("Spend")
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                let p = _aui_pal.get();
                                                s.text_color(if !anomaly_usage.get() {
                                                    p.ink
                                                } else {
                                                    p.ink_3
                                                })
                                            }),
                                    ),
                            )
                            .child(
                                view()
                                    .element_ref(&usage_ref)
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(RADIUS_PILL))
                                    .cursor(Cursor::Pointer)
                                    .on_press(move || anomaly_usage.set(true))
                                    .child(
                                        text("Usage")
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                let p = _aui_pal.get();
                                                s.text_color(if anomaly_usage.get() {
                                                    p.ink
                                                } else {
                                                    p.ink_3
                                                })
                                            }),
                                    ),
                            )
                    }),
            )
            .child(chart_canvas)
            .child(month_row)
    };

    // Page 2: Allocation (Hero figure + interactive 3-segment proportional bar + legend)
    let page_allocation = move || {
        let mut bar = view()
            .w_full()
            .h(px(14.0))
            .flex()
            .flex_row()
            .gap(px(3.0));
        let mut legend = view().flex().flex_col().gap(px(6.0));

        for (idx, &(code, name, pct, amt)) in ALLOC_SEGMENTS.iter().enumerate() {
            let w_px = (330.0 * (pct / 100.0)).max(16.0);
            bar = bar.child(
                view()
                    .w(px(w_px))
                    .h(px(14.0))
                    .rounded(px(RADIUS_PILL))
                    .cursor(Cursor::Pointer)
                    .transition_all()
                    .duration(DUR_FAST_MS)
                    .on_mouse_enter(move |_: &MouseEvent| alloc_active.set(idx))
                    .on_press(move || alloc_active.set(idx))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        let base = match idx {
                            0 => p.warning,
                            1 => p.ink_2,
                            _ => p.ink_3,
                        };
                        s.bg(base).opacity(if alloc_active.get() == idx { 1.0 } else { 0.45 })
                    }),
            );

            legend = legend.child(
                view()
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(RADIUS_CHIP))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| alloc_active.set(idx))
                    .on_press(move || alloc_active.set(idx))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(if alloc_active.get() == idx {
                            p.hover
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.0)
                        })
                    })
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(view().w(px(8.0)).h(px(8.0)).rounded(px(RADIUS_PILL)).style_with(
                                move |s| {
                                    let p = _aui_pal.get();
                                    s.bg(match idx {
                                        0 => p.warning,
                                        1 => p.ink_2,
                                        _ => p.ink_3,
                                    })
                                },
                            ))
                            .child(
                                text(format!("{} · {}", code, name))
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            ),
                    )
                    .child(
                        text(format!("{} ({:.1}%)", amt, pct))
                            .text_size(px(12.0))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_2)
                            }),
                    ),
            );
        }

        view()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                view()
                    .flex()
                    .flex_col()
                    .child(
                        text("Flavor revenue mix")
                            .text_size(px(12.0))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                    )
                    .child(
                        text("$71,420")
                            .text_size(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                    ),
            )
            .child(bar)
            .child(legend)
    };

    // Quick follow-up suggestion footer pills
    let mut pills_row = view()
        .px(px(12.0))
        .pb(px(10.0))
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.0));
    for &pill in FOLLOW_PILLS {
        let p_str = pill.to_string();
        let hov = signal(false);
        pills_row = pills_row.child(aui_press(
            PRESS_SCALE,
            view()
                .px(px(9.0))
                .py(px(5.0))
                .rounded(px(RADIUS_PILL))
                .border_1()
                .cursor(Cursor::Pointer)
                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                .on_press(move || {
                    let v = p_str.clone();
                    follow_cb.with(|cb| {
                        if let Some(f) = cb {
                            f(v);
                        }
                    });
                })
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(if hov.get() { p.hover } else { p.field })
                        .border_color(p.line)
                })
                .child(
                    text(pill)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                ),
        ));
    }

    let page_viewport = view().w_full().overflow_hidden().child(dynamic(move || {
        let p_idx = page.get();
        let dx = page_dir.get() * 24.0;
        let body = match p_idx {
            0 => page_compare(),
            1 => page_anomaly(),
            _ => page_allocation(),
        };
        if dx != 0.0 {
            aui_slide_in(dx, 0.0, body)
        } else {
            body
        }
    }));

    aui_fade_up(
        0.0,
        aui_card_box(dark)
            .w(px(364.0))
            .flex()
            .flex_col()
            .child(header)
            .child(page_viewport)
            .child(pills_row),
    )
}
