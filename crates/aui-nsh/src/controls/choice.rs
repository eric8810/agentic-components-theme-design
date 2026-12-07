//! Track A Selection & Toggle Controls:
//! `AuiCheckbox`, `AuiRadioGroup`, `AuiSwitchControl`, and `AuiSegmentedControl`.
//!
//! Wraps `nsh-base`'s accessible `checkbox`, `radio`, and `radio_group` headless engines
//! with AUI styling, tactile `0.96` press springs, and context-aware `AuiTheme`.

use std::rc::Rc;

use nsh_base::{checkbox, radio, radio_group};
use nsh_core::{
    element::{IntoReactive, Reactive},
    geometry::Axis,
    prelude::*,
};

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        DUR_FAST_MS, DUR_INSTANT_MS, PRESS_SCALE, PRESS_SCALE_ROW, aui_follow_transition,
        aui_pop_in, aui_press, aui_press_when, spring_glide, use_aui_clock,
    },
    theme::{RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, use_aui_theme},
};

// =========================================================================
// AuiCheckbox (wraps nsh_base::checkbox)
// =========================================================================

pub struct AuiCheckbox {
    checked: Signal<bool>,
    indeterminate: Reactive<bool>,
    disabled: Reactive<bool>,
    label: Option<String>,
    description: Option<String>,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl AuiCheckbox {
    pub fn new(checked: Signal<bool>) -> Self {
        Self {
            checked,
            indeterminate: Reactive::Static(false),
            disabled: Reactive::Static(false),
            label: None,
            description: None,
            on_change: None,
        }
    }

    pub fn indeterminate(mut self, ind: impl IntoReactive<bool>) -> Self {
        self.indeterminate = ind.into_reactive();
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiCheckbox {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let checked = self.checked;
        let ind = Rc::new(self.indeterminate);
        let disabled = Rc::new(self.disabled);
        let on_change = self.on_change;

        let ind_box = ind.clone();
        let ind_ic = ind.clone();
        let dis_style = disabled.clone();
        let dis_prop = disabled.clone();
        let dis_eff = disabled.clone();
        let enabled_sig = signal(!untracked(|| dis_eff.get()));
        effect(move || {
            enabled_sig.set(!dis_eff.get());
        });

        let box_el = view()
            .w(px(18.0))
            .h(px(18.0))
            .rounded(px(RADIUS_CHIP))
            .border_1()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let p = ctx.palette();
                let active = checked.get() || ind_box.get();
                s.bg(if active { p.accent } else { p.surface })
                    .border_color(if active { p.accent } else { p.line_strong })
            })
            .child(dynamic(move || {
                if ind_ic.get() {
                    aui_pop_in(
                        0.0,
                        aui_icon_reactive(AuiIcon::Minus, 11.5, move || ctx.palette().on_accent),
                    )
                    .into_element()
                } else if checked.get() {
                    aui_pop_in(
                        0.0,
                        aui_icon_reactive(AuiIcon::Check, 11.5, move || ctx.palette().on_accent),
                    )
                    .into_element()
                } else {
                    view().into_element()
                }
            }));

        let mut row = checkbox()
            .checked(move || checked.get())
            .indeterminate(move || ind.get())
            .disabled(move || dis_prop.get())
            .on_change(move |next: &bool| {
                checked.set(*next);
                if let Some(cb) = &on_change {
                    cb(*next);
                }
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(9.0))
            .style_with(move |s| {
                let off = dis_style.get();
                s.cursor(if off { Cursor::Default } else { Cursor::Pointer })
                    .opacity(if off { 0.5 } else { 1.0 })
            })
            .child(box_el);

        if let Some(lbl) = self.label {
            let mut txt_col = view().flex().flex_col().gap(px(2.0)).child(
                text(lbl)
                    .text_size(px(13.0))
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );
            if let Some(desc) = self.description {
                txt_col = txt_col.child(
                    text(desc)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                );
            }
            row = row.child(txt_col);
        }

        aui_press_when(PRESS_SCALE, move || enabled_sig.get(), row).into_element()
    }
}

// =========================================================================
// AuiRadioGroup (wraps nsh_base::radio_group + radio)
// =========================================================================

#[derive(Clone, Debug)]
pub struct AuiRadioOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub disabled: bool,
}

