//! Track A Overlays: `AuiDialog`, `AuiSheet` (Left / Right / Bottom drawer), and `AuiTooltip`.

use std::rc::Rc;

use nsh_base::{
    context_menu as base_context_menu, menu_item as base_menu_item,
    menu_separator as base_menu_separator, tooltip as base_tooltip,
};
use nsh_core::prelude::*;

use crate::{
    controls::basic::{AuiIconButton, AuiKbd},
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        DUR_FAST_MS, DUR_INSTANT_MS, DUR_NORMAL_MS, EASE_OUT_STRONG, aui_backdrop_overlay,
        aui_overlay_presence, aui_pop_in, aui_pop_presence, spring_sidebar, use_aui_clock,
    },
    theme::{
        AuiSize, HEADER_BAR_H, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_MODAL, aui_surface_popover,
        use_aui_theme,
    },
};

// =========================================================================
// AuiDialog (Centered modal with scrim, backdrop blur, 44px header, footer)
// =========================================================================

pub struct AuiDialog {
    open: Signal<bool>,
    title: String,
    subtitle: Option<String>,
    width: f32,
    close_on_backdrop: bool,
    close_on_escape: bool,
    body: Option<Rc<dyn Fn() -> AnyElement>>,
    footer: Option<Rc<dyn Fn() -> AnyElement>>,
}

impl AuiDialog {
    pub fn new(open: Signal<bool>, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            subtitle: None,
            width: 480.0,
            close_on_backdrop: true,
            close_on_escape: true,
            body: None,
            footer: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn close_on_backdrop(mut self, close: bool) -> Self {
        self.close_on_backdrop = close;
        self
    }

    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    pub fn body<E: IntoElement + 'static>(mut self, f: impl Fn() -> E + 'static) -> Self {
        self.body = Some(Rc::new(move || f().into_element()));
        self
    }

    pub fn footer<E: IntoElement + 'static>(mut self, f: impl Fn() -> E + 'static) -> Self {
        self.footer = Some(Rc::new(move || f().into_element()));
        self
    }
}

impl IntoElement for AuiDialog {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let open = self.open;
        let title = self.title;
        let subtitle = self.subtitle;
        let width = self.width;
        let close_bg = self.close_on_backdrop;
        let close_esc = self.close_on_escape;
        let body = self.body;
        let footer = self.footer;

        aui_overlay_presence(
            move || open.get(),
            175,
            move |visible| {
                let title_s = title.clone();
                let sub_s = subtitle.clone();
                let body_fn = body.clone();
                let footer_fn = footer.clone();

                let mut panel = aui_surface_popover()
                    .w(px(width))
                    .rounded(px(RADIUS_MODAL))
                    .flex()
                    .flex_col()
                    .child(
                        view()
                            .min_h(px(HEADER_BAR_H))
                            .px(px(16.0))
                            .py(px(10.0))
                            .border_b_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .style_with(move |s| s.border_color(ctx.palette().line))
                            .child(
                                view()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        text(title_s)
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                                    )
                                    .child(if let Some(sub) = sub_s {
                                        text(sub)
                                            .text_size(px(12.0))
                                            .style_with(move |s| s.text_color(ctx.palette().ink_3))
                                            .into_element()
                                    } else {
                                        view().into_element()
                                    }),
                            )
                            .child(
                                AuiIconButton::new(AuiIcon::Close)
                                    .size(AuiSize::Xs)
                                    .label("Close")
                                    .on_press(move || open.set(false)),
                            ),
                    );

                if let Some(bf) = body_fn {
                    panel = panel.child(view().w_full().p(px(16.0)).child(bf()));
                }

                if let Some(ff) = footer_fn {
                    panel = panel.child(
                        view()
                            .w_full()
                            .px(px(16.0))
                            .py(px(12.0))
                            .border_t_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.bg(p.inset).border_color(p.line)
                            })
                            .child(ff()),
                    );
                }

                let backdrop = aui_backdrop_overlay(
                    visible,
                    0.0,
                    close_bg.then_some(move || open.set(false)),
                );

                let mut panel_layer = overlay()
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
                    .child(aui_pop_presence(visible, panel).max_w(percentage(0.92)));

                if close_esc {
                    panel_layer = panel_layer.on_cancel(move || {
                        if open.get_untracked() {
                            open.set(false);
                        }
                    });
                }

                vec![backdrop.into_element(), panel_layer.into_element()]
            },
        )
    }
}

