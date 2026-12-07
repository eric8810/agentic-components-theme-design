//! Agentic UI Standard (AUI) v1.0 — Interactive Component Gallery on Native Shell (NSH).
//!
//! Powered by `AuiRoot`, `AuiWindow`, multi-preset `AuiTheme` (Cool Slate Light/Dark,
//! Warm Paper, High Contrast), global `⌘K` `AuiCommandPalette`, Sonner `AuiToastHost`,
//! 90 vector SVG icons, all 14 Track A general controls, and all 25 Agent primitives.

pub mod catalog;
pub mod sections_expansion;
pub mod sections_foundations;
pub mod sections_primitives;

use aui_nsh::{
    AuiButtonSize, AuiButtonVariant, AuiClock, AuiCommandAction, AuiCommandPalette, AuiIcon,
    AuiKbd, AuiRoot, AuiTheme, AuiWindow, aui_button_with_icon, aui_fade_up, aui_follow_transition,
    aui_icon_button, aui_icon_reactive, aui_press, aui_tag_pill, aui_theme_toggle,
    motion::{DUR_FAST_MS, DUR_INSTANT_MS, DUR_NORMAL_MS, PRESS_SCALE, PRESS_SCALE_ROW},
    theme::{HEADER_BAR_H, RADIUS_CONTROL, RADIUS_WINDOW, use_aui_theme},
    use_aui_toast,
};
use nsh_core::{element::input, prelude::*};

use crate::{
    catalog::{GalleryGroup, GalleryPage},
    sections_expansion::{
        forms_inputs_section, layout_surfaces_section, markdown_citations_section,
        overlays_feedback_section, swarm_budget_voice_section, terminal_permissions_section,
        workspace_codediff_section,
    },
    sections_foundations::{
        atoms_section, foundations_section, icons_section, motion_section, overview_section,
    },
    sections_primitives::primitive_section,
};

#[native_module("aui/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// Root NSH desktop component with live 1.0x compositor motion (`AuiClock::live()`).
#[component]
pub fn App() -> impl IntoElement {
    AuiWindow::new("main")
        .title("Agentic UI v1.0 — Component Gallery (aui-nsh)")
        .size(1360.0, 860.0)
        .quit_on_last_window_closed(true)
        .content(|| gallery_with_clock(AuiClock::live()))
}

/// Deterministic root NSH component for headless tests (`AuiClock::instant()`).
#[component]
pub fn TestApp() -> impl IntoElement {
    gallery_with_clock(AuiClock::instant())
}

/// Build the complete 27-view AUI Component Gallery shell powered by `AuiRoot`.
pub fn gallery_with_clock(clock: AuiClock) -> impl IntoElement {
    let theme_sig = signal(AuiTheme::Light);

    AuiRoot::new()
        .theme_signal(theme_sig)
        .clock(clock)
        .content(move || gallery_body(theme_sig))
}

