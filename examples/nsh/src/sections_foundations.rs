//! System gallery sections: Overview, Foundations (tokens/radii/shadows),
//! Icons (all 65 SVG icons), Motion & Overlays lab, and all 12 reusable Atoms.

use aui_nsh::{
    AuiButtonSize, AuiButtonVariant, AuiIcon, AuiPalette, AuiTagHue, LoadingStateProps,
    LoadingVariant, STATUS_DONE_BASE, STATUS_PROGRESS_BASE, STATUS_TODO_BASE, aui_button,
    aui_button_with_icon, aui_card_box, aui_chevron_animated, aui_code_block, aui_collapsible,
    aui_entity_chip, aui_equalizer, aui_fade_up, aui_glide_menu, aui_home_reveal, aui_hover_card,
    aui_icon_button, aui_icon_reactive, aui_icon_stroke, aui_pop_in, aui_popover, aui_popover_box,
    aui_press, aui_progress_ring, aui_rolling_digit, aui_shimmer_text, aui_status_pill, aui_switch,
    aui_tag_pill, aui_theme_toggle, aui_value_pill, loading_state,
    motion::PRESS_SCALE,
    theme::{
        RADIUS_CARD, RADIUS_CHIP, RADIUS_COMPOSER_TALL, RADIUS_CONTROL, RADIUS_MICRO, RADIUS_MODAL,
        RADIUS_PILL, RADIUS_WINDOW,
    },
};
use nsh_core::{element::input, prelude::*};

use crate::catalog::{GalleryGroup, GalleryPage, event_callout, page_intro, segmented_control, specimen_frame};

const ALL_TAG_HUES: [(&str, AuiTagHue); 10] = [
    ("Amber", AuiTagHue::Amber),
    ("Lime", AuiTagHue::Lime),
    ("Yellow", AuiTagHue::Yellow),
    ("Purple", AuiTagHue::Purple),
    ("Orange", AuiTagHue::Orange),
    ("Cyan", AuiTagHue::Cyan),
    ("Red", AuiTagHue::Red),
    ("Magenta", AuiTagHue::Magenta),
    ("Green", AuiTagHue::Green),
    ("Pink", AuiTagHue::Pink),
];

// =========================================================================
// 1. OVERVIEW
// =========================================================================