impl AuiRadioOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

pub struct AuiRadioGroup {
    value: Signal<String>,
    options: Vec<AuiRadioOption>,
    horizontal: bool,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl AuiRadioGroup {
    pub fn new(value: Signal<String>, options: Vec<AuiRadioOption>) -> Self {
        Self {
            value,
            options,
            horizontal: false,
            on_change: None,
        }
    }

    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    pub fn on_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiRadioGroup {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let selected = self.value;
        let on_change = self.on_change;

        let mut grp = radio_group()
            .axis(if self.horizontal {
                Axis::Horizontal
            } else {
                Axis::Vertical
            })
            .flex()
            .gap(px(if self.horizontal { 16.0 } else { 8.0 }));
        grp = if self.horizontal {
            grp.flex_row().items_center()
        } else {
            grp.flex_col()
        };

        for opt in self.options {
            let v_check = opt.value.clone();
            let v_set = opt.value.clone();
            let v_dot = opt.value.clone();
            let v_ring = opt.value.clone();
            let oc = on_change.clone();
            let dis = opt.disabled;

            let circle = view()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(RADIUS_PILL))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .transition_colors()
                .duration(DUR_FAST_MS)
                .style_with(move |s| {
                    let p = ctx.palette();
                    let on = selected.get() == v_ring;
                    s.bg(if on { p.ink } else { p.surface })
                        .border_color(if on { p.ink } else { p.line_strong })
                })
                .child(when(
                    move || selected.get() == v_dot,
                    move || {
                        aui_pop_in(
                            0.0,
                            view()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded(px(RADIUS_PILL))
                                .style_with(move |s| s.bg(ctx.palette().on_primary)),
                        )
                    },
                ));

            let mut txt = view().flex().flex_col().gap(px(2.0)).child(
                text(opt.label)
                    .text_size(px(13.0))
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );
            if let Some(desc) = opt.description {
                txt = txt.child(
                    text(desc)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                );
            }

            grp = grp.child(aui_press_when(
                PRESS_SCALE_ROW,
                move || !dis,
                radio()
                    .checked(move || selected.get() == v_check)
                    .disabled(dis)
                    .on_change(move |on: &bool| {
                        if *on {
                            selected.set(v_set.clone());
                            if let Some(cb) = &oc {
                                cb(v_set.clone());
                            }
                        }
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .cursor(if dis { Cursor::Default } else { Cursor::Pointer })
                    .opacity(if dis { 0.5 } else { 1.0 })
                    .child(circle)
                    .child(txt),
            ));
        }

        grp.into_element()
    }
}

// =========================================================================
// AuiSwitchControl (context-aware spring switch with optional label)
// =========================================================================

pub struct AuiSwitchControl {
    checked: Signal<bool>,
    compact: bool,
    disabled: Reactive<bool>,
    label: Option<String>,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl AuiSwitchControl {
    pub fn new(checked: Signal<bool>) -> Self {
        Self {
            checked,
            compact: false,
            disabled: Reactive::Static(false),
            label: None,
            on_change: None,
        }
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiSwitchControl {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let checked = self.checked;
        let disabled = Rc::new(self.disabled);
        let on_change = self.on_change;
        let (track_w, track_h, thumb_d, travel) = if self.compact {
            (30.0, 18.0, 14.0, 12.0)
        } else {
            (38.0, 22.0, 18.0, 16.0)
        };

        let tx = animated_value(if checked.get_untracked() { travel } else { 0.0 });
        effect(move || {
            let target = if checked.get() { travel } else { 0.0 };
            if clock.is_instant() {
                tx.set(target);
            } else {
                let _ = tx.spring(target, spring_glide());
            }
        });

        let compact = self.compact;
        let track = view()
            .w(px(track_w))
            .h(px(track_h))
            .p(px(2.0))
            .rounded(px(RADIUS_PILL))
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let p = ctx.palette();
                let on = checked.get();
                s.bg(if on {
                    if compact { p.accent } else { p.ink }
                } else {
                    p.line_strong
                })
            })
            .child(
                view()
                    .w(px(thumb_d))
                    .h(px(thumb_d))
                    .rounded(px(RADIUS_PILL))
                    .bind_translate_x(&tx)
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(if !compact && checked.get() {
                            p.on_primary
                        } else {
                            hsla(0.0, 0.0, 1.0, 1.0)
                        })
                        .shadow(p.shadow_btn())
                    }),
            );

        let dis_p = disabled.clone();
        let dis_s = disabled.clone();
        let dis_eff = disabled.clone();
        let enabled_sig = signal(!untracked(|| dis_eff.get()));
        effect(move || {
            enabled_sig.set(!dis_eff.get());
        });
        let mut row = view()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(9.0))
            .on_press(move || {
                if !dis_p.get() {
                    let next = !checked.get_untracked();
                    checked.set(next);
                    if let Some(cb) = &on_change {
                        cb(next);
                    }
                }
            })
            .style_with(move |s| {
                let off = dis_s.get();
                s.cursor(if off { Cursor::Default } else { Cursor::Pointer })
                    .opacity(if off { 0.5 } else { 1.0 })
            })
            .child(track);

