//! Track A Select & Combobox controls: `AuiSelect` (with optional searchable Combobox mode).
//!
//! Renders an AUI `elevation.btn` trigger anchored to a native `aui_popover` overlay
//! with `aui_glide_menu` hover sliding highlight, group headers, search filter, and checkmark.

use std::rc::Rc;

use nsh_core::{element::input, prelude::*};

use crate::{
    atoms::aui_glide_menu,
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::{DUR_FAST_MS, PRESS_SCALE, aui_after, aui_pop_in, aui_popover, aui_press},
    theme::{
        AuiSize, RADIUS_CONTROL, aui_surface_popover, use_aui_theme,
    },
};

#[derive(Clone, Debug)]
pub struct AuiSelectOption {
    pub value: String,
    pub label: String,
    pub group: Option<String>,
    pub meta: Option<String>,
    pub disabled: bool,
}

impl AuiSelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            group: None,
            meta: None,
            disabled: false,
        }
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// AUI Select / Combobox dropdown control.
pub struct AuiSelect {
    value: Signal<Option<String>>,
    options: Vec<AuiSelectOption>,
    placeholder: String,
    searchable: bool,
    search_placeholder: String,
    size: AuiSize,
    width: f32,
    on_change: Option<Rc<dyn Fn(Option<String>)>>,
}

impl AuiSelect {
    pub fn new(value: Signal<Option<String>>, options: Vec<AuiSelectOption>) -> Self {
        Self {
            value,
            options,
            placeholder: "Select an option…".to_string(),
            searchable: false,
            search_placeholder: "Search options…".to_string(),
            size: AuiSize::Md,
            width: 240.0,
            on_change: None,
        }
    }

