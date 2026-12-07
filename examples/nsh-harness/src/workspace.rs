//! Spreadsheet Workspace (`Suppliers` view tabs + `RecordsTable` + `PropertyConfig`
//! inspector) and `UseThisModal` ("Fork this harness") matching Vue 1:1.

use aui_nsh::{
    AuiButtonSize, AuiButtonVariant, AuiIcon, aui_after, aui_backdrop_overlay, aui_button,
    aui_button_with_icon, aui_icon_button, aui_icon_reactive, aui_overlay_presence,
    aui_pop_presence, aui_press, aui_switch,
    motion::{DUR_SPIN_MS, PRESS_SCALE},
    primitives::records_table,
    theme::{
        HEADER_BAR_H, RADIUS_CARD, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_MODAL, RADIUS_WINDOW,
        use_aui_theme,
    },
};
use nsh_core::prelude::*;

use crate::scenarios::spreadsheet_views;

/// Render the left-hand Suppliers spreadsheet workspace (`Main 60`, `Gelato 17`, `Wholesale 12`, `Dairy-free 9`).
pub fn suppliers_workspace(
    active_view: Signal<String>,
    prop_view: Signal<Option<String>>,
    dark: Signal<bool>,
) -> View {
    let theme = use_aui_theme().theme;
    let view_filter = signal(Some("Main".to_string()));
    effect(move || {
        view_filter.set(Some(active_view.get()));
    });

    let views_bar = view()
        .h(px(HEADER_BAR_H))
        .px(px(12.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .style_with(move |s| {
            let p = theme.get().palette();
            s.bg(p.surface).border_color(p.line)
        })
        .child(dynamic(move || {
            let p = theme.get().palette();
            let tabs = spreadsheet_views(p.ink_3);
            let cur = active_view.get();
            let mut row = view().flex().flex_row().items_center().gap(px(4.0));
            for tab in tabs {
                let name = tab.name.to_string();
                let name_click = name.clone();
                let is_cur = cur == tab.name;
                row = row.child(aui_press(
                    PRESS_SCALE,
                    view()
                        .h(px(28.0))
                        .px(px(9.0))
                        .rounded(px(RADIUS_CONTROL))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .cursor(Cursor::Pointer)
                        .on_press(move || active_view.set(name_click.clone()))
                        .style_with(move |s| {
                            let p = theme.get().palette();
                            s.bg(if is_cur {
                                p.hover
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(view().w(px(7.0)).h(px(7.0)).rounded(px(2.5)).bg(tab.dot))
                        .child(
                            text(name)
                                .text_size(px(12.5))
                                .font_weight(if is_cur {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .style_with(move |s| {
                                    let p = theme.get().palette();
                                    s.text_color(if is_cur { p.ink } else { p.ink_2 })
                                }),
                        )
                        .child(
                            text(tab.count.to_string())
                                .text_size(px(11.0))
                                .style_with(move |s| {
                                    s.text_color(theme.get().palette().ink_3)
                                }),
                        ),
                ));
            }
            row
        }))
        .child(aui_button_with_icon(
            Some(AuiIcon::Sliders),
            "Configure",
            AuiButtonVariant::Ghost,
            AuiButtonSize::Xs,
            dark,
            move || prop_view.set(Some(active_view.get_untracked())),
        ));

    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .rounded(px(RADIUS_WINDOW))
        .overflow_hidden()
        .border_1()
        .flex()
        .flex_col()
        .style_with(move |s| {
            let p = theme.get().palette();
            s.bg(p.surface)
                .border_color(p.card_ring)
                .shadow(p.shadow_card())
        })
        .child(views_bar)
        .child(records_table(
            view_filter,
            dark,
            Some(Box::new(move |v| prop_view.set(Some(v)))),
        ))
}

/// Docked `PropertyConfig` inspector matching `PropertyConfig.vue` 1:1.
pub fn property_config_inspector(
    prop_view: Signal<Option<String>>,
    active_view: Signal<String>,
    dark: Signal<bool>,
) -> View {
    let theme = use_aui_theme().theme;
    let grounding = signal(false);
    let recomputing = signal(false);

    let step_view = move |dir: isize| {
        let names = ["Main", "Gelato", "Wholesale", "Dairy-free"];
        let cur = prop_view
            .get_untracked()
            .unwrap_or_else(|| "Main".to_string());
        let idx = names.iter().position(|&n| n == cur).unwrap_or(0) as isize;
        let next = names[(idx + dir + names.len() as isize) as usize % names.len()].to_string();
        prop_view.set(Some(next.clone()));
        active_view.set(next);
    };

    view()
        .flex_1()
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .child(
            view()
                .h(px(HEADER_BAR_H))
                .px(px(14.0))
                .border_b_1()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .style_with(move |s| s.border_color(theme.get().palette().line))
                .child(
                    text("Property configuration")
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(theme.get().palette().ink)),
                )
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(2.0))
                        .child(aui_icon_button(AuiIcon::ChevronLeft, 14.0, 26.0, dark, move || {
                            step_view(-1);
                        }))
                        .child(aui_icon_button(AuiIcon::ChevronRight, 14.0, 26.0, dark, move || {
                            step_view(1);
                        }))
                        .child(aui_icon_button(AuiIcon::Close, 13.0, 26.0, dark, move || {
                            prop_view.set(None);
                        })),
                ),
        )
        .child(
            scroll().flex_1().min_h(px(0.0)).min_w(px(0.0)).child(
                view()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        text(move || {
                            format!(
                                "{} suppliers",
                                prop_view.get().unwrap_or_else(|| "Main".to_string())
                            )
                        })
                        .text_size(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .style_with(move |s| s.text_color(theme.get().palette().ink)),
                    )
                    // Metadata rows
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(prop_row(
                                "Type",
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(aui_icon_reactive(AuiIcon::AlignLeft, 13.5, move || {
                                        theme.get().palette().ink_3
                                    }))
                                    .child(
                                        text("View filter")
                                            .text_size(px(13.0))
                                            .style_with(move |s| {
                                                s.text_color(theme.get().palette().ink)
                                            }),
                                    ),
                            ))
                            .child(prop_row(
                                "Model",
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(aui_icon_reactive(AuiIcon::SparkleSoft, 14.0, move || {
                                        theme.get().palette().accent
                                    }))
                                    .child(
                                        text("Sprinkles 5")
                                            .text_size(px(13.0))
                                            .style_with(move |s| {
                                                s.text_color(theme.get().palette().ink)
                                            }),
                                    ),
                            ))
                            .child(prop_row("Grounding", aui_switch(grounding, dark))),
                    )
                    // Rule prompt box
                    .child(
                        view()
                            .p(px(12.0))
                            .rounded(px(RADIUS_CARD))
                            .border_1()
                            .style_with(move |s| {
                                let p = theme.get().palette();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(
                                text(move || {
                                    format!(
                                        "Only surface {} suppliers with a strong, recent connection — nothing else.",
                                        prop_view.get().unwrap_or_else(|| "Main".to_string())
                                    )
                                })
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    s.text_color(theme.get().palette().ink_2)
                                }),
                            ),
                    )
                    // Recompute button with spinning refresh icon
                    .child(aui_press(
                        PRESS_SCALE,
                        view()
                            .h(px(34.0))
                            .px(px(12.0))
                            .rounded(px(RADIUS_CONTROL))
                            .border_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(7.0))
                            .cursor(Cursor::Pointer)
                            .on_press(move || {
                                recomputing.set(true);
                                let _ = aui_after(900, move || recomputing.set(false));
                            })
                            .style_with(move |s| {
                                let p = theme.get().palette();
                                s.bg(p.surface)
                                    .border_color(p.btn_ring)
                                    .shadow(p.shadow_btn())
                            })
                            .child(dynamic(move || {
                                let icon = aui_icon_reactive(AuiIcon::Refresh, 13.5, move || {
                                    theme.get().palette().ink_2
                                });
                                if recomputing.get() {
                                    view()
                                        .animation(
                                            KeyframeAnimation::new(Keyframes::Spin)
                                                .duration(DUR_SPIN_MS),
                                        )
                                        .child(icon)
                                } else {
                                    view().child(icon)
                                }
                            }))
                            .child(
                                text(move || {
                                    if recomputing.get() {
                                        "Recomputing…".to_string()
                                    } else {
                                        "Recompute stale fields".to_string()
                                    }
                                })
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(theme.get().palette().ink)
                                }),
                            ),
                    ))
                    // Integration links
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(bolt_row("Use webhooks to integrate with other tools"))
                            .child(bolt_row("Configure a Zapier integration")),
                    )
                    // Delete action
                    .child(aui_button_with_icon(
                        Some(AuiIcon::Trash),
                        "Delete property",
                        AuiButtonVariant::Ghost,
                        AuiButtonSize::Md,
                        dark,
                        move || prop_view.set(None),
                    )),
            ),
        )
}

