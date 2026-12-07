//! `ToolChips` — Stepped tool call log with icon↔chevron hover-swap, `aui_collapsible`
//! per-row trace expansion, and `aui_hover_card` native floating diff preview overlay!

use std::collections::HashMap;

use nsh_core::prelude::*;

use crate::{
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Think,
    Write,
    Run,
    Read,
}

#[derive(Clone, Debug)]
pub struct ToolStep {
    pub kind: ToolKind,
    pub label: String,
    pub chip: String,
    pub detail: Vec<(String, bool)>, // (line, is_addition)
}

#[derive(Clone, Debug)]
pub struct ToolDiffFile {
    pub file: String,
    pub add: u32,
    pub del: u32,
    pub lines: Vec<(String, i8)>, // -1 = del, 0 = ctx, 1 = add
}

#[derive(Clone, Debug)]
pub struct ToolChipsProps {
    pub header: String,
    pub steps: Vec<ToolStep>,
    pub diffs: Vec<ToolDiffFile>,
    pub more_label: Option<String>,
}

impl Default for ToolChipsProps {
    fn default() -> Self {
        Self {
            header: "4 tool calls, 2 messages".to_string(),
            steps: vec![
                ToolStep {
                    kind: ToolKind::Think,
                    label: "Thinking".to_string(),
                    chip: "Planning the churn schedule…".to_string(),
                    detail: vec![
                        ("Weekend demand carries pistachio, so it churns first.".to_string(), false),
                        ("Batch capacity leaves two evening freezer windows.".to_string(), false),
                    ],
                },
                ToolStep {
                    kind: ToolKind::Write,
                    label: "Write 204 lines".to_string(),
                    chip: "ChurnSchedule.tsx".to_string(),
                    detail: vec![
                        ("+ const windows = slots.filter((s) => s.temp <= -12)".to_string(), true),
                        ("+ return schedule(windows, { hero: \"pistachio\" })".to_string(), true),
                    ],
                },
                ToolStep {
                    kind: ToolKind::Run,
                    label: "Rebuild and verify".to_string(),
                    chip: "npm run freeze".to_string(),
                    detail: vec![
                        ("built in 1.2s".to_string(), false),
                        ("34 checks passed".to_string(), false),
                    ],
                },
                ToolStep {
                    kind: ToolKind::Read,
                    label: "Read image".to_string(),
                    chip: "flavor-chart.png".to_string(),
                    detail: vec![
                        ("1280 x 720 · line chart, three summers.".to_string(), false),
                        ("Mint chip trends up 12% through July.".to_string(), false),
                    ],
                },
            ],
            diffs: vec![
                ToolDiffFile {
                    file: "flavors.css".to_string(),
                    add: 13,
                    del: 0,
                    lines: vec![
                        (".scoop-card {".to_string(), 0),
                        ("  gap: 14px;".to_string(), -1),
                        ("  gap: 12px;".to_string(), 1),
                        ("  container-type: inline-size;".to_string(), 1),
                        ("}".to_string(), 0),
                    ],
                },
                ToolDiffFile {
                    file: "ChurnSchedule.tsx".to_string(),
                    add: 74,
                    del: 41,
                    lines: vec![
                        ("const slots = coldSlots(week);".to_string(), 0),
                        ("const windows = slots;".to_string(), -1),
                        ("const windows = slots.filter(".to_string(), 1),
                        ("  (s) => s.temp <= -12,".to_string(), 1),
                        (");".to_string(), 1),
                    ],
                },
                ToolDiffFile {
                    file: "menu.ts".to_string(),
                    add: 8,
                    del: 2,
                    lines: vec![
                        ("export const hero = \"mint-chip\";".to_string(), -1),
                        ("export const hero = \"pistachio\";".to_string(), 1),
                    ],
                },
            ],
            more_label: Some("+2 more".to_string()),
        }
    }
}

/// Render `ToolChips` with stepped reveal, icon↔chevron hover-swap, collapsible trace rows,
/// and native `aui_hover_card` floating file diff previews.
pub fn tool_chips(props: ToolChipsProps, dark: Signal<bool>) -> View {
    tool_chips_with_done(props, dark, None)
}