        if let Some(lbl) = self.label {
            row = row.child(
                text(lbl)
                    .text_size(px(13.0))
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );
        }

        aui_press_when(PRESS_SCALE, move || enabled_sig.get(), row).into_element()
    }
}

// =========================================================================
// AuiSegmentedControl (context-aware 2-4 option segmented pill selector)
// =========================================================================

pub struct AuiSegmentedControl<T: Copy + PartialEq + 'static> {
    selected: Signal<T>,
    options: Vec<(String, T)>,
    on_change: Option<Rc<dyn Fn(T)>>,
}

impl<T: Copy + PartialEq + 'static> AuiSegmentedControl<T> {
    pub fn new(selected: Signal<T>, options: Vec<(impl Into<String>, T)>) -> Self {
        Self {
            selected,
            options: options.into_iter().map(|(l, v)| (l.into(), v)).collect(),
            on_change: None,
        }
    }

    pub fn on_change(mut self, f: impl Fn(T) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl<T: Copy + PartialEq + 'static> IntoElement for AuiSegmentedControl<T> {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let sel = self.selected;
        let on_change = self.on_change;

        let option_refs: Rc<Vec<(T, ElementRef)>> = Rc::new(
            self.options
                .iter()
                .map(|(_, v)| (*v, element_ref()))
                .collect(),
        );
        let refs_for_follow = option_refs.clone();

        let sliding_thumb = view()
            .absolute()
            .top(px(3.0))
            .bottom(px(3.0))
            .pointer_events(PointerEvents::None)
            .rounded(px(RADIUS_CHIP))
            .follow(move || {
                let cur = sel.get();
                refs_for_follow
                    .iter()
                    .find(|(v, _)| *v == cur)
                    .map(|(_, r)| *r)
            })
            .follow_transition(move || aui_follow_transition())
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.surface).shadow(p.shadow_btn())
            });

        let mut track = view()
            .relative()
            .p(px(3.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.field).border_color(p.line)
            })
            .child(sliding_thumb);

        for ((label, val), (_, r)) in self.options.into_iter().zip(option_refs.iter()) {
            let oc = on_change.clone();
            let hov = signal(false);
            let item_ref = *r;
            track = track.child(aui_press(
                PRESS_SCALE,
                view()
                    .element_ref(&item_ref)
                    .px(px(10.0))
                    .py(px(4.5))
                    .rounded(px(RADIUS_CHIP))
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                    .on_press(move || {
                        sel.set(val);
                        if let Some(cb) = &oc {
                            cb(val);
                        }
                    })
                    .child(
                        text(label)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.text_color(if sel.get() == val || hov.get() {
                                    p.ink
                                } else {
                                    p.ink_2
                                })
                            }),
                    ),
            ));
        }

        track.into_element()
    }
}
