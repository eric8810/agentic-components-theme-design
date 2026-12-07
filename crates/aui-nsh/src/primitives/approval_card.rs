//! `ApprovalCard` — Multi-question agent approval flow with true compositor vertical slide
//! viewport (`bind_translate_y` + `spring_slide()`), `aui_rolling_digit` odometer counter,
//! 480ms radio auto-advance, true `Vec<usize>` multi-select checkboxes, custom input, and
//! dismiss/reopen + submitted summary bar.

use std::collections::HashMap;

use nsh_core::{element::input, prelude::*};

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_button, aui_icon_button},
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionKind {
    Radio,
    Check,
}

#[derive(Clone, Debug)]
pub struct ApprovalQuestion {
    pub prompt: String,
    pub kind: QuestionKind,
    pub options: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ApprovalCardProps {
    pub questions: Vec<ApprovalQuestion>,
    pub resettable: bool,
}

impl Default for ApprovalCardProps {
    fn default() -> Self {
        Self {
            questions: vec![
                ApprovalQuestion {
                    prompt: "How many flavors should we launch?".to_string(),
                    kind: QuestionKind::Radio,
                    options: vec![
                        "Three (core line)".to_string(),
                        "Five (full case)".to_string(),
                        "Just one hero".to_string(),
                    ],
                },
                ApprovalQuestion {
                    prompt: "Which mix-ins should we stock?".to_string(),
                    kind: QuestionKind::Check,
                    options: vec![
                        "Chocolate chips".to_string(),
                        "Waffle bits".to_string(),
                        "Sprinkles".to_string(),
                    ],
                },
                ApprovalQuestion {
                    prompt: "Which market do we enter first?".to_string(),
                    kind: QuestionKind::Radio,
                    options: vec![
                        "Food trucks".to_string(),
                        "Grocery freezers".to_string(),
                        "Scoop shops".to_string(),
                    ],
                },
            ],
            resettable: true,
        }
    }
}

/// Render `ApprovalCard` with rolling odometer, vertical sliding question viewport,
/// 480ms auto-advance on radio picks, multi-select checkboxes, custom freeform input, and reopen.
pub fn approval_card(
    props: ApprovalCardProps,
    dark: Signal<bool>,
    on_submitted: Option<Box<dyn Fn(HashMap<usize, Vec<usize>>) + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let total = props.questions.len().max(1);
    let qi = signal(0usize);
    let prev_qi = stored(0usize);
    let answers: Signal<HashMap<usize, Vec<usize>>> = signal(HashMap::new());
    let custom_text: Signal<HashMap<usize, String>> = signal(HashMap::new());
    let sent = signal(false);
    let open = signal(true);
    let advance_timer = stored(None::<Spawned<()>>);
    let submitted_cb = stored(on_submitted);

    let clear_advance = move || {
        if let Some(t) = advance_timer.replace(None) {
            t.cancel();
        }
    };

    let submit_all = move || {
        clear_advance();
        sent.set(true);
        let snap = answers.get_untracked();
        submitted_cb.with(|cb| {
            if let Some(f) = cb {
                f(snap);
            }
        });
    };

    let questions = props.questions.clone();
    let resettable = props.resettable;

    // 1. Dismissed state -> compact reopen bar
    let dismissed_view = move || {
        aui_fade_up(
            0.0,
            aui_card_box(dark)
                .w_full()
                .px(px(12.0))
                .py(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text("Approval dismissed")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                )
                .child(aui_button(
                    "Reopen",
                    AuiButtonVariant::Secondary,
                    AuiButtonSize::Sm,
                    dark,
                    move || open.set(true),
                )),
        )
    };

    // 2. Submitted summary state
    let questions_summary = questions.clone();
    let submitted_view = move || {
        let q_list = questions_summary.clone();
        let mut summary_items = view().flex().flex_col().gap(px(6.0));
        let ans_snap = answers.get();
        let cust_snap = custom_text.get();
        for (idx, q) in q_list.iter().enumerate() {
            let picked = ans_snap.get(&idx).cloned().unwrap_or_default();
            let custom_val = cust_snap.get(&idx).cloned().unwrap_or_default();
            let answer_label = if !custom_val.trim().is_empty() {
                custom_val
            } else if picked.is_empty() {
                "Skipped".to_string()
            } else {
                picked
                    .iter()
                    .filter_map(|&oi| q.options.get(oi))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let q_prompt = q.prompt.clone();
            summary_items = summary_items.child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        text(q_prompt)
                            .text_size(px(12.5))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_2)
                            }),
                    )
                    .child(
                        text(answer_label)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink)
                            }),
                    ),
            );
        }

        aui_fade_up(
            0.0,
            aui_card_box(dark)
                .w_full()
                .flex()
                .flex_col()
                .child(
                    view()
                        .px(px(12.0))
                        .py(px(10.0))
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
                                .gap(px(7.0))
                                .child(
                                    view()
                                        .w(px(18.0))
                                        .h(px(18.0))
                                        .rounded(px(RADIUS_PILL))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .style_with(move |s| {
                                            s.bg(_aui_pal.get().success_tint)
                                        })
                                        .child(aui_icon_reactive(AuiIcon::Check, 11.0, move || {
                                            _aui_pal.get().success
                                        })),
                                )
                                .child(
                                    text("Approved")
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink)
                                        }),
                                ),
                        )
                        .child(when(
                            move || resettable,
                            move || {
                                aui_button(
                                    "Edit",
                                    AuiButtonVariant::Ghost,
                                    AuiButtonSize::Xs,
                                    dark,
                                    move || {
                                        sent.set(false);
                                        qi.set(0);
                                    },
                                )
                            },
                        )),
                )
                .child(view().p(px(12.0)).child(summary_items)),
        )
    };

    // 3. Active interactive card with directional compositor vertical slide-in at true Taffy (0,0)
    let questions_active = questions.clone();
    let active_card = move || {
        let qs_inner = questions_active.clone();
        let active_viewport = dynamic(move || {
            let q_idx = qi.get().min(qs_inner.len().saturating_sub(1));
            let prev = prev_qi.replace(q_idx);
            let dir = if q_idx > prev {
                1.0f32
            } else if q_idx < prev {
                -1.0f32
            } else {
                0.0f32
            };
            let q = &qs_inner[q_idx];
        let prompt = q.prompt.clone();
        let kind = q.kind;
        let opts = q.options.clone();

        let mut opts_col = view().flex().flex_col().gap(px(5.0));
        for (o_idx, opt) in opts.iter().enumerate() {
            let opt_label = opt.clone();
            let row_hov = signal(false);
            let is_picked = move || {
                answers
                    .get()
                    .get(&q_idx)
                    .map(|v| v.contains(&o_idx))
                    .unwrap_or(false)
            };

            let indicator = view()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(if kind == QuestionKind::Radio {
                    RADIUS_PILL
                } else {
                    4.0
                }))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .transition_colors()
                .duration(DUR_FAST_MS)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    if is_picked() {
                        s.bg(p.ink).border_color(p.ink)
                    } else {
                        s.bg(p.surface).border_color(p.line_strong)
                    }
                })
                .child(when(is_picked, move || {
                    if kind == QuestionKind::Radio {
                        aui_pop_in(
                            0.0,
                            view()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded(px(RADIUS_PILL))
                                .style_with(move |s| {
                                    s.bg(_aui_pal.get().on_primary)
                                }),
                        )
                        .into_element()
                    } else {
                        aui_pop_in(
                            0.0,
                            aui_icon_reactive(AuiIcon::Check, 11.0, move || {
                                _aui_pal.get().on_primary
                            }),
                        )
                        .into_element()
                    }
                }));

            opts_col = opts_col.child(aui_press(
                PRESS_SCALE_ROW,
                view()
                    .h(px(34.0))
                    .px(px(10.0))
                    .rounded(px(RADIUS_CONTROL))
                    .border_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| row_hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| row_hov.set(false))
                    .on_press(move || {
                        let mut map = answers.get_untracked();
                        match kind {
                            QuestionKind::Radio => {
                                map.insert(q_idx, vec![o_idx]);
                                answers.set(map);
                                clear_advance();
                                let task = aui_after(APPROVAL_AUTO_ADVANCE_MS, move || {
                                    if q_idx + 1 >= total {
                                        submit_all();
                                    } else {
                                        qi.set(q_idx + 1);
                                    }
                                });
                                advance_timer.replace(task);
                            }
                            QuestionKind::Check => {
                                let entry = map.entry(q_idx).or_default();
                                if let Some(pos) = entry.iter().position(|&x| x == o_idx) {
                                    entry.remove(pos);
                                } else {
                                    entry.push(o_idx);
                                }
                                answers.set(map);
                            }
                        }
                    })
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        let picked = is_picked();
                        let hov = row_hov.get();
                        s.bg(if picked || hov { p.hover } else { p.surface })
                            .border_color(if picked { p.line_strong } else { p.line })
                    })
                    .child(indicator)
                    .child(
                        text(opt_label)
                            .text_size(px(13.0))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                    ),
            ));
        }

        let custom_input = input()
            .h(px(32.0))
            .w_full()
            .px(px(10.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .text_size(px(12.5))
            .placeholder("Something else…")
            .value(move || {
                custom_text
                    .get()
                    .get(&q_idx)
                    .cloned()
                    .unwrap_or_default()
            })
            .on_change(move |val: &str| {
                let mut map = custom_text.get_untracked();
                map.insert(q_idx, val.to_string());
                custom_text.set(map);
            })
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(p.field).border_color(p.line).text_color(p.ink)
            });

        let mut panel = view()
            .w_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(
                text(prompt)
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink)),
            )
            .child(opts_col)
            .child(custom_input);

        if dir != 0.0 && !clock.is_instant() && !reduce_motion() {
            let sy = animated_value(dir * 32.0);
            let op = animated_value(0.0);
            let anim = Animation::parallel([
                Animation::spring(&sy, 0.0, spring_slide()),
                Animation::timing(&op, 1.0, Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG)),
            ]);
            let _ = anim.start();
            panel = panel.bind_translate_y(&sy).bind_opacity(&op);
        }
            panel
        });

        aui_card_box(dark)
            .w_full()
            .flex()
            .flex_col()
            // Header bar with rolling odometer `1 / N` + up/down nav + dismiss
            .child(
                view()
                    .px(px(12.0))
                    .py(px(8.0))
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
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .child(aui_rolling_digit(
                                move || qi.get() + 1,
                                move || _aui_pal.get().ink,
                                12.5,
                            ))
                            .child(
                                text(format!("/ {}", total))
                                    .text_size(px(12.5))
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_3)
                                    }),
                            ),
                    )
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .child(aui_icon_button(AuiIcon::ChevronUp, 13.0, 26.0, dark, move || {
                                clear_advance();
                                let cur = qi.get_untracked();
                                if cur > 0 {
                                    qi.set(cur - 1);
                                }
                            }))
                            .child(aui_icon_button(
                                AuiIcon::ChevronDown,
                                13.0,
                                26.0,
                                dark,
                                move || {
                                    clear_advance();
                                    let cur = qi.get_untracked();
                                    if cur + 1 < total {
                                        qi.set(cur + 1);
                                    }
                                },
                            ))
                            .child(aui_icon_button(AuiIcon::Close, 13.0, 26.0, dark, move || {
                                clear_advance();
                                open.set(false);
                            })),
                    ),
            )
            // Clipped sliding viewport (exact Taffy hit-test coordinates!)
            .child(view().w_full().overflow_hidden().child(active_viewport))
            // Action footer
            .child(
                view()
                    .px(px(12.0))
                    .py(px(9.0))
                    .border_t_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .style_with(move |s| s.border_color(_aui_pal.get().line))
                    .child(aui_button(
                        "Skip",
                        AuiButtonVariant::Ghost,
                        AuiButtonSize::Sm,
                        dark,
                        move || {
                            clear_advance();
                            let cur = qi.get_untracked();
                            if cur + 1 >= total {
                                submit_all();
                            } else {
                                qi.set(cur + 1);
                            }
                        },
                    ))
                    .child(when(
                        move || qi.get() + 1 < total,
                        move || {
                            aui_button(
                                "Next",
                                AuiButtonVariant::Primary,
                                AuiButtonSize::Sm,
                                dark,
                                move || {
                                    clear_advance();
                                    qi.set((qi.get_untracked() + 1).min(total - 1));
                                },
                            )
                        },
                    ))
                    .child(when(
                        move || qi.get() + 1 >= total,
                        move || {
                            aui_button(
                                "Confirm",
                                AuiButtonVariant::Primary,
                                AuiButtonSize::Sm,
                                dark,
                                move || submit_all(),
                            )
                        },
                    )),
            )
    };

    view()
        .w_full()
        .child(when(move || !open.get(), dismissed_view))
        .child(when(move || open.get() && sent.get(), submitted_view))
        .child(when(move || open.get() && !sent.get(), active_card))
}
