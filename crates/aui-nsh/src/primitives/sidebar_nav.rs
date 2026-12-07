//! `SidebarNav` — Persistent `224px <-> 52px` animated navigation rail with `x=26`
//! icon alignment, native `aui_popover` `WorkspaceMenu`, `aui_glide_menu` sliding hover pill,
//! inline live recent-chat search, `Use this` / `Fork this` trigger, and dual-mode `AuiThemeToggle`.

use nsh_core::{LayoutTransition, element::input, prelude::*};

use crate::{
    atoms::{aui_glide_menu, aui_icon_button, aui_theme_toggle},
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Debug)]
pub struct SidebarRecentItem {
    pub id: String,
    pub label: String,
}

#[derive(Clone)]
pub struct SidebarNavCallbacks {
    pub on_new_chat: std::rc::Rc<dyn Fn()>,
    pub on_select_recent: std::rc::Rc<dyn Fn(String, String)>,
    pub on_open_suppliers: std::rc::Rc<dyn Fn()>,
    pub on_open_use_modal: std::rc::Rc<dyn Fn()>,
}

/// Render `SidebarNav` matching `SidebarNav.vue` 1:1.
pub fn sidebar_nav(
    collapsed: Signal<bool>,
    active_title: Signal<Option<String>>,
    recents: Vec<SidebarRecentItem>,
    dark: Signal<bool>,
    cbs: SidebarNavCallbacks,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let workspace_open = signal(false);
    let active_workspace = signal(0usize);
    let recents_open = signal(true);
    let search_open = signal(false);
    let search_query = signal(String::new());
    let primary_hover = signal(None::<usize>);

    let workspaces = [("Ice Cream", "Pro · 4 members"), ("Gelato Lab", "Sandbox · 2 members")];

    // Brand workspace trigger -> native `aui_popover` WorkspaceMenu
    let brand_trigger = view()
        .h(px(32.0))
        .px(px(8.0))
        .rounded(px(RADIUS_CONTROL))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .cursor(Cursor::Pointer)
        .on_press(move || {
            if collapsed.get_untracked() {
                collapsed.set(false);
            } else {
                workspace_open.set(!workspace_open.get_untracked());
            }
        })
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(if workspace_open.get() {
                p.hover
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
        })
        .child(aui_icon_reactive(AuiIcon::BrandCone, 18.0, move || {
            _aui_pal.get().ink
        }))
        .child(when(
            move || !collapsed.get(),
            move || {
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .child(
                        text(move || workspaces[active_workspace.get()].0.to_string())
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink)
                            }),
                    )
                    .child(aui_chevron_animated(
                        AuiIcon::ChevronDown,
                        12.0,
                        move || workspace_open.get(),
                        180.0,
                        move || _aui_pal.get().ink_3,
                    ))
            },
        ));

    let brand_popover = aui_popover(
        workspace_open,
        Placement::Bottom,
        Align::Start,
        6.0,
        brand_trigger,
        move || {
            let mut menu = aui_popover_box(dark)
                .w(px(220.0))
                .p(px(5.0))
                .flex()
                .flex_col()
                .gap(px(2.0));

            for (idx, &(wname, wmeta)) in workspaces.iter().enumerate() {
                let hov = signal(false);
                menu = menu.child(
                    view()
                        .px(px(8.0))
                        .py(px(7.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor(Cursor::Pointer)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || {
                            active_workspace.set(idx);
                            workspace_open.set(false);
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
                                .flex_col()
                                .child(
                                    text(wname)
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink)
                                        }),
                                )
                                .child(
                                    text(wmeta)
                                        .text_size(px(11.0))
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink_3)
                                        }),
                                ),
                        )
                        .child(when(
                            move || active_workspace.get() == idx,
                            move || {
                                aui_icon_reactive(AuiIcon::Check, 13.0, move || {
                                    _aui_pal.get().ink
                                })
                            },
                        )),
                );
            }

            menu = menu.child(
                view()
                    .my(px(4.0))
                    .h(px(1.0))
                    .w_full()
                    .style_with(move |s| s.bg(_aui_pal.get().line)),
            );

            for (ic, label) in [
                (AuiIcon::Settings, "Workspace settings"),
                (AuiIcon::Users, "Invite members"),
                (AuiIcon::Plus, "Create workspace"),
            ] {
                let hov = signal(false);
                menu = menu.child(
                    view()
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .cursor(Cursor::Pointer)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || workspace_open.set(false))
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(if hov.get() {
                                p.hover
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(aui_icon_reactive(ic, 14.0, move || {
                            _aui_pal.get().ink_3
                        }))
                        .child(
                            text(label)
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        ),
                );
            }

            menu.into_element()
        },
    );

    // Header row (`x=26` icon center preserved in both 224px and 52px states)
    let header = view()
        .h(px(44.0))
        .px(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(brand_popover)
        .child(when(
            move || !collapsed.get(),
            move || {
                aui_icon_button(AuiIcon::PanelLeft, 16.0, 28.0, dark, move || {
                    collapsed.set(true);
                })
            },
        ));

    // Primary nav rows wrapped in real `aui_glide_menu` sliding hover pill
    let on_new = cbs.on_new_chat.clone();
    let on_sup = cbs.on_open_suppliers.clone();
    let on_exp = cbs.on_select_recent.clone();
    let on_lib = cbs.on_select_recent.clone();

    let nav_specs: Vec<(AuiIcon, &'static str, std::rc::Rc<dyn Fn()>)> = vec![
        (AuiIcon::Plus, "New chat", on_new),
        (
            AuiIcon::Compass,
            "Explore",
            std::rc::Rc::new(move || on_exp("workload".to_string(), "Workload summary".to_string())),
        ),
        (
            AuiIcon::BookOpen,
            "Library",
            std::rc::Rc::new(move || on_lib("restock".to_string(), "Batch restock function".to_string())),
        ),
        (AuiIcon::TableGrid, "Suppliers", on_sup),
    ];

    let nav_items: Vec<AnyElement> = nav_specs
        .into_iter()
        .map(|(ic, lbl, cb)| {
            aui_press(
                PRESS_SCALE_ROW,
                view()
                    .h(px(32.0))
                    .w_full()
                    .px(px(9.0))
                    .rounded(px(RADIUS_CONTROL))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .cursor(Cursor::Pointer)
                    .on_press(move || cb())
                    .child(aui_icon_reactive(ic, 16.0, move || {
                        _aui_pal.get().ink_2
                    }))
                    .child(when(
                        move || !collapsed.get(),
                        move || {
                            text(lbl)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                })
                        },
                    )),
            )
            .into_element()
        })
        .collect();

    let primary_nav = view()
        .px(px(8.0))
        .pt(px(4.0))
        .child(aui_glide_menu(32.0, 2.0, dark, nav_items, primary_hover));

    // Recent chats section (hidden when collapsed)
    let recents_for_list = recents.clone();
    let select_cb = cbs.on_select_recent.clone();
    let recents_section = when(
        move || !collapsed.get(),
        move || {
            let items = recents_for_list.clone();
            let cb = select_cb.clone();
            view()
                .flex_1()
                .min_h(px(0.0))
                .px(px(8.0))
                .pt(px(14.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    view()
                        .h(px(26.0))
                        .px(px(8.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .cursor(Cursor::Pointer)
                                .on_press(move || recents_open.set(!recents_open.get_untracked()))
                                .child(
                                    text("Recents")
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink_3)
                                        }),
                                )
                                .child(aui_chevron_animated(
                                    AuiIcon::ChevronDown,
                                    11.0,
                                    move || recents_open.get(),
                                    180.0,
                                    move || _aui_pal.get().ink_3,
                                )),
                        )
                        .child(aui_icon_button(AuiIcon::Search, 13.0, 24.0, dark, move || {
                            let next = !search_open.get_untracked();
                            search_open.set(next);
                            if !next {
                                search_query.set(String::new());
                            }
                        })),
                )
                .child(when(
                    move || search_open.get(),
                    move || {
                        aui_fade_up(
                            0.0,
                            view()
                                .h(px(28.0))
                                .px(px(8.0))
                                .rounded(px(RADIUS_CHIP))
                                .border_1()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    s.bg(p.field).border_color(p.line)
                                })
                                .child(aui_icon_reactive(AuiIcon::Search, 12.0, move || {
                                    _aui_pal.get().ink_3
                                }))
                                .child(
                                    input()
                                        .flex_1()
                                        .h(px(22.0))
                                        .text_size(px(12.0))
                                        .placeholder("Filter chats…")
                                        .value(move || search_query.get())
                                        .on_change(move |v: &str| search_query.set(v.to_string()))
                                        .style_with(move |s| {
                                            s.bg(hsla(0.0, 0.0, 0.0, 0.0))
                                                .text_color(_aui_pal.get().ink)
                                        }),
                                )
                                .child(
                                    view()
                                        .cursor(Cursor::Pointer)
                                        .on_press(move || {
                                            search_query.set(String::new());
                                            search_open.set(false);
                                        })
                                        .child(aui_icon_reactive(AuiIcon::Close, 11.0, move || {
                                            _aui_pal.get().ink_3
                                        })),
                                ),
                        )
                    },
                ))
                .child(
                    scroll()
                        .flex_1()
                        .min_h(px(0.0))
                        .min_w(px(0.0))
                        .child(aui_collapsible(
                            move || recents_open.get(),
                            move || {
                                let items_inner = items.clone();
                                let cb_inner = cb.clone();
                                dynamic(move || {
                                    let q = search_query.get().to_lowercase();
                                    let mut list = view().flex().flex_col().gap(px(2.0)).pb(px(8.0));
                                    for item in &items_inner {
                                        if !q.is_empty() && !item.label.to_lowercase().contains(&q) {
                                            continue;
                                        }
                                        let id = item.id.clone();
                                        let lbl = item.label.clone();
                                        let lbl_cmp = item.label.clone();
                                        let lbl_cb = item.label.clone();
                                        let cb_row = cb_inner.clone();
                                        let hov = signal(false);
                                        let lbl_cmp2 = lbl_cmp.clone();
                                        let is_active = move || {
                                            active_title
                                                .get()
                                                .map(|t| t == lbl_cmp)
                                                .unwrap_or(false)
                                        };
                                        let is_active_text = move || {
                                            active_title
                                                .get()
                                                .map(|t| t == lbl_cmp2)
                                                .unwrap_or(false)
                                        };
                                        list = list.child(aui_press(
                                            PRESS_SCALE_ROW,
                                            view()
                                                .h(px(30.0))
                                                .px(px(8.0))
                                                .rounded(px(RADIUS_CONTROL))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .cursor(Cursor::Pointer)
                                                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                                                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                                                .on_press(move || cb_row(id.clone(), lbl_cb.clone()))
                                                .style_with(move |s| {
                                                    let p = _aui_pal.get();
                                                    s.bg(if is_active() || hov.get() {
                                                        p.hover
                                                    } else {
                                                        hsla(0.0, 0.0, 0.0, 0.0)
                                                    })
                                                })
                                                .child(
                                                    text(lbl)
                                                        .text_size(px(12.5))
                                                        .style_with(move |s| {
                                                            let p = _aui_pal.get();
                                                            s.text_color(if is_active_text() {
                                                                p.ink
                                                            } else {
                                                                p.ink_2
                                                            })
                                                        }),
                                                ),
                                        ));
                                    }
                                    list
                                })
                                .into_element()
                            },
                        )),
                )
        },
    );

    // Footer: Fork / Use this + ThemeToggle (expanded pill or compact button)
    let on_use = cbs.on_open_use_modal.clone();
    let footer = view()
        .p(px(10.0))
        .border_t_1()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .style_with(move |s| s.border_color(_aui_pal.get().line))
        .child(when(
            move || collapsed.get(),
            move || {
                view()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(aui_icon_button(AuiIcon::PanelRight, 16.0, 32.0, dark, move || {
                        collapsed.set(false);
                    }))
                    .child(aui_theme_toggle(dark, true))
            },
        ))
        .child(when(
            move || !collapsed.get(),
            move || {
                let on_use_btn = on_use.clone();
                let hov = signal(false);
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .child(aui_press(
                        PRESS_SCALE,
                        view()
                            .h(px(30.0))
                            .px(px(9.0))
                            .rounded(px(RADIUS_CONTROL))
                            .border_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .cursor(Cursor::Pointer)
                            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                            .on_press(move || on_use_btn())
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(if hov.get() { p.hover } else { p.surface })
                                    .border_color(p.btn_ring)
                                    .shadow(p.shadow_btn())
                            })
                            .child(aui_icon_reactive(AuiIcon::GitFork, 13.5, move || {
                                _aui_pal.get().ink_2
                            }))
                            .child(
                                text("Use this")
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            ),
                    ))
                    .child(aui_theme_toggle(dark, false))
            },
        ));

    let sidebar_ref = element_ref();
    let clock = use_aui_clock();
    let last_collapsed = stored(collapsed.get_untracked());
    effect(move || {
        let cur = collapsed.get();
        if last_collapsed.replace(cur) != cur && !clock.is_instant() && !reduce_motion() {
            sidebar_ref.animate_layout(LayoutTransition::spring(spring_sidebar()));
        }
    });

    view()
        .element_ref(&sidebar_ref)
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .transition_colors()
        .duration(DUR_NORMAL_MS)
        .style_with(move |s| {
            let p = _aui_pal.get();
            let w = if collapsed.get() {
                SIDEBAR_COLLAPSED_W
            } else {
                SIDEBAR_EXPANDED_W
            };
            s.w(px(w)).bg(p.canvas)
        })
        .child(
            view()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .child(header)
                .child(primary_nav)
                .child(recents_section),
        )
        .child(footer)
}
