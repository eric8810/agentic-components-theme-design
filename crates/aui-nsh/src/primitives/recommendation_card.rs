//! `RecommendationCard` — Ranked agent recommendation with 3-bar confidence meter,
//! inline `AuiEntityChip` / `AuiValuePill`, smooth `aui_collapsible` `Alternatives`
//! drawer, option promotion, and `Accept` -> `Accepted` state.

use nsh_core::prelude::*;

use crate::{
    atoms::{
        AuiButtonSize, AuiButtonVariant, aui_button, aui_entity_chip, aui_value_pill,
    },
    icons::{AuiIcon, aui_chevron_animated},
    motion::*,
    theme::*,
};

struct RecOption {
    short: &'static str,
    signal: usize,
    label: &'static str,
    cta: &'static str,
    accent_cta: bool,
}

const OPTIONS: &[RecOption] = &[
    RecOption {
        short: "Reorder from Cone King · 7-day lead",
        signal: 3,
        label: "High confidence",
        cta: "Accept",
        accent_cta: true,
    },
    RecOption {
        short: "Switch to Vanilla Madagascar",
        signal: 2,
        label: "Needs review",
        cta: "Configure",
        accent_cta: false,
    },
    RecOption {
        short: "Full restock across every SKU",
        signal: 0,
        label: "No signal",
        cta: "Accept full restock",
        accent_cta: false,
    },
];

fn signal_meter(bars_lit: usize, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let mut row = view().flex().flex_row().items_end().gap(px(2.0));
    for idx in 0..3 {
        let h = match idx {
            0 => 6.0,
            1 => 9.0,
            _ => 12.0,
        };
        let lit = idx < bars_lit;
        row = row.child(
            view()
                .w(px(3.0))
                .h(px(h))
                .rounded(px(1.5))
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let col = if !lit {
                        p.line_strong
                    } else if bars_lit >= 3 {
                        p.success
                    } else {
                        p.warning
                    };
                    s.bg(col)
                }),
        );
    }
    row
}

/// Render `RecommendationCard` matching `RecommendationCard.vue` 1:1.
pub fn recommendation_card(dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let selected = signal(0usize);
    let open = signal(false);
    let accepted = signal(false);

    let body = view()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(7.0))
        .child(
            text("Want me to place this restock order?")
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink)),
        )
        .child(when(
            move || selected.get() == 0,
            move || {
                aui_fade_up(
                    0.0,
                    view()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            text("Reorder waffle cones from")
                                .text_size(px(13.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        )
                        .child(aui_entity_chip(
                            "Cone King",
                            Some(AuiTagHue::Amber.base_color()),
                            dark,
                        ))
                        .child(
                            text("with lead time")
                                .text_size(px(13.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        )
                        .child(aui_value_pill("7 days", dark)),
                )
            },
        ))
        .child(when(
            move || selected.get() == 1,
            move || {
                aui_fade_up(
                    0.0,
                    view()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            text("Switch vanilla to")
                                .text_size(px(13.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        )
                        .child(aui_value_pill("Vanilla Madagascar", dark))
                        .child(
                            text("for peak season.")
                                .text_size(px(13.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        ),
                )
            },
        ))
        .child(when(
            move || selected.get() == 2,
            move || {
                aui_fade_up(
                    0.0,
                    text("Fall back to a full restock across every SKU.")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
            },
        ));

    // Smooth collapsible Alternatives drawer
    let alternatives = aui_collapsible(
        move || open.get(),
        move || {
            dynamic(move || {
                let cur = selected.get();
                let mut col = view()
                    .px(px(12.0))
                    .py(px(10.0))
                    .border_t_1()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(p.inset).border_color(p.line)
                    })
                    .child(
                        text("Other options")
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_3)
                            }),
                    );

                for (idx, opt) in OPTIONS.iter().enumerate() {
                    if idx == cur {
                        continue;
                    }
                    let hov = signal(false);
                    col = col.child(aui_press(
                        PRESS_SCALE_ROW,
                        view()
                            .px(px(8.0))
                            .py(px(7.0))
                            .rounded(px(RADIUS_CONTROL))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .cursor(Cursor::Pointer)
                            .transition_colors()
                            .duration(DUR_INSTANT_MS)
                            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                            .on_press(move || {
                                selected.set(idx);
                                accepted.set(false);
                            })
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
                                    .gap(px(8.0))
                                    .child(signal_meter(opt.signal, dark))
                                    .child(
                                        text(opt.short)
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink)
                                            }),
                                    ),
                            )
                            .child(
                                text(opt.label)
                                    .text_size(px(11.5))
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_3)
                                    }),
                            ),
                    ));
                }
                col
            })
            .into_element()
        },
    );

    let footer = view()
        .px(px(12.0))
        .py(px(9.0))
        .border_t_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .style_with(move |s| s.border_color(_aui_pal.get().line))
        .child(dynamic(move || {
            let opt = &OPTIONS[selected.get()];
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.0))
                .child(signal_meter(opt.signal, dark))
                .child(
                    text(opt.label)
                        .text_size(px(12.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                )
        }))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child({
                    let alt_hov = signal(false);
                    aui_press(
                        PRESS_SCALE,
                        view()
                            .h(px(27.0))
                            .px(px(10.0))
                            .rounded(px(RADIUS_PILL))
                            .border_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .cursor(Cursor::Pointer)
                            .transition_colors()
                            .duration(DUR_INSTANT_MS)
                            .on_mouse_enter(move |_: &MouseEvent| alt_hov.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| alt_hov.set(false))
                            .on_press(move || open.set(!open.get_untracked()))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(if alt_hov.get() || open.get() {
                                    p.hover
                                } else {
                                    p.surface
                                })
                                .border_color(p.btn_ring)
                                .shadow(p.shadow_btn())
                            })
                            .child(
                                text("Alternatives")
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            )
                            .child(aui_chevron_animated(
                                AuiIcon::ChevronDown,
                                11.5,
                                move || open.get(),
                                180.0,
                                move || _aui_pal.get().ink_3,
                            )),
                    )
                })
                .child(dynamic(move || {
                    let is_acc = accepted.get();
                    let opt = &OPTIONS[selected.get()];
                    let variant = if is_acc {
                        AuiButtonVariant::Success
                    } else if opt.accent_cta {
                        AuiButtonVariant::Accent
                    } else {
                        AuiButtonVariant::Primary
                    };
                    let lbl = if is_acc { "Accepted" } else { opt.cta };
                    aui_button(lbl, variant, AuiButtonSize::Sm, dark, move || {
                        accepted.set(true);
                    })
                })),
        );

    aui_fade_up(
        0.0,
        aui_card_box(dark)
            .w_full()
            .max_w(px(384.0))
            .flex()
            .flex_col()
            .child(body)
            .child(alternatives)
            .child(footer),
    )
}