fn gallery_body(theme_sig: Signal<AuiTheme>) -> View {
    let ctx = use_aui_theme();
    let toast = use_aui_toast();
    let dark = ctx.dark;

    let active_page = signal(GalleryPage::Overview);
    let nav_filter = signal(String::new());
    let replay_epoch = signal(0u64);
    let palette_open = signal(false);

    // Build Command Palette actions covering all 27 pages + 4 theme presets
    let mut cmd_actions: Vec<AuiCommandAction> = GalleryPage::ALL
        .iter()
        .map(|&p| {
            AuiCommandAction::new(format!("page:{}", p.index()), p.title())
                .group(p.group().label())
                .icon(p.icon())
        })
        .collect();
    cmd_actions.push(
        AuiCommandAction::new("theme:light", "Theme: Cool Slate Light")
            .group("Appearance")
            .icon(AuiIcon::Sun),
    );
    cmd_actions.push(
        AuiCommandAction::new("theme:dark", "Theme: Cool Slate Dark")
            .group("Appearance")
            .icon(AuiIcon::Moon),
    );
    cmd_actions.push(
        AuiCommandAction::new("theme:warm", "Theme: Warm Paper")
            .group("Appearance")
            .icon(AuiIcon::BookOpen),
    );
    cmd_actions.push(
        AuiCommandAction::new("theme:hc", "Theme: High Contrast")
            .group("Appearance")
            .icon(AuiIcon::Sliders),
    );

    let cmd_palette = AuiCommandPalette::new(palette_open, cmd_actions).on_select(move |id| {
        if let Some(idx_s) = id.strip_prefix("page:") {
            if let Ok(idx) = idx_s.parse::<usize>() {
                if let Some(&page) = GalleryPage::ALL.get(idx) {
                    active_page.set(page);
                }
            }
        } else {
            let next = match id.as_str() {
                "theme:light" => AuiTheme::Light,
                "theme:dark" => AuiTheme::Dark,
                "theme:warm" => AuiTheme::WarmPaper,
                "theme:hc" => AuiTheme::HighContrast,
                _ => return,
            };
            theme_sig.set(next);
            if let Some(t) = toast {
                t.info(format!("Switched theme -> {}", next.label()));
            }
        }
    });

    // Left catalog navigation rail with spring-gliding `.follow()` active indicator
    let nav_list = dynamic(move || {
        let q = nav_filter.get().trim().to_lowercase();

        let mut page_refs: Vec<(GalleryPage, ElementRef)> = Vec::new();
        let mut groups_col = view().w_full().flex().flex_col().gap(px(12.0));
        for &group in GalleryGroup::ALL {
            let pages: Vec<GalleryPage> = GalleryPage::ALL
                .iter()
                .copied()
                .filter(|p| {
                    p.group() == group && (q.is_empty() || p.title().to_lowercase().contains(&q))
                })
                .collect();
            if pages.is_empty() {
                continue;
            }

            let mut sec = view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    view().px(px(10.0)).pb(px(3.0)).child(
                        text(group.label())
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                    ),
                );

            for page in pages {
                let item_ref = element_ref();
                page_refs.push((page, item_ref));
                let hov = signal(false);
                sec = sec.child(aui_press(
                    PRESS_SCALE_ROW,
                    view()
                        .element_ref(&item_ref)
                        .w_full()
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(RADIUS_CONTROL))
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || active_page.set(page))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            let is_cur = active_page.get() == page;
                            s.bg(if !is_cur && hov.get() {
                                p.hover
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(aui_icon_reactive(page.icon(), 13.5, move || {
                            let p = ctx.palette();
                            if active_page.get() == page || hov.get() {
                                p.ink
                            } else {
                                p.ink_2
                            }
                        }))
                        .child(
                            text(page.title())
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    let is_cur = active_page.get() == page;
                                    s.font_weight(if is_cur {
                                        FontWeight::MEDIUM
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_cur || hov.get() {
                                        p.ink
                                    } else {
                                        p.ink_2
                                    })
                                }),
                        ),
                ));
            }
            groups_col = groups_col.child(sec);
        }

        let refs_rc = std::rc::Rc::new(page_refs);
        let refs_follow = refs_rc.clone();
        let active_pill = view()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .pointer_events(PointerEvents::None)
            .rounded(px(RADIUS_CONTROL))
            .follow(move || {
                let cur = active_page.get();
                refs_follow.iter().find(|(p, _)| *p == cur).map(|(_, r)| *r)
            })
            .follow_transition(move || aui_follow_transition())
            .style_with(move |s| s.bg(ctx.palette().hover_strong));

        view()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .child(active_pill)
            .child(groups_col)
    });

    let sidebar = view()
        .w(px(244.0))
        .h_full()
        .flex_shrink_0()
        .px(px(10.0))
        .py(px(12.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .transition_colors()
        .duration(DUR_NORMAL_MS)
        .style_with(move |s| s.bg(ctx.palette().canvas))
        .child(
            view()
                .px(px(8.0))
                .py(px(4.0))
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
                        .child(aui_icon_reactive(AuiIcon::BrandCone, 18.0, move || {
                            ctx.palette().ink
                        }))
                        .child(
                            text("Agentic UI")
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        ),
                )
                .child(
                    view()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .border_1()
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(p.surface).border_color(p.line)
                        })
                        .child(
                            text("v1.0")
                                .text_size(px(10.5))
                                .font_family("JetBrains Mono, ui-monospace, monospace")
                                .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                        ),
                ),
        )
        .child(
            view()
                .w_full()
                .h(px(32.0))
                .px(px(9.0))
                .rounded(px(RADIUS_CONTROL))
                .border_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.0))
                .style_with(move |s| {
                    let p = ctx.palette();
                    s.bg(p.surface).border_color(p.line)
                })
                .child(aui_icon_reactive(AuiIcon::Search, 13.0, move || {
                    ctx.palette().ink_3
                }))
                .child(
                    input()
                        .flex_1()
                        .value(move || nav_filter.get())
                        .placeholder("Filter 27 views…")
                        .on_change(move |v: &str| nav_filter.set(v.to_string()))
                        .text_size(px(12.0))
                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                ),
        )
        .child(
            scroll()
                .flex_1()
                .min_h(px(0.0))
                .child(view().w_full().py(px(4.0)).child(nav_list)),
        )
        .child(
            view()
                .w_full()
                .pt(px(8.0))
                .border_t_1()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .style_with(move |s| s.border_color(ctx.palette().line))
                .child(
                    text("aui-nsh · 27 views")
                        .text_size(px(11.0))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                )
                .child(aui_theme_toggle(dark, false)),
        );

    // Quick Theme Preset Bar + ⌘K Trigger in Stage Header
    let theme_hov = signal(false);
    let theme_cycle_btn = aui_press(
        PRESS_SCALE,
        view()
            .h(px(26.0))
            .px(px(9.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .on_mouse_enter(move |_: &MouseEvent| theme_hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| theme_hov.set(false))
            .on_press(move || {
                let next = match theme_sig.get_untracked() {
                    AuiTheme::Light => AuiTheme::WarmPaper,
                    AuiTheme::WarmPaper => AuiTheme::Dark,
                    AuiTheme::Dark => AuiTheme::HighContrast,
                    _ => AuiTheme::Light,
                };
                theme_sig.set(next);
                if let Some(t) = toast {
                    t.info(format!("Theme: {}", next.label()));
                }
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(if theme_hov.get() { p.hover } else { p.field })
                    .border_color(if theme_hov.get() {
                        p.line_strong
                    } else {
                        p.line
                    })
            })
            .child(aui_icon_reactive(AuiIcon::Sliders, 12.0, move || {
                let p = ctx.palette();
                if theme_hov.get() { p.ink } else { p.ink_2 }
            }))
            .child(dynamic(move || {
                text(theme_sig.get().label())
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.text_color(if theme_hov.get() { p.ink } else { p.ink_2 })
                    })
            })),
    );

    let cmd_hov = signal(false);
    let cmd_k_btn = aui_press(
        PRESS_SCALE,
        view()
            .h(px(26.0))
            .px(px(8.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .on_mouse_enter(move |_: &MouseEvent| cmd_hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| cmd_hov.set(false))
            .on_press(move || palette_open.set(true))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(if cmd_hov.get() { p.hover } else { p.surface })
                    .border_color(if cmd_hov.get() {
                        p.line_strong
                    } else {
                        p.line
                    })
            })
            .child(
                text("Jump")
                    .text_size(px(11.5))
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.text_color(if cmd_hov.get() { p.ink } else { p.ink_2 })
                    }),
            )
            .child(AuiKbd::new("⌘K")),
    );

    let stage_header = view()
        .h(px(HEADER_BAR_H))
        .px(px(16.0))
        .border_b_1()
        .transition_colors()
        .duration(DUR_NORMAL_MS)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface).border_color(p.line)
        })
        .child(dynamic(move || {
            let page = active_page.get();
            aui_fade_up(
                0.0,
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_icon_reactive(page.icon(), 14.5, move || {
                        ctx.palette().ink_2
                    }))
                    .child(
                        text(page.title())
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(aui_tag_pill(
                        page.group().label(),
                        page.group().tag_hue(),
                        dark,
                    )),
            )
        }))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(theme_cycle_btn)
                .child(cmd_k_btn)
                .child(dynamic(move || {
                    let page = active_page.get();
                    if page.supports_replay() {
                        aui_button_with_icon(
                            Some(AuiIcon::Refresh),
                            "Replay",
                            AuiButtonVariant::Secondary,
                            AuiButtonSize::Xs,
                            dark,
                            move || replay_epoch.set(replay_epoch.get_untracked() + 1),
                        )
                    } else {
                        view()
                    }
                }))
                .child(aui_icon_button(
                    AuiIcon::ChevronLeft,
                    14.0,
                    28.0,
                    dark,
                    move || active_page.set(active_page.get_untracked().prev()),
                ))
                .child(aui_icon_button(
                    AuiIcon::ChevronRight,
                    14.0,
                    28.0,
                    dark,
                    move || active_page.set(active_page.get_untracked().next()),
                )),
        );

    let stage_body = dynamic(move || {
        let page = active_page.get();
        let content = match page {
            GalleryPage::Overview => overview_section(active_page, dark),
            GalleryPage::Foundations => foundations_section(dark),
            GalleryPage::Icons => icons_section(dark),
            GalleryPage::Motion => motion_section(replay_epoch, dark),
            GalleryPage::Atoms => atoms_section(dark),
            GalleryPage::FormsInputs => forms_inputs_section(dark),
            GalleryPage::OverlaysFeedback => overlays_feedback_section(palette_open, dark),
            GalleryPage::LayoutSurfaces => layout_surfaces_section(dark),
            GalleryPage::MarkdownCitations => markdown_citations_section(replay_epoch, dark),
            GalleryPage::TerminalPermissions => terminal_permissions_section(replay_epoch, dark),
            GalleryPage::WorkspaceCodeDiff => workspace_codediff_section(replay_epoch, dark),
            GalleryPage::SwarmBudgetVoice => swarm_budget_voice_section(replay_epoch, dark),
            other => primitive_section(other, replay_epoch, dark),
        };

        let mut inner = view().w_full().px(px(28.0)).py(px(24.0));
        if !page.is_wide() {
            inner = inner.max_w(px(900.0));
        }

        scroll()
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .child(
                view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(inner.child(aui_fade_up(0.0, content))),
            )
    });

    let stage_window = view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .rounded(px(RADIUS_WINDOW))
        .overflow_hidden()
        .border_1()
        .transition_colors()
        .duration(DUR_NORMAL_MS)
        .flex()
        .flex_col()
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface)
                .border_color(p.card_ring)
                .shadow(p.shadow_card())
        })
        .child(stage_header)
        .child(stage_body);

    view()
        .w_full()
        .h_full()
        .flex()
        .flex_row()
        .transition_colors()
        .duration(DUR_FAST_MS)
        .style_with(move |s| s.bg(ctx.palette().canvas))
        .child(sidebar)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .p(px(10.0))
                .pl(px(0.0))
                .flex()
                .child(stage_window),
        )
        .child(cmd_palette)
}

#[cfg(test)]
mod tests {
    use crate::catalog::GalleryPage;

    #[test]
    fn gallery_covers_all_27_views() {
        assert_eq!(GalleryPage::PRIMITIVES.len(), 15);
        assert_eq!(GalleryPage::ALL.len(), 27);
    }
}