// =========================================================================
// AuiSheet (Edge slide-in drawer: Left / Right / Bottom)
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AuiSheetSide {
    Left,
    #[default]
    Right,
    Bottom,
}

pub struct AuiSheet {
    open: Signal<bool>,
    title: String,
    side: AuiSheetSide,
    extent: f32,
    close_on_backdrop: bool,
    close_on_escape: bool,
    body: Option<Rc<dyn Fn() -> AnyElement>>,
    footer: Option<Rc<dyn Fn() -> AnyElement>>,
}

impl AuiSheet {
    pub fn new(open: Signal<bool>, title: impl Into<String>) -> Self {
        Self {
            open,
            title: title.into(),
            side: AuiSheetSide::Right,
            extent: 380.0,
            close_on_backdrop: true,
            close_on_escape: true,
            body: None,
            footer: None,
        }
    }

    pub fn side(mut self, side: AuiSheetSide) -> Self {
        self.side = side;
        self
    }

    pub fn extent(mut self, px_extent: f32) -> Self {
        self.extent = px_extent;
        self
    }

    pub fn close_on_backdrop(mut self, close: bool) -> Self {
        self.close_on_backdrop = close;
        self
    }

    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    pub fn body<E: IntoElement + 'static>(mut self, f: impl Fn() -> E + 'static) -> Self {
        self.body = Some(Rc::new(move || f().into_element()));
        self
    }

    pub fn footer<E: IntoElement + 'static>(mut self, f: impl Fn() -> E + 'static) -> Self {
        self.footer = Some(Rc::new(move || f().into_element()));
        self
    }
}

impl IntoElement for AuiSheet {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let open = self.open;
        let title = self.title;
        let side = self.side;
        let extent = self.extent;
        let close_bg = self.close_on_backdrop;
        let close_esc = self.close_on_escape;
        let body = self.body;
        let footer = self.footer;