pub fn overview_section(active_page: Signal<GalleryPage>, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let stats = [
        ("25", "Agent Primitives", "15 core + 10 Track B next-gen", GalleryPage::MarkdownCitations),
        ("26", "Controls & Atoms", "12 atoms + 14 Track A controls", GalleryPage::FormsInputs),
        ("90", "Vector SVG Icons", "Normalized 24×24 Canvas paths", GalleryPage::Icons),
        ("120fps", "Compositor Motion", "Springs, blur, popovers, odometer", GalleryPage::Motion),
    ];

    let mut stats_row = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(12.0));

    for (metric, label, desc, target) in stats {
        let hov = signal(false);
        stats_row = stats_row.child(aui_press(
            PRESS_SCALE,
            aui_card_box(dark)
                .w(px(236.0))
                .p(px(16.0))
                .rounded(px(RADIUS_CARD))
                .cursor(Cursor::Pointer)
                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                .on_press(move || active_page.set(target))
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    if hov.get() {
                        s.border_color(p.line_strong).shadow(p.shadow_raised())
                    } else {
                        s
                    }
                })
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    text(metric)
                        .text_size(px(24.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                )
                .child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                )
                .child(
                    text(desc)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                ),
        ));
    }

    // Live interactive mini-sampler strip right on Overview
    let quick_sample = specimen_frame(
        "Live NSH Compositor Preview",
        "All controls below run live on crates/aui-nsh with zero webviews and zero Unicode placeholders.",
        None,
        view()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(loading_state(
                LoadingStateProps {
                    variant: LoadingVariant::Drive,
                    label: "Synthesizing".to_string(),
                    show_elapsed: true,
                },
                dark,
            ))
            .child(loading_state(
                LoadingStateProps {
                    variant: LoadingVariant::Orbit,
                    label: "Routing tools".to_string(),
                    show_elapsed: false,
                },
                dark,
            ))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_status_pill("Verified", STATUS_DONE_BASE, dark))
                    .child(aui_tag_pill("Gelato", AuiTagHue::Purple, dark))
                    .child(aui_entity_chip("scoopdata.io", Some(AuiTagHue::Cyan.base_color()), dark)),
            ),
        dark,
    );

    // Clickable card index of all 15 Agent Primitives grouped by category
    let mut catalog_col = view().w_full().flex().flex_col().gap(px(20.0));
    for group in [
        GalleryGroup::Conversation,
        GalleryGroup::Decisions,
        GalleryGroup::Artifacts,
    ] {
        let mut grid = view().w_full().flex().flex_row().flex_wrap().gap(px(12.0));
        for &page in GalleryPage::PRIMITIVES.iter().filter(|p| p.group() == group) {
            let hov = signal(false);
            grid = grid.child(aui_press(
                PRESS_SCALE,
                aui_card_box(dark)
                    .w(px(312.0))
                    .p(px(15.0))
                    .rounded(px(RADIUS_CARD))
                    .cursor(Cursor::Pointer)
                    .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                    .on_press(move || active_page.set(page))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        if hov.get() {
                            s.border_color(p.line_strong).shadow(p.shadow_raised())
                        } else {
                            s
                        }
                    })
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        view()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        view()
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .rounded(px(RADIUS_CONTROL))
                                            .border_1()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .style_with(move |s| {
                                                let p = _aui_pal.get();
                                                s.bg(p.field).border_color(p.line)
                                            })
                                            .child(aui_icon_reactive(page.icon(), 14.5, move || {
                                                _aui_pal.get().ink
                                            })),
                                    )
                                    .child(
                                        text(page.title())
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink)
                                            }),
                                    ),
                            )
                            .child(aui_icon_reactive(AuiIcon::ArrowRight, 13.0, move || {
                                let p = _aui_pal.get();
                                if hov.get() { p.ink } else { p.ink_3 }
                            })),
                    )
                    .child(
                        text(page.subtitle())
                            .text_size(px(12.0))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                    ),
            ));
        }

        catalog_col = catalog_col.child(
            view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            text(group.label())
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(aui_tag_pill("5 primitives", group.tag_hue(), dark)),
                )
                .child(grid),
        );
    }

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .child(page_intro(GalleryPage::Overview, dark))
        .child(stats_row)
        .child(quick_sample)
        .child(catalog_col)
}

// =========================================================================
// 2. FOUNDATIONS
// =========================================================================

fn color_swatch(name: &'static str, color_fn: impl Fn(AuiPalette) -> Hsla + Copy + 'static, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    view()
        .w(px(136.0))
        .p(px(8.0))
        .rounded(px(RADIUS_CONTROL))
        .border_1()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.surface).border_color(p.line)
        })
        .child(
            view()
                .w_full()
                .h(px(36.0))
                .rounded(px(RADIUS_CHIP))
                .border_1()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(color_fn(p)).border_color(p.line_strong)
                }),
        )
        .child(
            text(name)
                .text_size(px(11.5))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
        )
}