fn prop_row(label: &'static str, right: impl IntoElement) -> View {
    let theme = use_aui_theme().theme;
    view()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(label)
                .text_size(px(12.5))
                .style_with(move |s| s.text_color(theme.get().palette().ink_3)),
        )
        .child(right)
}

fn bolt_row(label: &'static str) -> View {
    let theme = use_aui_theme().theme;
    let hov = signal(false);
    view()
        .px(px(8.0))
        .py(px(7.0))
        .rounded(px(RADIUS_CHIP))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .cursor(Cursor::Pointer)
        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
        .style_with(move |s| {
            let p = theme.get().palette();
            s.bg(if hov.get() {
                p.hover
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
        })
        .child(aui_icon_reactive(AuiIcon::Bolt, 14.0, move || {
            theme.get().palette().warning
        }))
        .child(
            text(label)
                .text_size(px(12.5))
                .style_with(move |s| s.text_color(theme.get().palette().ink_2)),
        )
}

const AGENT_PROMPT: &str = "Add the Beautiful UI agent harness (aui-nsh crate) to my NSH app.\n\n\
1. Depend on crates/aui-nsh for all 15 primitives, vector icons, and native compositor motion.\n\
2. Compile tokens/*.tokens.json with scripts/generate-tokens.py for zero-drift light/dark parity.\n\
3. Replace scenarios.rs with your own agent backend stream.";

const CLONE_CMD: &str = "git clone https://github.com/slev12397/beautiful-ui.git";

/// Fullscreen "Fork this harness" modal (`UseThisModal.vue` 1:1) with native `.backdrop_blur(2px)`.
pub fn use_this_modal(open: Signal<bool>, dark: Signal<bool>) -> AnyElement {
    let theme = use_aui_theme().theme;
    let copied_prompt = signal(false);
    let copied_clone = signal(false);

    aui_overlay_presence(
        move || open.get(),
        175,
        move |visible| {
            let backdrop = aui_backdrop_overlay(visible, 0.0, Some(move || open.set(false)));
            let panel = overlay()
                .inset_0()
                .pointer_events(move || {
                    if visible.get() {
                        PointerEvents::BoxNone
                    } else {
                        PointerEvents::None
                    }
                })
                .flex()
                .items_center()
                .justify_center()
                .on_cancel(move || {
                    if open.get_untracked() {
                        open.set(false);
                    }
                })
                .child(
                    aui_pop_presence(
                        visible,
                        view()
                            .w(px(520.0))
                            .rounded(px(RADIUS_MODAL))
                            .border_1()
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .style_with(move |s| {
                                let p = theme.get().palette();
                                s.bg(p.surface)
                                    .border_color(p.overlay_ring)
                                    .shadow(p.shadow_overlay())
                            })
                        .child(
                            view()
                                .p(px(18.0))
                                .border_b_1()
                                .flex()
                                .flex_row()
                                .items_start()
                                .justify_between()
                                .gap(px(12.0))
                                .style_with(move |s| {
                                    s.border_color(theme.get().palette().line)
                                })
                                .child(
                                    view()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(
                                            text("Fork this harness")
                                                .text_size(px(16.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .style_with(move |s| {
                                                    s.text_color(theme.get().palette().ink)
                                                }),
                                        )
                                        .child(
                                            text("This whole harness is open source. Hand these instructions to your coding agent to drop `aui-nsh` into your product.")
                                                .text_size(px(12.5))
                                                .style_with(move |s| {
                                                    s.text_color(theme.get().palette().ink_2)
                                                }),
                                        ),
                                )
                                .child(aui_icon_button(AuiIcon::Close, 14.0, 28.0, dark, move || {
                                    open.set(false);
                                })),
                        )
                        .child(
                            view()
                                .p(px(18.0))
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(
                                    text("Give this to your agent")
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(theme.get().palette().ink_3)
                                        }),
                                )
                                .child(
                                    view()
                                        .p(px(12.0))
                                        .rounded(px(RADIUS_CARD))
                                        .border_1()
                                        .style_with(move |s| {
                                            let p = theme.get().palette();
                                            s.bg(p.field).border_color(p.line)
                                        })
                                        .child(
                                            text(AGENT_PROMPT)
                                                .text_size(px(12.0))
                                                .style_with(move |s| {
                                                    s.text_color(theme.get().palette().ink_2)
                                                }),
                                        ),
                                )
                                .child(dynamic(move || {
                                    if copied_prompt.get() {
                                        aui_button_with_icon(
                                            Some(AuiIcon::Check),
                                            "Copied to clipboard",
                                            AuiButtonVariant::Success,
                                            AuiButtonSize::Md,
                                            dark,
                                            || {},
                                        )
                                    } else {
                                        aui_button_with_icon(
                                            Some(AuiIcon::Copy),
                                            "Copy instructions",
                                            AuiButtonVariant::Primary,
                                            AuiButtonSize::Md,
                                            dark,
                                            move || {
                                                let _ = set_clipboard(AGENT_PROMPT);
                                                copied_prompt.set(true);
                                                let _ = aui_after(1800, move || {
                                                    copied_prompt.set(false)
                                                });
                                            },
                                        )
                                    }
                                }))
                                .child(
                                    text("Or clone it yourself")
                                        .pt(px(4.0))
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(theme.get().palette().ink_3)
                                        }),
                                )
                                .child(
                                    view()
                                        .px(px(10.0))
                                        .py(px(8.0))
                                        .rounded(px(RADIUS_CONTROL))
                                        .border_1()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.0))
                                        .style_with(move |s| {
                                            let p = theme.get().palette();
                                            s.bg(p.field).border_color(p.line)
                                        })
                                        .child(
                                            view()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(aui_icon_reactive(
                                                    AuiIcon::Terminal,
                                                    13.5,
                                                    move || theme.get().palette().ink_3,
                                                ))
                                                .child(
                                                    text(CLONE_CMD)
                                                        .text_size(px(12.0))
                                                        .style_with(move |s| {
                                                            s.text_color(theme.get().palette().ink)
                                                        }),
                                                ),
                                        )
                                        .child(aui_button(
                                            if copied_clone.get() { "Copied" } else { "Copy" },
                                            AuiButtonVariant::Secondary,
                                            AuiButtonSize::Xs,
                                            dark,
                                            move || {
                                                let _ = set_clipboard(CLONE_CMD);
                                                copied_clone.set(true);
                                                let _ = aui_after(1500, move || {
                                                    copied_clone.set(false)
                                                });
                                            },
                                        )),
                                ),
                        ),
                    )
                    .max_w(percentage(0.92)),
                );

            vec![backdrop.into_element(), panel.into_element()]
        },
    )
}
