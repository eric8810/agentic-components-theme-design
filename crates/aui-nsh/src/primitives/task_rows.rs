//! `TaskRows` — Capsules (`22px <-> 14px` animated radius morph) & List task execution rows
//! with timed sequence choreography (pending -> failed -> retry -> done), native spinning
//! `aui_progress_ring`, vector check/close badges, and `aui_collapsible` detail disclosure.

use nsh_core::prelude::*;

use crate::{
    atoms::aui_progress_ring,
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskRowsVariant {
    Capsules,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskRowStatus {
    Done,
    Running,
    Sequence,
}

#[derive(Clone, Debug)]
pub struct TaskRowItem {
    pub key: String,
    pub label: String,
    pub amount: String,
    pub status: TaskRowStatus,
    pub details: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct TaskRowsProps {
    pub variant: TaskRowsVariant,
    pub rows: Vec<TaskRowItem>,
}

impl Default for TaskRowsProps {
    fn default() -> Self {
        Self {
            variant: TaskRowsVariant::Capsules,
            rows: vec![
                TaskRowItem {
                    key: "verify".to_string(),
                    label: "Verified vendor records".to_string(),
                    amount: "12 suppliers".to_string(),
                    status: TaskRowStatus::Done,
                    details: vec![
                        ("Matched tax and contact IDs".to_string(), "12/12".to_string()),
                        ("Flagged stale records".to_string(), "0".to_string()),
                    ],
                },
                TaskRowItem {
                    key: "index".to_string(),
                    label: "Build reorder task list".to_string(),
                    amount: "7 SKUs".to_string(),
                    status: TaskRowStatus::Running,
                    details: vec![
                        ("Reading POS export".to_string(), "3 files".to_string()),
                        ("Scoring stockout risk".to_string(), "68%".to_string()),
                    ],
                },
                TaskRowItem {
                    key: "draft".to_string(),
                    label: "Draft supplier emails".to_string(),
                    amount: "2 messages".to_string(),
                    status: TaskRowStatus::Sequence,
                    details: vec![
                        ("Cone supplier follow-up".to_string(), "draft".to_string()),
                        ("Pistachio reorder note".to_string(), "draft".to_string()),
                    ],
                },
            ],
        }
    }
}

/// Render `TaskRows` (`Capsules` or `List`) with timed status choreography and spring collapsible details.
pub fn task_rows(props: TaskRowsProps, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    // ticks: 0..2 = pending, 3 = failed (brief error badge), 4+ = recovered & done!
    let tick = signal(if clock.is_instant() { 4usize } else { 0usize });

    if !clock.is_instant() {
        let schedule = [600u64, 1500, 3200, 4600];
        for (i, &ms) in schedule.iter().enumerate() {
            let next_tick = i + 1;
            let _ = aui_after(ms, move || tick.set(next_tick));
        }
    }

    let is_list = props.variant == TaskRowsVariant::List;
    let mut wrap = view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if is_list { 0.0 } else { 8.0 }));

    if is_list {
        wrap = wrap
            .rounded(px(RADIUS_CARD))
            .border_1()
            .overflow_hidden()
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(p.surface)
                    .border_color(p.card_ring)
                    .shadow(p.shadow_card())
            });
    }

    let row_count = props.rows.len();
    for (idx, row) in props.rows.into_iter().enumerate() {
        let manual_open = signal(None::<bool>);
        let auto_open_key = row.key == "index";
        let is_open = move || {
            manual_open
                .get()
                .unwrap_or_else(|| auto_open_key && tick.get() == 2)
        };
        let status = row.status;
        let label = row.label.clone();
        let amount = row.amount.clone();
        let details = row.details.clone();
        let hov = signal(false);

        let badge = dynamic(move || {
            let t = tick.get();
            let p = _aui_pal.get();
            match status {
                TaskRowStatus::Done => green_check_badge(dark),
                TaskRowStatus::Sequence if t >= 4 => green_check_badge(dark),
                TaskRowStatus::Sequence if t == 3 => red_fail_badge(dark),
                TaskRowStatus::Running => {
                    if t >= 4 {
                        green_check_badge(dark)
                    } else {
                        aui_progress_ring(22.0, 2.0, p.line, p.accent, true, 0.34)
                    }
                }
                TaskRowStatus::Sequence => {
                    aui_progress_ring(22.0, 2.0, p.line, p.ink_3, false, 0.22)
                }
            }
        });

        let header = view()
            .px(px(12.0))
            .py(px(10.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
            .on_press(move || manual_open.set(Some(!is_open())))
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if hov.get() {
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
                    .gap(px(10.0))
                    .child(badge)
                    .child(
                        text(label)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink)
                            }),
                    ),
            )
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        text(amount)
                            .text_size(px(12.0))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_3)
                            }),
                    )
                    .child(aui_chevron_animated(
                        AuiIcon::ChevronDown,
                        13.0,
                        is_open,
                        180.0,
                        move || _aui_pal.get().ink_3,
                    )),
            );

        let body = aui_collapsible(is_open, move || {
            let mut dcol = view()
                .px(px(14.0))
                .pb(px(10.0))
                .pt(px(2.0))
                .flex()
                .flex_col()
                .gap(px(5.0));
            for (d_lbl, d_meta) in &details {
                let dl = d_lbl.clone();
                let dm = d_meta.clone();
                dcol = dcol.child(
                    view()
                        .pl(px(30.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text(dl)
                                .text_size(px(12.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        )
                        .child(
                            text(dm)
                                .text_size(px(11.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                        ),
                );
            }
            dcol.into_element()
        });

        let mut item = view().w_full().flex().flex_col().child(header).child(body);
        if !is_list {
            item = item
                .border_1()
                .overflow_hidden()
                .transition_all()
                .duration(DUR_EXPAND_MS)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let r = if is_open() { 14.0 } else { 22.0 };
                    s.rounded(px(r))
                        .bg(p.surface)
                        .border_color(p.card_ring)
                        .shadow(p.shadow_card())
                });
        } else if idx + 1 < row_count {
            item = item
                .border_b_1()
                .style_with(move |s| s.border_color(_aui_pal.get().line));
        }

        wrap = wrap.child(aui_fade_up((idx as f32) * 80.0, item));
    }

    wrap
}

fn green_check_badge(dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    aui_pop_in(
        0.0,
        view()
            .w(px(22.0))
            .h(px(22.0))
            .rounded(px(RADIUS_PILL))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .style_with(move |s| s.bg(_aui_pal.get().success))
            .child(aui_icon_reactive(AuiIcon::Check, 12.0, move || {
                _aui_pal.get().on_accent
            })),
    )
}

fn red_fail_badge(dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    aui_pop_in(
        0.0,
        view()
            .w(px(22.0))
            .h(px(22.0))
            .rounded(px(RADIUS_PILL))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .style_with(move |s| s.bg(_aui_pal.get().danger))
            .child(aui_icon_reactive(AuiIcon::Close, 11.0, move || {
                _aui_pal.get().on_accent
            })),
    )
}