pub fn foundations_section(dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let mut surfaces = view().w_full().flex().flex_row().flex_wrap().gap(px(10.0));
    for (name, f) in [
        ("page", (|p: AuiPalette| p.page) as fn(AuiPalette) -> Hsla),
        ("canvas", |p| p.canvas),
        ("surface", |p| p.surface),
        ("inset", |p| p.inset),
        ("field", |p| p.field),
        ("hover", |p| p.hover),
        ("hover_strong", |p| p.hover_strong),
        ("line", |p| p.line),
        ("line_strong", |p| p.line_strong),
    ] {
        surfaces = surfaces.child(color_swatch(name, f, dark));
    }

    let mut inks_and_sem = view().w_full().flex().flex_row().flex_wrap().gap(px(10.0));
    for (name, f) in [
        ("ink", (|p: AuiPalette| p.ink) as fn(AuiPalette) -> Hsla),
        ("ink_2", |p| p.ink_2),
        ("ink_3", |p| p.ink_3),
        ("accent", |p| p.accent),
        ("accent_tint", |p| p.accent_tint),
        ("success", |p| p.success),
        ("warning", |p| p.warning),
        ("danger", |p| p.danger),
        ("tooltip_bg", |p| p.tooltip_bg),
    ] {
        inks_and_sem = inks_and_sem.child(color_swatch(name, f, dark));
    }

    let mut tag_row = view().w_full().flex().flex_row().flex_wrap().gap(px(8.0));
    for (name, hue) in ALL_TAG_HUES {
        tag_row = tag_row.child(aui_tag_pill(name, hue, dark));
    }

    let mut radii_row = view().w_full().flex().flex_row().flex_wrap().gap(px(12.0));
    for (label, r) in [
        ("Micro · 4px", RADIUS_MICRO),
        ("Chip · 6px", RADIUS_CHIP),
        ("Control · 8px", RADIUS_CONTROL),
        ("Card · 10px", RADIUS_CARD),
        ("Window · 14px", RADIUS_WINDOW),
        ("Modal · 16px", RADIUS_MODAL),
        ("Composer · 22px", RADIUS_COMPOSER_TALL),
        ("Pill · 9999px", RADIUS_PILL),
    ] {
        radii_row = radii_row.child(
            view()
                .w(px(148.0))
                .h(px(64.0))
                .px(px(12.0))
                .rounded(px(r))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface)
                        .border_color(p.line_strong)
                        .shadow(p.shadow_card())
                })
                .child(
                    text(label)
                        .text_size(px(11.5))
                        .font_family("JetBrains Mono, ui-monospace, monospace")
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        );
    }

    let mut shadows_row = view().w_full().flex().flex_row().flex_wrap().gap(px(16.0));
    let shadow_specs: [(&str, &str, fn(AuiPalette) -> Vec<BoxShadow>); 5] = [
        ("shadow_btn", "Controls & inputs", AuiPalette::shadow_btn),
        ("shadow_card", "6-layer card / window", AuiPalette::shadow_card),
        ("shadow_raised", "5-layer hover lift", AuiPalette::shadow_raised),
        ("shadow_overlay", "5-layer popover / modal", AuiPalette::shadow_overlay),
        ("shadow_inset_field", "Inset field depth", AuiPalette::shadow_inset_field),
    ];
    for (name, desc, shadow_fn) in shadow_specs {
        shadows_row = shadows_row.child(
            view()
                .w(px(184.0))
                .h(px(90.0))
                .p(px(14.0))
                .rounded(px(RADIUS_CARD))
                .border_1()
                .flex()
                .flex_col()
                .justify_between()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface)
                        .border_color(p.card_ring)
                        .shadow(shadow_fn(p))
                })
                .child(
                    text(name)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .font_family("JetBrains Mono, ui-monospace, monospace")
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                )
                .child(
                    text(desc)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                ),
        );
    }

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::Foundations, dark))
        .child(specimen_frame(
            "Surfaces & Hairline Borders",
            "Compiled from tokens/theme.{light,dark}.tokens.json -> AuiPalette",
            None,
            surfaces,
            dark,
        ))
        .child(specimen_frame(
            "Ink Hierarchy & Semantic Accents",
            "Three-step neutral ink scale plus accent, success, warning, danger, and tooltip tokens",
            None,
            inks_and_sem,
            dark,
        ))
        .child(specimen_frame(
            "Single-Hue Tag & Status Derivation",
            "Perceptual mix_hsla derivation across all 10 AuiTagHue palettes and 3 workflow statuses",
            None,
            view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(tag_row)
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(aui_status_pill("Queued", STATUS_TODO_BASE, dark))
                        .child(aui_status_pill("Running", STATUS_PROGRESS_BASE, dark))
                        .child(aui_status_pill("Completed", STATUS_DONE_BASE, dark)),
                ),
            dark,
        ))
        .child(specimen_frame(
            "Corner Radii Scale",
            "Strict 6 / 8 / 10 / 14px nested concentric rhythm",
            None,
            radii_row,
            dark,
        ))
        .child(specimen_frame(
            "Multi-Layer Elevation Stack",
            "Restrained 5–6 layer ambient shadows in light mode and crisp rings in dark mode",
            None,
            shadows_row,
            dark,
        ))
}

// =========================================================================
// 3. ICONS (ALL 65 VECTOR SVG ICONS)
// =========================================================================