    /// Convenience constructor for searchable Combobox mode.
    pub fn combobox(value: Signal<Option<String>>, options: Vec<AuiSelectOption>) -> Self {
        Self::new(value, options).searchable()
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    pub fn search_placeholder(mut self, text: impl Into<String>) -> Self {
        self.search_placeholder = text.into();
        self
    }

    pub fn size(mut self, size: AuiSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    pub fn on_change(mut self, f: impl Fn(Option<String>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiSelect {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let open = signal(false);
        let query = signal(String::new());
        let hov = signal(false);
        let hovered_idx = signal(None::<usize>);
        let search_ref = element_ref();
        let val = self.value;
        let opts = Rc::new(self.options);
        let placeholder = self.placeholder;
        let searchable = self.searchable;
        let search_ph = self.search_placeholder;
        let on_change = self.on_change;
        let h = self.size.control_height();
        let font_sz = self.size.font_size();
        let width = self.width;

        let filter_opts = {
            let opts_f = opts.clone();
            move |q_raw: &str| -> Vec<AuiSelectOption> {
                let q = q_raw.trim().to_lowercase();
                opts_f
                    .iter()
                    .filter(|o| {
                        q.is_empty()
                            || o.label.to_lowercase().contains(&q)
                            || o.value.to_lowercase().contains(&q)
                    })
                    .cloned()
                    .collect()
            }
        };

        // Sync initial highlight + auto-focus search input when opening
        {
            let filt = filter_opts.clone();
            effect(move || {
                if open.get() {
                    let list = filt(&query.get_untracked());
                    let cur = val.get_untracked();
                    let initial_idx = cur
                        .as_deref()
                        .and_then(|v| list.iter().position(|o| !o.disabled && o.value == v))
                        .or_else(|| list.iter().position(|o| !o.disabled));
                    hovered_idx.set(initial_idx);
                    if searchable {
                        let _ = aui_after(16, move || {
                            search_ref.focus();
                        });
                    }
                }
            });
        }

        // Reset highlight to first enabled match when query changes
        {
            let filt = filter_opts.clone();
            effect(move || {
                let q = query.get();
                if open.get_untracked() {
                    let list = filt(&q);
                    hovered_idx.set(list.iter().position(|o| !o.disabled));
                }
            });
        }

        let commit_highlighted = {
            let filt = filter_opts.clone();
            let oc = on_change.clone();
            Rc::new(move || {
                let list = filt(&query.get_untracked());
                let Some(idx) = hovered_idx.get_untracked() else {
                    return;
                };
                if let Some(opt) = list.get(idx).filter(|o| !o.disabled) {
                    val.set(Some(opt.value.clone()));
                    open.set(false);
                    if let Some(cb) = &oc {
                        cb(Some(opt.value.clone()));
                    }
                }
            })
        };

        on_key("escape", move |_| {
            if open.get_untracked() {
                open.set(false);
            }
        });

        let list_scroll = element_ref();
        let scroll_opt_into_view = move |idx: usize| {
            let row_y = (idx as f32) * 34.0;
            let target = (row_y - 96.0).max(0.0);
            list_scroll.scroll_to_offset(px(target), false);
        };

        {
            let filt = filter_opts.clone();
            on_key("down", move |_| {
                if !open.get_untracked() {
                    return;
                }
                let list = filt(&query.get_untracked());
                let n = list.len();
                if n == 0 {
                    return;
                }
                let start = hovered_idx.get_untracked().map(|i| (i + 1) % n).unwrap_or(0);
                for step in 0..n {
                    let cand = (start + step) % n;
                    if !list[cand].disabled {
                        hovered_idx.set(Some(cand));
                        scroll_opt_into_view(cand);
                        break;
                    }
                }
            });
        }

        {
            let filt = filter_opts.clone();
            on_key("up", move |_| {
                if !open.get_untracked() {
                    return;
                }
                let list = filt(&query.get_untracked());
                let n = list.len();
                if n == 0 {
                    return;
                }
                let start = hovered_idx
                    .get_untracked()
                    .map(|i| if i == 0 { n - 1 } else { i - 1 })
                    .unwrap_or(n - 1);
                for step in 0..n {
                    let cand = (start + n - step) % n;
                    if !list[cand].disabled {
                        hovered_idx.set(Some(cand));
                        scroll_opt_into_view(cand);
                        break;
                    }
                }
            });
        }

        {
            let commit = commit_highlighted.clone();
            on_key("enter", move |_| {
                if open.get_untracked() {
                    commit();
                }
            });
        }

        let opts_trigger = opts.clone();
        let ph_trigger = placeholder.clone();
        let trigger = aui_press(
            PRESS_SCALE,
            view()
                .w(px(width))
                .h(px(h))
                .px(px(11.0))
                .rounded(px(RADIUS_CONTROL))
                .border_1()
                .cursor(Cursor::Pointer)
                .transition_colors()
                .duration(DUR_FAST_MS)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                .on_press(move || {
                    let next = !open.get_untracked();
                    if next {
                        query.set(String::new());
                    }
                    open.set(next);
                })
                .style_with(move |s| {
                    let p = ctx.palette();
                    s.bg(if hov.get() || open.get() {
                        p.inset
                    } else {
                        p.surface
                    })
                    .border_color(if open.get() { p.accent } else { p.btn_ring })
                    .shadow(p.shadow_btn())
                })
                .child(dynamic(move || {
                    let cur = val.get();
                    let found = cur
                        .as_deref()
                        .and_then(|v| opts_trigger.iter().find(|o| o.value == v))
                        .map(|o| o.label.clone());
                    let is_ph = found.is_none();
                    text(found.unwrap_or_else(|| ph_trigger.clone()))
                        .text_size(px(font_sz))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.text_color(if is_ph { p.ink_3 } else { p.ink })
                        })
                }))
                .child(aui_chevron_animated(
                    AuiIcon::ChevronDown,
                    13.0,
                    move || open.get(),
                    180.0,
                    move || ctx.palette().ink_3,
                )),
        );

        aui_popover(open, Placement::Bottom, Align::Start, 5.0, trigger, move || {
            let filt_pop = filter_opts.clone();
            let oc_pop = on_change.clone();
            let ph_s = search_ph.clone();
            let commit_sub = commit_highlighted.clone();

            let mut panel = aui_surface_popover()
                .w(px(width.max(220.0)))
                .p(px(5.0))
                .flex()
                .flex_col()
                .gap(px(4.0));

            if searchable {
                panel = panel.child(
                    view()
                        .w_full()
                        .h(px(30.0))
                        .px(px(8.0))
                        .rounded(px(6.0))
                        .border_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(p.field).border_color(p.line)
                        })
                        .child(aui_icon_reactive(AuiIcon::Search, 12.5, move || {
                            ctx.palette().ink_3
                        }))
                        .child(
                            input()
                                .element_ref(&search_ref)
                                .flex_1()
                                .value(move || query.get())
                                .placeholder(ph_s)
                                .on_change(move |s: &str| query.set(s.to_string()))
                                .on_submit(move |_: &str| commit_sub())
                                .text_size(px(12.0))
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        ),
                );
            }

            let list = dynamic(move || {
                let filtered = filt_pop(&query.get());

                if filtered.is_empty() {
                    return view()
                        .w_full()
                        .py(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            text("No matches")
                                .text_size(px(12.0))
                                .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                        )
                        .into_element();
                }

                let rows: Vec<AnyElement> = filtered
                    .into_iter()
                    .enumerate()
                    .map(|(idx, opt)| {
                        let v_pick = opt.value.clone();
                        let v_sel = opt.value.clone();
                        let oc_row = oc_pop.clone();
                        let dis = opt.disabled;

                        let mut right = view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0));
                        if let Some(meta) = opt.meta {
                            right = right.child(
                                text(meta)
                                    .text_size(px(11.0))
                                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                            );
                        }
                        right = right.child(when(
                            move || val.get().as_deref() == Some(v_sel.as_str()),
                            move || {
                                aui_pop_in(
                                    0.0,
                                    aui_icon_reactive(AuiIcon::Check, 13.0, move || {
                                        ctx.palette().accent
                                    }),
                                )
                            },
                        ));

                        view()
                            .w_full()
                            .h(px(32.0))
                            .px(px(8.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .cursor(if dis { Cursor::Default } else { Cursor::Pointer })
                            .opacity(if dis { 0.45 } else { 1.0 })
                            .on_mouse_enter(move |_: &MouseEvent| {
                                if !dis {
                                    hovered_idx.set(Some(idx));
                                }
                            })
                            .on_press(move || {
                                if dis {
                                    return;
                                }
                                val.set(Some(v_pick.clone()));
                                open.set(false);
                                if let Some(cb) = &oc_row {
                                    cb(Some(v_pick.clone()));
                                }
                            })
                            .child(
                                text(opt.label)
                                    .text_size(px(12.5))
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            )
                            .child(right)
                            .into_element()
                    })
                    .collect();

                view()
                    .w_full()
                    .max_h(px(240.0))
                    .on_mouse_leave(move |_: &MouseEvent| hovered_idx.set(None))
                    .child(
                        scroll()
                            .element_ref(&list_scroll)
                            .max_h(px(240.0))
                            .child(aui_glide_menu(32.0, 2.0, ctx.dark, rows, hovered_idx)),
                    )
                    .into_element()
            });

            panel.child(list).into_element()
        })
        .into_element()
    }
}