        aui_overlay_presence(
            move || open.get(),
            220,
            move |visible| {
                let title_s = title.clone();
                let body_fn = body.clone();
                let footer_fn = footer.clone();

                let backdrop = aui_backdrop_overlay(
                    visible,
                    0.0,
                    close_bg.then_some(move || open.set(false)),
                );

                let mut drawer = overlay()
                    .pointer_events(move || {
                        if visible.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(p.surface)
                            .border_color(p.overlay_ring)
                            .shadow(p.shadow_overlay())
                    });

                let (dx, dy) = match side {
                    AuiSheetSide::Right => {
                        drawer = drawer
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(px(extent))
                            .max_w(percentage(0.92))
                            .border_l_1();
                        (extent, 0.0)
                    }
                    AuiSheetSide::Left => {
                        drawer = drawer
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(px(extent))
                            .max_w(percentage(0.92))
                            .border_r_1();
                        (-extent, 0.0)
                    }
                    AuiSheetSide::Bottom => {
                        let h = extent.min(460.0);
                        drawer = drawer
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(h))
                            .max_h(percentage(0.88))
                            .rounded_t(px(RADIUS_MODAL))
                            .border_t_1();
                        (0.0, h)
                    }
                };

                if !clock.is_instant() && !reduce_motion() {
                    let tx = animated_value(dx);
                    let ty = animated_value(dy);
                    let op = animated_value(0.0);
                    effect(move || {
                        if visible.get() {
                            let anim = Animation::parallel([
                                Animation::spring(&tx, 0.0, spring_sidebar()),
                                Animation::spring(&ty, 0.0, spring_sidebar()),
                                Animation::timing(
                                    &op,
                                    1.0,
                                    Timing::new(DUR_FAST_MS, EASE_OUT_STRONG),
                                ),
                            ]);
                            let _ = anim.start();
                        } else {
                            let anim = Animation::parallel([
                                Animation::timing(
                                    &tx,
                                    dx,
                                    Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG),
                                ),
                                Animation::timing(
                                    &ty,
                                    dy,
                                    Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG),
                                ),
                                Animation::timing(
                                    &op,
                                    0.0,
                                    Timing::new(DUR_FAST_MS, EASE_OUT_STRONG),
                                ),
                            ]);
                            let _ = anim.start();
                        }
                    });
                    drawer = drawer
                        .bind_translate_x(&tx)
                        .bind_translate_y(&ty)
                        .bind_opacity(&op);
                }

                if close_esc {
                    drawer = drawer.on_cancel(move || {
                        if open.get_untracked() {
                            open.set(false);
                        }
                    });
                }

                drawer = drawer.child(
                    view()
                        .h(px(HEADER_BAR_H))
                        .px(px(16.0))
                        .border_b_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .style_with(move |s| s.border_color(ctx.palette().line))
                        .child(
                            text(title_s)
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        )
                        .child(
                            AuiIconButton::new(AuiIcon::Close)
                                .size(AuiSize::Xs)
                                .label("Close")
                                .on_press(move || open.set(false)),
                        ),
                );

                if let Some(bf) = body_fn {
                    drawer = drawer.child(
                        scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .child(view().w_full().p(px(16.0)).child(bf())),
                    );
                }

                if let Some(ff) = footer_fn {
                    drawer = drawer.child(
                        view()
                            .w_full()
                            .px(px(16.0))
                            .py(px(12.0))
                            .border_t_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.bg(p.inset).border_color(p.line)
                            })
                            .child(ff()),
                    );
                }

                vec![backdrop.into_element(), drawer.into_element()]
            },
        )
    }
}

// =========================================================================
// AuiTooltip (wraps nsh_base::tooltip with AUI tooltip_bg/fg/border + Kbd)
// =========================================================================

pub struct AuiTooltip {
    trigger: AnyElement,
    label: String,
    shortcut: Option<String>,
    placement: Placement,
    delay_ms: f64,
}

impl AuiTooltip {
    pub fn new(trigger: impl IntoElement, label: impl Into<String>) -> Self {
        Self {
            trigger: trigger.into_element(),
            label: label.into(),
            shortcut: None,
            placement: Placement::Top,
            delay_ms: 350.0,
        }
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn delay_ms(mut self, ms: f64) -> Self {
        self.delay_ms = ms;
        self
    }
}

impl IntoElement for AuiTooltip {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let mut bubble = view()
            .px(px(9.0))
            .py(px(5.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.tooltip_bg)
                    .border_color(p.tooltip_border)
                    .shadow(p.shadow_overlay())
            })
            .child(
                text(self.label)
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(ctx.palette().tooltip_fg)),
            );

        if let Some(sc) = self.shortcut {
            bubble = bubble.child(AuiKbd::new(sc));
        }

        let tip = base_tooltip()
            .placement(self.placement)
            .offset(px(6.0))
            .delay(self.delay_ms)
            .child(aui_pop_in(0.0, bubble));

        view().tooltip(tip).child(self.trigger).into_element()
    }
}

// =========================================================================
// AuiContextMenu (Right-click / Shift+F10 native menu over nsh_base::ContextMenu)
// =========================================================================

pub enum AuiContextMenuEntry {
    Item {
        label: String,
        icon: Option<AuiIcon>,
        shortcut: Option<String>,
        destructive: bool,
        disabled: bool,
        on_select: Option<Rc<dyn Fn()>>,
    },
    Separator,
}

pub struct AuiContextMenuItem {
    entry: AuiContextMenuEntry,
}