pub fn icons_section(dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let query = signal(String::new());
    let icon_size = signal(18.0f32);
    let stroke_w = signal(1.75f32);
    let selected = signal(AuiIcon::Sparkle);

    let filter_bar = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            view()
                .w(px(260.0))
                .h(px(34.0))
                .px(px(10.0))
                .rounded(px(RADIUS_CONTROL))
                .border_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface).border_color(p.line_strong)
                })
                .child(aui_icon_reactive(AuiIcon::Search, 14.0, move || {
                    _aui_pal.get().ink_3
                }))
                .child(
                    input()
                        .flex_1()
                        .value(move || query.get())
                        .placeholder("Filter 90 vector icons…")
                        .on_change(move |v: &str| query.set(v.to_string()))
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(segmented_control(
                    &[("14px", 14.0f32), ("18px", 18.0f32), ("24px", 24.0f32)],
                    icon_size,
                    dark,
                ))
                .child(segmented_control(
                    &[("1.4", 1.4f32), ("1.75", 1.75f32), ("2.2", 2.2f32)],
                    stroke_w,
                    dark,
                )),
        );

    let inspector = dynamic(move || {
        let ic = selected.get();
        let name = format!("{ic:?}");
        let sz = icon_size.get();
        let sw = stroke_w.get();
        let snippet = format!("aui_icon_stroke(AuiIcon::{name}, {sz:.0}.0, {sw:.2})");
        aui_card_box(dark)
            .w_full()
            .p(px(14.0))
            .rounded(px(RADIUS_CARD))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        view()
                            .w(px(52.0))
                            .h(px(52.0))
                            .rounded(px(RADIUS_CONTROL))
                            .border_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(p.field).border_color(p.line).text_color(p.ink)
                            })
                            .child(aui_icon_stroke(ic, 28.0, sw)),
                    )
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                text(format!("AuiIcon::{name}"))
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            )
                            .child(
                                text(snippet)
                                    .text_size(px(12.0))
                                    .font_family("JetBrains Mono, ui-monospace, monospace")
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_2)
                                    }),
                            ),
                    ),
            )
            .child(aui_tag_pill("24×24 SVG Path", AuiTagHue::Cyan, dark))
    });

    let grid = dynamic(move || {
        let q = query.get().trim().to_lowercase();
        let sz = icon_size.get();
        let sw = stroke_w.get();
        let cur = selected.get();

        let mut wrap = view().w_full().flex().flex_row().flex_wrap().gap(px(8.0));
        let mut shown = 0usize;
        for &ic in AuiIcon::ALL {
            let name = format!("{ic:?}");
            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                continue;
            }
            shown += 1;
            let is_sel = ic == cur;
            let hov = signal(false);
            wrap = wrap.child(aui_press(
                PRESS_SCALE,
                view()
                    .w(px(116.0))
                    .h(px(76.0))
                    .p(px(8.0))
                    .rounded(px(RADIUS_CONTROL))
                    .border_1()
                    .cursor(Cursor::Pointer)
                    .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                    .on_press(move || selected.set(ic))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(if is_sel {
                            p.accent_tint
                        } else if hov.get() {
                            p.hover
                        } else {
                            p.surface
                        })
                        .border_color(if is_sel { p.accent } else { p.line })
                        .text_color(if is_sel { p.accent_ink } else { p.ink })
                    })
                    .child(aui_icon_stroke(ic, sz, sw))
                    .child(
                        text(name)
                            .text_size(px(10.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.text_color(if is_sel { p.accent_ink } else { p.ink_2 })
                            }),
                    ),
            ));
        }

        if shown == 0 {
            return view()
                .w_full()
                .py(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    text("No matching icons")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                );
        }
        wrap
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(page_intro(GalleryPage::Icons, dark))
        .child(filter_bar)
        .child(inspector)
        .child(specimen_frame(
            "Complete Vector Icon Catalog",
            "Click any icon tile to inspect its Rust call signature and 28px preview.",
            None,
            grid,
            dark,
        ))
}

// =========================================================================
// 4. MOTION & OVERLAYS LAB
// =========================================================================

