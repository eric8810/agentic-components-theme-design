//! Track A Global Command Palette (`⌘K`): `AuiCommandPalette` & `AuiCommandAction`.
//!
//! Centered `RADIUS_MODAL (16px)` palette over a backdrop-blurred scrim with live search,
//! grouped sections, `AuiGlideMenu` hover highlight, `AuiKbd` shortcuts, Escape close,
//! and optional global `mod+k` keybinding via `nsh_core::prelude::on_key`.

use std::rc::Rc;

use nsh_core::{element::input, prelude::*};

use crate::{
    atoms::aui_glide_menu,
    controls::basic::AuiKbd,
    icons::{AuiIcon, aui_icon_reactive},
    motion::{aui_after, aui_backdrop_overlay, aui_overlay_presence, aui_pop_presence},
    theme::{RADIUS_MODAL, aui_surface_popover, use_aui_theme},
};

#[derive(Clone, Debug)]
pub struct AuiCommandAction {
    pub id: String,
    pub label: String,
    pub group: String,
    pub keywords: Vec<String>,
    pub icon: Option<AuiIcon>,
    pub shortcut: Option<String>,
}

impl AuiCommandAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: "Actions".to_string(),
            keywords: Vec::new(),
            icon: None,
            shortcut: None,
        }
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    pub fn keywords(mut self, words: Vec<impl Into<String>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
}

pub struct AuiCommandPalette {
    open: Signal<bool>,
    actions: Vec<AuiCommandAction>,
    placeholder: String,
    bind_mod_k: bool,
    on_select: Option<Rc<dyn Fn(String)>>,
}