impl AuiContextMenuItem {
    pub fn action(label: impl Into<String>) -> Self {
        Self {
            entry: AuiContextMenuEntry::Item {
                label: label.into(),
                icon: None,
                shortcut: None,
                destructive: false,
                disabled: false,
                on_select: None,
            },
        }
    }

    pub fn separator() -> Self {
        Self {
            entry: AuiContextMenuEntry::Separator,
        }
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        if let AuiContextMenuEntry::Item { icon: slot, .. } = &mut self.entry {
            *slot = Some(icon);
        }
        self
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        if let AuiContextMenuEntry::Item { shortcut, .. } = &mut self.entry {
            *shortcut = Some(keys.into());
        }
        self
    }

    pub fn destructive(mut self) -> Self {
        if let AuiContextMenuEntry::Item { destructive, .. } = &mut self.entry {
            *destructive = true;
        }
        self
    }

    pub fn disabled(mut self) -> Self {
        if let AuiContextMenuEntry::Item { disabled, .. } = &mut self.entry {
            *disabled = true;
        }
        self
    }

    pub fn on_select(mut self, f: impl Fn() + 'static) -> Self {
        if let AuiContextMenuEntry::Item { on_select, .. } = &mut self.entry {
            *on_select = Some(Rc::new(f));
        }
        self
    }
}

pub struct AuiContextMenu {
    trigger: AnyElement,
    items: Vec<AuiContextMenuItem>,
    disabled: bool,
}

impl AuiContextMenu {
    pub fn new(trigger: impl IntoElement, items: Vec<AuiContextMenuItem>) -> Self {
        Self {
            trigger: trigger.into_element(),
            items,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for AuiContextMenu {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let mut menu_box = aui_surface_popover()
            .min_w(px(210.0))
            .p(px(5.0))
            .flex()
            .flex_col()
            .gap(px(2.0));

        for item in self.items {
            match item.entry {
                AuiContextMenuEntry::Separator => {
                    menu_box = menu_box.child(
                        base_menu_separator()
                            .w_full()
                            .h(px(1.0))
                            .my(px(3.0))
                            .style_with(move |s| s.bg(ctx.palette().line)),
                    );
                }
                AuiContextMenuEntry::Item {
                    label,
                    icon,
                    shortcut,
                    destructive,
                    disabled,
                    on_select,
                } => {
                    let hov = signal(false);
                    let mut left = view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0));
                    if let Some(ic) = icon {
                        left = left.child(aui_icon_reactive(ic, 13.5, move || {
                            let p = ctx.palette();
                            if destructive {
                                p.danger
                            } else if hov.get() {
                                p.ink
                            } else {
                                p.ink_2
                            }
                        }));
                    }
                    left = left.child(
                        text(label)
                            .text_size(px(12.5))
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.text_color(if destructive { p.danger } else { p.ink })
                            }),
                    );

                    let mut mi = base_menu_item()
                        .disabled(disabled)
                        .destructive(destructive)
                        .h(px(30.0))
                        .px(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .cursor(if disabled {
                            Cursor::Default
                        } else {
                            Cursor::Pointer
                        })
                        .opacity(if disabled { 0.45 } else { 1.0 })
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(14.0))
                        .on_mouse_enter(move |_: &MouseEvent| {
                            if !disabled {
                                hov.set(true);
                            }
                        })
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(if hov.get() {
                                if destructive {
                                    p.danger_tint
                                } else {
                                    p.hover
                                }
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(left);

                    if let Some(sc) = shortcut {
                        mi = mi.child(AuiKbd::new(sc));
                    }
                    if let Some(cb) = on_select {
                        mi = mi.on_select(move || {
                            if !disabled {
                                cb();
                            }
                        });
                    }
                    menu_box = menu_box.child(mi);
                }
            }
        }

        base_context_menu()
            .disabled(self.disabled)
            .trigger(self.trigger)
            .child(aui_pop_in(0.0, menu_box))
            .into_element()
    }
}