pub fn motion_section(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let collapsible_open = signal(true);
    let digit = signal(1usize);
    let shimmer_on = signal(true);
    let pop_open = signal(false);

    let entrances = dynamic(move || {
        let _ep = replay_epoch.get();
        view()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(12.0))
            .child(aui_fade_up(
                0.0,
                motion_tile("aui_fade_up", "8px Y + opacity spring", dark),
            ))
            .child(aui_pop_in(
                90.0,
                motion_tile("aui_pop_in", "0.94 → 1.0 overshoot pop", dark),
            ))
            .child(aui_home_reveal(
                180,
                motion_tile("aui_home_reveal", "blur(17px → 0) + scale + Y", dark),
            ))
            .child(aui_press(
                0.94,
                motion_tile("aui_press (hold me)", "Press spring down to 0.94", dark),
            ))
    });

    let collapsible_demo = view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            view()
                .px(px(12.0))
                .py(px(8.0))
                .rounded(px(RADIUS_CONTROL))
                .border_1()
                .cursor(Cursor::Pointer)
                .on_press(move || collapsible_open.set(!collapsible_open.get_untracked()))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface).border_color(p.line)
                })
                .child(
                    text("Toggle spring layout disclosure")
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                )
                .child(aui_chevron_animated(
                    AuiIcon::ChevronRight,
                    14.0,
                    move || collapsible_open.get(),
                    90.0,
                    move || _aui_pal.get().ink_2,
                )),
        )
        .child(aui_collapsible(
            move || collapsible_open.get(),
            move || {
                view()
                    .w_full()
                    .p(px(14.0))
                    .rounded(px(RADIUS_CONTROL))
                    .border_1()
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(p.surface).border_color(p.line)
                    })
                    .child(
                        text("Driven natively by ElementRef::animate_layout(LayoutTransition::spring(spring_control())) — matching CSS grid-template-rows 0fr↔1fr at native display refresh rate.")
                            .text_size(px(12.5))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                    )
                    .into_element()
            },
        ));

    let odometer_and_shimmer = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(aui_icon_button(AuiIcon::Minus, 13.0, 28.0, dark, move || {
                    digit.set(digit.get_untracked().saturating_sub(1));
                }))
                .child(
                    view()
                        .px(px(14.0))
                        .py(px(6.0))
                        .rounded(px(RADIUS_CONTROL))
                        .border_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(p.surface).border_color(p.line)
                        })
                        .child(aui_rolling_digit(
                            move || digit.get(),
                            move || _aui_pal.get().ink,
                            16.0,
                        ))
                        .child(
                            text("/ 9")
                                .text_size(px(14.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                        ),
                )
                .child(aui_icon_button(AuiIcon::Plus, 13.0, 28.0, dark, move || {
                    digit.set((digit.get_untracked() + 1).min(9));
                })),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(aui_shimmer_text(
                    || "Reasoning across 12 supplier ledgers…".to_string(),
                    move || shimmer_on.get(),
                    13.5,
                    FontWeight::MEDIUM,
                    dark,
                ))
                .child(aui_switch(shimmer_on, dark)),
        );

    let overlays_demo = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(14.0))
        .child(aui_popover(
            pop_open,
            Placement::Bottom,
            Align::Start,
            6.0,
            aui_button_with_icon(
                Some(AuiIcon::Layers),
                "Open native Popover",
                AuiButtonVariant::Secondary,
                AuiButtonSize::Md,
                dark,
                move || pop_open.set(!pop_open.get_untracked()),
            ),
            move || {
                aui_popover_box(dark)
                    .w(px(230.0))
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        text("Anchored NSH Overlay")
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                    )
                    .child(
                        text("Renders above all clipped parents with outside-click dismissal and pop-in spring.")
                            .text_size(px(12.0))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                    )
                    .into_element()
            },
        ))
        .child(aui_hover_card(
            Placement::Bottom,
            Align::Start,
            6.0,
            120,
            150,
            aui_entity_chip("Hover for native HoverCard", Some(AuiTagHue::Purple.base_color()), dark),
            move || {
                aui_popover_box(dark)
                    .w(px(250.0))
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        text("Zero-Shift HoverCard")
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                    )
                    .child(
                        text("Used by ToolChips diff previews with open/close hysteresis delays so pointer travel never flickers.")
                            .text_size(px(11.5))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                    )
                    .into_element()
            },
        ));

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::Motion, dark))
        .child(specimen_frame(
            "Compositor Entrances & Press Physics",
            "Click Replay in the header to re-run blur/spring entrances.",
            None,
            entrances,
            dark,
        ))
        .child(specimen_frame(
            "Spring Layout Collapsible",
            "Smooth height transition via ElementRef::animate_layout",
            None,
            collapsible_demo,
            dark,
        ))
        .child(specimen_frame(
            "Odometer Rolling Digit & Shimmer Text",
            "Click − / + to roll the vertical digit stack or toggle shimmer breathing",
            None,
            odometer_and_shimmer,
            dark,
        ))
        .child(specimen_frame(
            "Native Overlays (Popover & HoverCard)",
            "Anchored above scroll containers using nsh_core::prelude::overlay()",
            None,
            overlays_demo,
            dark,
        ))
}

