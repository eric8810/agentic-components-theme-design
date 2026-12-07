//! `DiffTable` — 2-beat staged proposed data diff table (`180ms` tint -> `440ms` settled
//! added row revealed via `aui_collapsible`), clickable red/green toggle rows with vector
//! `AuiIcon::Check` badges, and dynamic `Apply N changes` CTA -> `Applied`.

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_button},
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Debug)]
struct DiffItem {
    key: &'static str,
    flavor: &'static str,
    category: &'static str,
    supplier: &'static str,
    removed: bool,
}

const ROWS: &[DiffItem] = &[
    DiffItem {
        key: "rocky",
        flavor: "Rocky Road",
        category: "Classic",
        supplier: "aurora-scoops",
        removed: true,
    },
    DiffItem {
        key: "bubblegum",
        flavor: "Bubblegum",
        category: "Retro",
        supplier: "kumo-creamery",
        removed: true,
    },
    DiffItem {
        key: "mint",
        flavor: "Mint Chip",
        category: "Classic",
        supplier: "maple-orbit",
        removed: false,
    },
];

fn category_dot(cat: &str) -> Hsla {
    match cat {
        "Classic" => AuiTagHue::Cyan.base_color(),
        "Retro" => AuiTagHue::Pink.base_color(),
        _ => AuiTagHue::Green.base_color(),
    }
}