/// Render `ToolChips` with an `on_done` callback fired once all tool steps and diff chips settle.
pub fn tool_chips_with_done(
    props: ToolChipsProps,
    dark: Signal<bool>,
    on_done: Option<Box<dyn Fn() + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let total = props.steps.len() + 1;
    let visible_step = signal(if clock.is_instant() { total } else { 1usize });
    let group_open = signal(true);
    let done_cb = stored(on_done);
    let done_fired = stored(false);

    let fire_done = move || {
        if !done_fired.replace(true) {
            done_cb.with(|cb| {
                if let Some(f) = cb {
                    f();
                }
            });
        }
    };

    if clock.is_instant() {
        fire_done();
    } else {
        for s in 2..=total {
            let delay = ((s - 1) as u64) * TOOL_CHIP_STEP_MS;
            let _ = aui_after(delay, move || {
                visible_step.set(s);
                if s == total {
                    fire_done();
                }
            });
        }
    }

    let header_btn = view()
        .h(px(26.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .cursor(Cursor::Pointer)
        .on_press(move || group_open.set(!group_open.get_untracked()))
        .child(aui_chevron_animated(
            AuiIcon::ChevronRight,
            12.0,
            move || group_open.get(),
            90.0,
            move || _aui_pal.get().ink_3,
        ))
        .child(
            text(props.header.clone())
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        );

    let steps = props.steps.clone();
    let diffs = props.diffs.clone();
    let more_label = props.more_label.clone();

    let body = aui_collapsible(
        move || group_open.get(),
        move || {
            let mut col = view().pt(px(4.0)).flex().flex_col().gap(px(4.0));

            for (idx, step) in steps.iter().enumerate() {
                let row_open = signal(false);
                let row_hovered = signal(false);
                let icon = match step.kind {
                    ToolKind::Think => AuiIcon::Sparkle,
                    ToolKind::Write => AuiIcon::Pencil,
                    ToolKind::Run => AuiIcon::Terminal,
                    ToolKind::Read => AuiIcon::FileText,
                };
                let label = step.label.clone();
                let chip = step.chip.clone();
                let detail = step.detail.clone();

                let trigger = view()
                    .h(px(28.0))
                    .px(px(6.0))
                    .rounded(px(RADIUS_CHIP))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| row_hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| row_hovered.set(false))
                    .on_press(move || row_open.set(!row_open.get_untracked()))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(if row_hovered.get() {
                            p.hover
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.0)
                        })
                    })
                    // Icon <-> Chevron hover-swap with pop-in micro-scale!
                    .child(
                        view()
                            .w(px(15.0))
                            .h(px(15.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(when(
                                move || !row_hovered.get() && !row_open.get(),
                                move || {
                                    aui_pop_in(
                                        0.0,
                                        aui_icon_reactive(icon, 13.0, move || {
                                            _aui_pal.get().ink_3
                                        }),
                                    )
                                },
                            ))
                            .child(when(
                                move || row_hovered.get() || row_open.get(),
                                move || {
                                    aui_pop_in(
                                        0.0,
                                        aui_chevron_animated(
                                            AuiIcon::ChevronRight,
                                            12.0,
                                            move || row_open.get(),
                                            90.0,
                                            move || _aui_pal.get().ink_2,
                                        ),
                                    )
                                },
                            )),
                    )
                    .child(
                        text(label)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_2)
                            }),
                    )
                    .child(
                        view()
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(RADIUS_CHIP))
                            .border_1()
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(
                                text(chip)
                                    .text_size(px(11.5))
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_2)
                                    }),
                            ),
                    );

                let detail_view = aui_collapsible(
                    move || row_open.get(),
                    move || {
                        let mut dcol = view()
                            .ml(px(22.0))
                            .mt(px(3.0))
                            .mb(px(4.0))
                            .pl(px(10.0))
                            .border_l_1()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .style_with(move |s| {
                                s.border_color(_aui_pal.get().line_strong)
                            });
                        for (line, is_add) in &detail {
                            let l = line.clone();
                            let add_flag = *is_add;
                            dcol = dcol.child(
                                text(l)
                                    .text_size(px(12.0))
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        s.text_color(if add_flag { p.success } else { p.ink_3 })
                                    }),
                            );
                        }
                        dcol.into_element()
                    },
                );

                col = col.child(when(
                    move || visible_step.get() > idx,
                    move || aui_fade_up(0.0, view().flex().flex_col().child(trigger.clone()).child(detail_view.clone())),
                ));
            }

            // Diff chips bar with native `aui_hover_card` floating overlay previews!
            if !diffs.is_empty() {
                let diffs_step = steps.len();
                let mut chip_row = view()
                    .pt(px(6.0))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0));

                for diff in &diffs {
                    let fname = diff.file.clone();
                    let fname_pop = diff.file.clone();
                    let add = diff.add;
                    let del = diff.del;
                    let diff_lines = diff.lines.clone();
                    let chip_hov = signal(false);

                    let chip_trigger = view()
                        .h(px(25.0))
                        .px(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .border_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .on_mouse_enter(move |_: &MouseEvent| chip_hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| chip_hov.set(false))
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(if chip_hov.get() { p.hover } else { p.surface })
                                .border_color(p.btn_ring)
                                .shadow(p.shadow_btn())
                        })
                        .child(
                            text(fname)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(
                            text(format!("+{}", add))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().success)
                                }),
                        )
                        .child(when(
                            move || del > 0,
                            move || {
                                text(format!("-{}", del))
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().danger)
                                    })
                            },
                        ));

                    let hover_preview = aui_hover_card(
                        Placement::Top,
                        Align::Start,
                        6.0,
                        140,
                        180,
                        chip_trigger,
                        move || {
                            let mut card = aui_popover_box(dark).w(px(300.0)).flex().flex_col();
                            card = card.child(
                                view()
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .border_b_1()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        s.bg(p.inset).border_color(p.line)
                                    })
                                    .child(
                                        text(fname_pop.clone())
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink)
                                            }),
                                    )
                                    .child(
                                        view()
                                            .flex()
                                            .flex_row()
                                            .gap(px(5.0))
                                            .child(
                                                text(format!("+{}", add))
                                                    .text_size(px(11.5))
                                                    .style_with(move |s| {
                                                        s.text_color(
                                                            _aui_pal.get()
                                                                .success,
                                                        )
                                                    }),
                                            )
                                            .child(
                                                text(format!("-{}", del))
                                                    .text_size(px(11.5))
                                                    .style_with(move |s| {
                                                        s.text_color(
                                                            _aui_pal.get().danger,
                                                        )
                                                    }),
                                            ),
                                    ),
                            );
                            let mut body_lines = view().py(px(6.0)).flex().flex_col();
                            for (line, tone) in &diff_lines {
                                let l = line.clone();
                                let t = *tone;
                                let prefix = match t {
                                    1 => "+",
                                    -1 => "-",
                                    _ => " ",
                                };
                                body_lines = body_lines.child(
                                    view()
                                        .px(px(10.0))
                                        .py(px(2.0))
                                        .flex()
                                        .flex_row()
                                        .gap(px(6.0))
                                        .style_with(move |s| {
                                            let p = _aui_pal.get();
                                            match t {
                                                1 => s.bg(p.success_tint),
                                                -1 => s.bg(p.danger_tint),
                                                _ => s,
                                            }
                                        })
                                        .child(
                                            text(prefix)
                                                .text_size(px(11.5))
                                                .style_with(move |s| {
                                                    let p = _aui_pal.get();
                                                    s.text_color(match t {
                                                        1 => p.success,
                                                        -1 => p.danger,
                                                        _ => p.ink_3,
                                                    })
                                                }),
                                        )
                                        .child(
                                            text(l)
                                                .text_size(px(11.5))
                                                .style_with(move |s| {
                                                    let p = _aui_pal.get();
                                                    s.text_color(match t {
                                                        1 => p.success,
                                                        -1 => p.danger,
                                                        _ => p.ink_2,
                                                    })
                                                }),
                                        ),
                                );
                            }
                            card.child(body_lines).into_element()
                        },
                    );
                    chip_row = chip_row.child(hover_preview);
                }

                if let Some(more) = &more_label {
                    let m = more.clone();
                    chip_row = chip_row.child(
                        text(m)
                            .text_size(px(12.0))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                    );
                }

                col = col.child(when(
                    move || visible_step.get() > diffs_step,
                    move || aui_fade_up(0.0, chip_row.clone()),
                ));
            }

            col.into_element()
        },
    );

    view().flex().flex_col().child(header_btn).child(body)
}

#[allow(dead_code)]
fn _keep_hashmap(_: HashMap<String, Vec<String>>) {}