fn motion_tile(title: &'static str, subtitle: &'static str, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    aui_card_box(dark)
        .w(px(180.0))
        .p(px(14.0))
        .rounded(px(RADIUS_CARD))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            text(title)
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(_aui_pal.get().ink)),
        )
        .child(
            text(subtitle)
                .text_size(px(11.5))
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        )
}

// =========================================================================
// 5. ALL 12 REUSABLE ATOMS
// =========================================================================

pub fn atoms_section(dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let btn_size = signal(AuiButtonSize::Md);
    let last_event = signal("Waiting for interaction…".to_string());
    let sw_grounding = signal(true);
    let sw_autoplay = signal(false);
    let ring_pct = signal(0.68f32);
    let glide_hover = signal(None::<usize>);

    let buttons_body = dynamic(move || {
        let sz = btn_size.get();
        view()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                view()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_button("Primary", AuiButtonVariant::Primary, sz, dark, move || {
                        last_event.set("AuiButton(Primary) pressed".to_string());
                    }))
                    .child(aui_button("Secondary", AuiButtonVariant::Secondary, sz, dark, move || {
                        last_event.set("AuiButton(Secondary) pressed".to_string());
                    }))
                    .child(aui_button("Ghost", AuiButtonVariant::Ghost, sz, dark, move || {
                        last_event.set("AuiButton(Ghost) pressed".to_string());
                    }))
                    .child(aui_button("Accent", AuiButtonVariant::Accent, sz, dark, move || {
                        last_event.set("AuiButton(Accent) pressed".to_string());
                    }))
                    .child(aui_button("Success", AuiButtonVariant::Success, sz, dark, move || {
                        last_event.set("AuiButton(Success) pressed".to_string());
                    }))
                    .child(aui_button("Danger", AuiButtonVariant::Danger, sz, dark, move || {
                        last_event.set("AuiButton(Danger) pressed".to_string());
                    })),
            )
            .child(
                view()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_button_with_icon(
                        Some(AuiIcon::Sparkle),
                        "Run agent",
                        AuiButtonVariant::Primary,
                        sz,
                        dark,
                        move || last_event.set("Run agent pressed".to_string()),
                    ))
                    .child(aui_button_with_icon(
                        Some(AuiIcon::GitFork),
                        "Fork harness",
                        AuiButtonVariant::Secondary,
                        sz,
                        dark,
                        move || last_event.set("Fork harness pressed".to_string()),
                    ))
                    .child(aui_button_with_icon(
                        Some(AuiIcon::Copy),
                        "Copy snippet",
                        AuiButtonVariant::Ghost,
                        sz,
                        dark,
                        move || last_event.set("Copy snippet pressed".to_string()),
                    ))
                    .child(aui_icon_button(AuiIcon::Refresh, 14.0, 30.0, dark, move || {
                        last_event.set("AuiIconButton(Refresh) pressed".to_string());
                    }))
                    .child(aui_icon_button(AuiIcon::Search, 14.0, 30.0, dark, move || {
                        last_event.set("AuiIconButton(Search) pressed".to_string());
                    }))
                    .child(aui_icon_button(AuiIcon::Sliders, 14.0, 30.0, dark, move || {
                        last_event.set("AuiIconButton(Sliders) pressed".to_string());
                    })),
            )
    });

    let toggles_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(24.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(aui_switch(sw_grounding, dark))
                .child(
                    text("Web grounding")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(aui_switch(sw_autoplay, dark))
                .child(
                    text("Auto-advance")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    text("Theme toggle:")
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
                .child(aui_theme_toggle(dark, false))
                .child(aui_theme_toggle(dark, true)),
        );

    let mut chips_tags = view().w_full().flex().flex_row().flex_wrap().gap(px(8.0));
    chips_tags = chips_tags
        .child(aui_entity_chip("Aurora Scoops", Some(AuiTagHue::Purple.base_color()), dark))
        .child(aui_entity_chip("Pistachio Batch #14", Some(AuiTagHue::Green.base_color()), dark))
        .child(aui_value_pill("€4.80 / L", dark))
        .child(aui_value_pill("142 ms", dark))
        .child(aui_status_pill("Queued", STATUS_TODO_BASE, dark))
        .child(aui_status_pill("Running", STATUS_PROGRESS_BASE, dark))
        .child(aui_status_pill("Verified", STATUS_DONE_BASE, dark));
    for (name, hue) in ALL_TAG_HUES {
        chips_tags = chips_tags.child(aui_tag_pill(name, hue, dark));
    }

    let indicators_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(18.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(dynamic(move || {
                    let p = _aui_pal.get();
                    aui_progress_ring(22.0, 2.2, p.line_strong, p.accent, true, 0.28)
                }))
                .child(dynamic(move || {
                    let p = _aui_pal.get();
                    aui_progress_ring(22.0, 2.2, p.line_strong, p.success, false, ring_pct.get())
                }))
                .child(segmented_control(
                    &[("25%", 0.25f32), ("68%", 0.68f32), ("100%", 1.0f32)],
                    ring_pct,
                    dark,
                )),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(aui_equalizer(move || _aui_pal.get().accent))
                .child(
                    text("AuiEqualizer (live voice input)")
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                ),
        );

    let glide_items: Vec<AnyElement> = [
        (AuiIcon::Sparkle, "Generate tasting summary"),
        (AuiIcon::TableGrid, "Inspect supplier ledger"),
        (AuiIcon::Terminal, "Run batch churn script"),
        (AuiIcon::Sliders, "Tune temperature alerts"),
    ]
    .iter()
    .enumerate()
    .map(|(idx, &(ic, lbl))| {
        view()
            .w_full()
            .h(px(34.0))
            .px(px(10.0))
            .cursor(Cursor::Pointer)
            .on_mouse_enter(move |_: &MouseEvent| glide_hover.set(Some(idx)))
            .on_press(move || last_event.set(format!("AuiGlideMenu item selected: {lbl}")))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(aui_icon_reactive(ic, 14.0, move || {
                _aui_pal.get().ink_2
            }))
            .child(
                text(lbl)
                    .text_size(px(13.0))
                    .style_with(move |s| s.text_color(_aui_pal.get().ink)),
            )
            .into_element()
    })
    .collect();

    let glide_menu_demo = view()
        .w(px(320.0))
        .p(px(6.0))
        .rounded(px(RADIUS_CARD))
        .border_1()
        .on_mouse_leave(move |_: &MouseEvent| glide_hover.set(None))
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.surface).border_color(p.line)
        })
        .child(aui_glide_menu(34.0, 2.0, dark, glide_items, glide_hover));

    let code_sample = aui_code_block(
        "gallery_usage.rs",
        "rust",
        "use aui_nsh::{AuiClock, provide_aui_clock, provide_aui_theme, approval_card, ApprovalCardProps};\n\nlet dark = signal(false);\nprovide_aui_clock(AuiClock::live());\nprovide_aui_theme(dark);\n\nlet card = approval_card(ApprovalCardProps::default(), dark, None);",
        dark,
    );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::Atoms, dark))
        .child(event_callout("Last event:", last_event, dark))
        .child(specimen_frame(
            "AuiButton & AuiIconButton",
            "6 semantic variants, 3 sizes, tactile press spring, and optional vector icon",
            Some(
                segmented_control(
                    &[
                        ("Xs", AuiButtonSize::Xs),
                        ("Sm", AuiButtonSize::Sm),
                        ("Md", AuiButtonSize::Md),
                    ],
                    btn_size,
                    dark,
                )
                .into_element(),
            ),
            buttons_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiSwitch & AuiThemeToggle",
            "Spring-animated boolean switches and full/compact theme switchers",
            None,
            toggles_body,
            dark,
        ))
        .child(specimen_frame(
            "Chips, Value Pills, Status Pills & Tag Pills",
            "AuiEntityChip, AuiValuePill, AuiStatusPill, and all 10 AuiTagHue palettes",
            None,
            chips_tags,
            dark,
        ))
        .child(specimen_frame(
            "AuiProgressRing & AuiEqualizer",
            "Canvas arc progress (spinning indeterminate & determinate) plus 4-bar voice equalizer",
            None,
            indicators_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiGlideMenu",
            "Move pointer across items to glide the spring-backed highlight bar",
            None,
            glide_menu_demo,
            dark,
        ))
        .child(specimen_frame(
            "AuiCodeBlock",
            "Monospace code surface with file header, language badge, and clipboard copy",
            None,
            code_sample,
            dark,
        ))
}