impl AuiCommandPalette {
    pub fn new(open: Signal<bool>, actions: Vec<AuiCommandAction>) -> Self {
        Self {
            open,
            actions,
            placeholder: "Type a command or jump to component…".to_string(),
            bind_mod_k: true,
            on_select: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn bind_shortcut(mut self, enable: bool) -> Self {
        self.bind_mod_k = enable;
        self
    }

    pub fn on_select(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiCommandPalette {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let open = self.open;
        let query = signal(String::new());
        let active_idx = signal(0usize);
        let hovered = signal(Some(0usize));
        let search_ref = element_ref();
        let actions = Rc::new(self.actions);
        let placeholder = self.placeholder;
        let on_select = self.on_select;

        let filter_actions = {
            let acts = actions.clone();
            move |q_raw: &str| -> Vec<AuiCommandAction> {
                let q = q_raw.trim().to_lowercase();
                acts.iter()
                    .filter(|a| {
                        q.is_empty()
                            || a.label.to_lowercase().contains(&q)
                            || a.group.to_lowercase().contains(&q)
                            || a.keywords.iter().any(|k| k.to_lowercase().contains(&q))
                    })
                    .cloned()
                    .collect()
            }
        };

        // Reset highlight & auto-focus search field whenever palette opens
        effect(move || {
            if open.get() {
                untracked(|| {
                    active_idx.set(0);
                    hovered.set(Some(0));
                });
                let _ = aui_after(16, move || {
                    search_ref.focus();
                });
            }
        });

        // Reset highlight when query changes
        effect(move || {
            let _ = query.get();
            untracked(|| {
                active_idx.set(0);
                hovered.set(Some(0));
            });
        });

        let execute_active = {
            let filt = filter_actions.clone();
            let os = on_select.clone();
            Rc::new(move || {
                let matched = filt(&query.get_untracked());
                if matched.is_empty() {
                    return;
                }
                let idx = active_idx.get_untracked().min(matched.len() - 1);
                let id = matched[idx].id.clone();
                open.set(false);
                if let Some(cb) = &os {
                    cb(id);
                }
            })
        };

        if self.bind_mod_k {
            on_key("mod+k", move |_| {
                let next = !open.get_untracked();
                if next {
                    query.set(String::new());
                }
                open.set(next);
            });
        }

        let list_scroll = element_ref();
        let scroll_active_into_view = move |idx: usize| {
            let row_y = (idx as f32) * 38.0;
            let target = (row_y - 120.0).max(0.0);
            list_scroll.scroll_to_offset(px(target), false);
        };

        {
            let filt = filter_actions.clone();
            on_key("down", move |_| {
                if !open.get_untracked() {
                    return;
                }
                let len = filt(&query.get_untracked()).len();
                if len > 0 {
                    let next = (active_idx.get_untracked() + 1) % len;
                    active_idx.set(next);
                    hovered.set(Some(next));
                    scroll_active_into_view(next);
                }
            });
        }

        {
            let filt = filter_actions.clone();
            on_key("up", move |_| {
                if !open.get_untracked() {
                    return;
                }
                let len = filt(&query.get_untracked()).len();
                if len > 0 {
                    let cur = active_idx.get_untracked();
                    let next = if cur == 0 { len - 1 } else { cur - 1 };
                    active_idx.set(next);
                    hovered.set(Some(next));
                    scroll_active_into_view(next);
                }
            });
        }

        {
            let exec = execute_active.clone();
            on_key("enter", move |_| {
                if open.get_untracked() {
                    exec();
                }
            });
        }

        aui_overlay_presence(
            move || open.get(),
            175,
            move |visible| {
                let filt = filter_actions.clone();
                let os = on_select.clone();
                let ph = placeholder.clone();
                let exec_submit = execute_active.clone();

                let results = dynamic(move || {
                    let matched = filt(&query.get());

                    if matched.is_empty() {
                        return view()
                            .w_full()
                            .py(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                text("No matching commands")
                                    .text_size(px(13.0))
                                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                            )
                            .into_element();
                    }

                    let rows: Vec<AnyElement> = matched
                        .into_iter()
                        .enumerate()
                        .map(|(idx, act)| {
                            let id = act.id.clone();
                            let os_row = os.clone();
                            let mut left = view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(9.0));
                            if let Some(ic) = act.icon {
                                left = left.child(aui_icon_reactive(ic, 14.5, move || {
                                    let p = ctx.palette();
                                    if active_idx.get() == idx {
                                        p.ink
                                    } else {
                                        p.ink_2
                                    }
                                }));
                            }
                            left = left
                                .child(
                                    text(act.label)
                                        .text_size(px(13.0))
                                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                                )
                                .child(
                                    text(act.group)
                                        .text_size(px(11.0))
                                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                );

                            let mut row = view()
                                .w_full()
                                .h(px(36.0))
                                .px(px(10.0))
                                .cursor(Cursor::Pointer)
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    active_idx.set(idx);
                                    hovered.set(Some(idx));
                                })
                                .on_press(move || {
                                    open.set(false);
                                    if let Some(cb) = &os_row {
                                        cb(id.clone());
                                    }
                                })
                                .child(left);

                            if let Some(sc) = act.shortcut {
                                row = row.child(AuiKbd::new(sc));
                            }
                            row.into_element()
                        })
                        .collect();

                    scroll()
                        .element_ref(&list_scroll)
                        .w_full()
                        .max_h(px(320.0))
                        .child(
                            view()
                                .w_full()
                                .p(px(6.0))
                                .child(aui_glide_menu(36.0, 2.0, ctx.dark, rows, hovered)),
                        )
                        .into_element()
                });

                let modal = aui_surface_popover()
                    .w(px(560.0))
                    .rounded(px(RADIUS_MODAL))
                    .flex()
                    .flex_col()
                    .child(
                        view()
                            .w_full()
                            .h(px(46.0))
                            .px(px(14.0))
                            .border_b_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .style_with(move |s| s.border_color(ctx.palette().line))
                            .child(aui_icon_reactive(AuiIcon::Search, 15.0, move || {
                                ctx.palette().ink_3
                            }))
                            .child(
                                input()
                                    .element_ref(&search_ref)
                                    .flex_1()
                                    .value(move || query.get())
                                    .placeholder(ph)
                                    .on_change(move |s: &str| query.set(s.to_string()))
                                    .on_submit(move |_: &str| exec_submit())
                                    .text_size(px(14.0))
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            )
                            .child(AuiKbd::new("Esc")),
                    )
                    .child(results)
                    .child(
                        view()
                            .w_full()
                            .px(px(12.0))
                            .py(px(7.0))
                            .border_t_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.bg(p.inset).border_color(p.line)
                            })
                            .child(
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(AuiKbd::new("↑↓"))
                                    .child(
                                        text("navigate")
                                            .text_size(px(11.0))
                                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                    )
                                    .child(AuiKbd::new("↵"))
                                    .child(
                                        text("select")
                                            .text_size(px(11.0))
                                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                    ),
                            )
                            .child(
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(AuiKbd::new("⌘K"))
                                    .child(
                                        text("to toggle")
                                            .text_size(px(11.0))
                                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                    ),
                            ),
                    );

                let backdrop = aui_backdrop_overlay(visible, 0.0, Some(move || open.set(false)));

                let panel_layer = overlay()
                    .inset_0()
                    .pt(px(96.0))
                    .pointer_events(move || {
                        if visible.get() {
                            PointerEvents::BoxNone
                        } else {
                            PointerEvents::None
                        }
                    })
                    .flex()
                    .flex_col()
                    .items_center()
                    .on_cancel(move || {
                        if open.get_untracked() {
                            open.set(false);
                        }
                    })
                    .child(aui_pop_presence(visible, modal).max_w(percentage(0.92)));

                vec![backdrop.into_element(), panel_layer.into_element()]
            },
        )
    }
}