/// Render `DiffTable` matching `DiffTable.vue` 1:1.
pub fn diff_table(dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let stage = signal(if clock.is_instant() { 2usize } else { 0usize });
    let rocky_inc = signal(true);
    let bubblegum_inc = signal(true);
    let pistachio_inc = signal(true);
    let applied = signal(false);

    if !clock.is_instant() {
        let _ = aui_after(180, move || {
            stage.set(1);
            let _ = aui_after(260, move || {
                stage.set(2);
            });
        });
    }

    let change_count = move || {
        (if rocky_inc.get() { 1usize } else { 0 })
            + (if bubblegum_inc.get() { 1 } else { 0 })
            + (if pistachio_inc.get() { 1 } else { 0 })
    };

    let header = view()
        .px(px(12.0))
        .py(px(10.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .style_with(move |s| s.border_color(_aui_pal.get().line))
        .child(
            text("Proposed menu cleanup")
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink)),
        )
        .child(when(
            move || stage.get() >= 2 && !applied.get(),
            move || {
                text("Click changed rows to toggle")
                    .text_size(px(11.5))
                    .style_with(move |s| s.text_color(_aui_pal.get().ink_3))
            },
        ));

    let col_header = view()
        .px(px(12.0))
        .py(px(7.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.inset).border_color(p.line)
        })
        .child(
            text("Flavor")
                .w(px(140.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        )
        .child(
            text("Category")
                .w(px(110.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        )
        .child(
            text("Supplier")
                .flex_1()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        );

    let mut rows_col = view().flex().flex_col();
    for item in ROWS {
        let sig = if item.key == "rocky" {
            Some(rocky_inc)
        } else if item.key == "bubblegum" {
            Some(bubblegum_inc)
        } else {
            None
        };
        let is_removed_row = item.removed;
        let dot_c = category_dot(item.category);
        let is_red = move || {
            is_removed_row && stage.get() >= 1 && sig.map(|s| s.get()).unwrap_or(false)
        };

        let mut row = view()
            .px(px(12.0))
            .py(px(9.0))
            .border_b_1()
            .flex()
            .flex_row()
            .items_center()
            .transition_colors()
            .duration(DUR_NORMAL_MS)
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.border_color(p.line).bg(if is_red() {
                    p.danger_tint
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            });

        if let Some(toggle_sig) = sig {
            row = row.cursor(Cursor::Pointer).on_press(move || {
                if !applied.get_untracked() && stage.get_untracked() >= 2 {
                    toggle_sig.set(!toggle_sig.get_untracked());
                }
            });
        }

        row = row
            .child(
                text(item.flavor)
                    .w(px(140.0))
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.text_color(if is_red() { p.danger } else { p.ink })
                    }),
            )
            .child(
                view()
                    .w(px(110.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(view().w(px(6.0)).h(px(6.0)).rounded(px(RADIUS_PILL)).bg(dot_c))
                    .child(
                        text(item.category)
                            .text_size(px(12.5))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.text_color(if is_red() { p.ink_3 } else { p.ink_2 })
                            }),
                    ),
            )
            .child(
                view()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        text(item.supplier)
                            .text_size(px(12.5))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.text_color(if is_red() { p.danger } else { p.ink_3 })
                            }),
                    )
                    .child(when(
                        move || is_removed_row && stage.get() >= 2,
                        move || {
                            let on = move || sig.map(|s| s.get()).unwrap_or(false);
                            view()
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(5.0))
                                .border_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    if on() {
                                        s.bg(p.danger).border_color(p.danger)
                                    } else {
                                        s.bg(p.surface).border_color(p.line_strong)
                                    }
                                })
                                .child(when(on, move || {
                                    aui_icon_reactive(AuiIcon::Check, 11.0, move || {
                                        _aui_pal.get().on_accent
                                    })
                                }))
                        },
                    )),
            );

        rows_col = rows_col.child(row);
    }

    // Animated added row (`Pistachio`) via `aui_collapsible`
    let added_row = aui_collapsible(
        move || stage.get() >= 2,
        move || {
            view()
                .px(px(12.0))
                .py(px(9.0))
                .border_b_1()
                .flex()
                .flex_row()
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(move || {
                    if !applied.get_untracked() {
                        pistachio_inc.set(!pistachio_inc.get_untracked());
                    }
                })
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.border_color(p.line).bg(if pistachio_inc.get() {
                        p.success_tint
                    } else {
                        hsla(0.0, 0.0, 0.0, 0.0)
                    })
                })
                .child(
                    text("Pistachio")
                        .w(px(140.0))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.text_color(if pistachio_inc.get() { p.success } else { p.ink })
                        }),
                )
                .child(
                    view()
                        .w(px(110.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            view()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded(px(RADIUS_PILL))
                                .bg(category_dot("Seasonal")),
                        )
                        .child(
                            text("Seasonal")
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        ),
                )
                .child(
                    view()
                        .flex_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text("pine-pistachio")
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    s.text_color(if pistachio_inc.get() {
                                        p.success
                                    } else {
                                        p.ink_3
                                    })
                                }),
                        )
                        .child(
                            view()
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(5.0))
                                .border_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    if pistachio_inc.get() {
                                        s.bg(p.success).border_color(p.success)
                                    } else {
                                        s.bg(p.surface).border_color(p.line_strong)
                                    }
                                })
                                .child(when(
                                    move || pistachio_inc.get(),
                                    move || {
                                        aui_icon_reactive(AuiIcon::Check, 11.0, move || {
                                            _aui_pal.get().on_accent
                                        })
                                    },
                                )),
                        ),
                )
                .into_element()
        },
    );

    let footer = view()
        .px(px(12.0))
        .py(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(move || {
                let rem = (if rocky_inc.get() { 1 } else { 0 })
                    + (if bubblegum_inc.get() { 1 } else { 0 });
                let add = if pistachio_inc.get() { 1 } else { 0 };
                format!("-{} removed · +{} added", rem, add)
            })
            .text_size(px(12.0))
            .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        )
        .child(dynamic(move || {
            let is_applied = applied.get();
            let count = change_count();
            if is_applied {
                aui_button(
                    "Applied",
                    AuiButtonVariant::Success,
                    AuiButtonSize::Sm,
                    dark,
                    move || applied.set(false),
                )
            } else {
                aui_button(
                    format!(
                        "Apply {} {}",
                        count,
                        if count == 1 { "change" } else { "changes" }
                    ),
                    AuiButtonVariant::Primary,
                    AuiButtonSize::Sm,
                    dark,
                    move || {
                        if change_count() > 0 {
                            applied.set(true);
                        }
                    },
                )
            }
        }));

    aui_fade_up(
        0.0,
        aui_card_box(dark)
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .child(col_header)
            .child(rows_col)
            .child(added_row)
            .child(footer),
    )
}
