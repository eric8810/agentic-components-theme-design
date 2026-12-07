//! Track A Tabs control: `AuiTabs` (`Pill` and `Underline` variants) built on `nsh_base::tabs`.
//!
//! Inherits full roving arrow-key navigation & `AccessibilityRole::Tab` from `nsh_base`,
//! styled with AUI Cool Slate surfaces, optional leading icons, and count badges.

use std::rc::Rc;

use nsh_base::{tab, tabs};
use nsh_core::prelude::*;

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::{DUR_INSTANT_MS, PRESS_SCALE, aui_follow_transition, aui_press_when},
    theme::{RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AuiTabsVariant {
    #[default]
    Pill,
    Underline,
}

#[derive(Clone, Debug)]
pub struct AuiTabItem {
    pub id: String,
    pub label: String,
    pub icon: Option<AuiIcon>,
    pub badge: Option<String>,
    pub disabled: bool,
}

impl AuiTabItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

pub struct AuiTabs {
    active: Signal<String>,
    items: Vec<AuiTabItem>,
    variant: AuiTabsVariant,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl AuiTabs {
    pub fn new(active: Signal<String>, items: Vec<AuiTabItem>) -> Self {
        Self {
            active,
            items,
            variant: AuiTabsVariant::Pill,
            on_change: None,
        }
    }

    pub fn variant(mut self, variant: AuiTabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn on_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiTabs {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let active = self.active;
        let variant = self.variant;
        let on_change = self.on_change;

        let item_refs: Rc<Vec<(String, ElementRef)>> = Rc::new(
            self.items
                .iter()
                .map(|it| (it.id.clone(), element_ref()))
                .collect(),
        );
        let refs_follow = item_refs.clone();

        let indicator = match variant {
            AuiTabsVariant::Pill => view()
                .absolute()
                .top(px(3.0))
                .bottom(px(3.0))
                .pointer_events(PointerEvents::None)
                .rounded(px(RADIUS_CHIP))
                .follow(move || {
                    let cur = active.get();
                    refs_follow.iter().find(|(id, _)| *id == cur).map(|(_, r)| *r)
                })
                .follow_transition(move || aui_follow_transition())
                .style_with(move |s| {
                    let p = ctx.palette();
                    s.bg(p.surface).shadow(p.shadow_btn())
                }),
            AuiTabsVariant::Underline => view()
                .absolute()
                .bottom(px(0.0))
                .h(px(2.0))
                .pointer_events(PointerEvents::None)
                .rounded(px(RADIUS_PILL))
                .follow(move || {
                    let cur = active.get();
                    refs_follow.iter().find(|(id, _)| *id == cur).map(|(_, r)| *r)
                })
                .follow_transition(move || aui_follow_transition())
                .style_with(move |s| s.bg(ctx.palette().ink)),
        };

        let mut list = tabs().relative().flex().flex_row().items_center();

        list = match variant {
            AuiTabsVariant::Pill => list
                .p(px(3.0))
                .rounded(px(RADIUS_CONTROL))
                .border_1()
                .gap(px(2.0))
                .style_with(move |s| {
                    let p = ctx.palette();
                    s.bg(p.field).border_color(p.line)
                }),
            AuiTabsVariant::Underline => list
                .w_full()
                .border_b_1()
                .gap(px(4.0))
                .style_with(move |s| s.border_color(ctx.palette().line)),
        };

        list = list.child(indicator);

        for (item, (_, anchor_ref)) in self.items.into_iter().zip(item_refs.iter()) {
            let id_sel = item.id.clone();
            let id_press = item.id.clone();
            let id_fg = item.id.clone();
            let oc = on_change.clone();
            let dis = item.disabled;
            let hov = signal(false);
            let target_ref = *anchor_ref;

            let mut row = view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0));

            if let Some(ic) = item.icon {
                let id_ic = item.id.clone();
                row = row.child(aui_icon_reactive(ic, 13.5, move || {
                    let p = ctx.palette();
                    if active.get() == id_ic || hov.get() {
                        p.ink
                    } else {
                        p.ink_3
                    }
                }));
            }

            row = row.child(
                text(item.label)
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.text_color(if active.get() == id_fg || hov.get() {
                            p.ink
                        } else {
                            p.ink_2
                        })
                    }),
            );

            if let Some(badge) = item.badge {
                row = row.child(
                    view()
                        .px(px(5.5))
                        .py(px(1.0))
                        .rounded(px(RADIUS_PILL))
                        .style_with(move |s| s.bg(ctx.palette().hover_strong))
                        .child(
                            text(badge)
                                .text_size(px(10.5))
                                .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                        ),
                );
            }

            let mut t = tab()
                .selected(move || active.get() == id_sel)
                .disabled(dis)
                .on_mouse_enter(move |_: &MouseEvent| {
                    if !dis {
                        hov.set(true);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                .on_press(move || {
                    if !dis {
                        active.set(id_press.clone());
                        if let Some(cb) = &oc {
                            cb(id_press.clone());
                        }
                    }
                })
                .cursor(if dis { Cursor::Default } else { Cursor::Pointer })
                .opacity(if dis { 0.45 } else { 1.0 })
                .transition_colors()
                .duration(DUR_INSTANT_MS);

            t = match variant {
                AuiTabsVariant::Pill => t
                    .element_ref(&target_ref)
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(RADIUS_CHIP))
                    .child(row),
                AuiTabsVariant::Underline => t
                    .px(px(10.0))
                    .pt(px(6.0))
                    .pb(px(0.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(row)
                    .child(view().element_ref(&target_ref).w_full().h(px(2.0))),
            };

            list = list.child(aui_press_when(PRESS_SCALE, move || !dis, t));
        }

        list.into_element()
    }
}
