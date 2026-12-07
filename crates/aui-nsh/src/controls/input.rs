//! Track A Form Inputs: `AuiTextInput`, `AuiTextarea`, and `AuiField`.
//!
//! Enforces AUI form aesthetics: `RADIUS_CONTROL (8px)`, hairline borders shifting to
//! `border.strong` / `accent` on focus (zero outer browser outline), IME-safe submission,
//! leading/trailing vector icons, clear button, and semantic danger validation feedback.

use std::rc::Rc;

use nsh_core::{
    element::{IntoReactive, Reactive, input},
    prelude::*,
};

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        DUR_FAST_MS, DUR_INSTANT_MS, PRESS_SCALE_ICON, aui_collapsible, aui_fade_up, aui_pop_in,
        aui_press,
    },
    theme::{AuiSize, RADIUS_CONTROL, use_aui_theme},
};

// =========================================================================
// AuiTextInput
// =========================================================================

pub struct AuiTextInput {
    value: Signal<String>,
    placeholder: String,
    size: AuiSize,
    leading_icon: Option<AuiIcon>,
    trailing_icon: Option<AuiIcon>,
    clearable: bool,
    disabled: Reactive<bool>,
    invalid: Reactive<bool>,
    error: Option<Reactive<Option<String>>>,
    on_change: Option<Rc<dyn Fn(String)>>,
    on_submit: Option<Rc<dyn Fn(String)>>,
}

impl AuiTextInput {
    pub fn new(value: Signal<String>) -> Self {
        Self {
            value,
            placeholder: String::new(),
            size: AuiSize::Md,
            leading_icon: None,
            trailing_icon: None,
            clearable: false,
            disabled: Reactive::Static(false),
            invalid: Reactive::Static(false),
            error: None,
            on_change: None,
            on_submit: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn size(mut self, size: AuiSize) -> Self {
        self.size = size;
        self
    }

    pub fn leading_icon(mut self, icon: AuiIcon) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn trailing_icon(mut self, icon: AuiIcon) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    pub fn invalid(mut self, invalid: impl IntoReactive<bool>) -> Self {
        self.invalid = invalid.into_reactive();
        self
    }

    pub fn error(mut self, err: impl IntoReactive<Option<String>>) -> Self {
        self.error = Some(err.into_reactive());
        self
    }

    pub fn on_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_submit(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiTextInput {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let val = self.value;
        let focused = signal(false);
        let disabled = Rc::new(self.disabled);
        let invalid = Rc::new(self.invalid);
        let error = self.error.map(Rc::new);
        let on_change = self.on_change;
        let on_submit = self.on_submit;

        let h = self.size.control_height();
        let font_sz = self.size.font_size();
        let icon_sz = self.size.icon_size();

        let err_for_border = error.clone();
        let inv_for_border = invalid.clone();
        let dis_for_style = disabled.clone();

        let mut field = view()
            .w_full()
            .h(px(h))
            .px(px(10.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let p = ctx.palette();
                let is_inv = inv_for_border.get()
                    || err_for_border
                        .as_ref()
                        .is_some_and(|e| e.get().is_some());
                let is_foc = focused.get();
                let is_dis = dis_for_style.get();
                let border = if is_inv {
                    p.danger
                } else if is_foc {
                    p.accent
                } else {
                    p.line_strong
                };
                s.bg(if is_dis { p.field } else { p.surface })
                    .border_color(border)
                    .opacity(if is_dis { 0.55 } else { 1.0 })
            });

        if let Some(ic) = self.leading_icon {
            field = field.child(aui_icon_reactive(ic, icon_sz, move || {
                let p = ctx.palette();
                if focused.get() { p.ink_2 } else { p.ink_3 }
            }));
        }

        let dis_in = disabled.clone();
        let oc = on_change.clone();
        let os = on_submit.clone();
        let mut inp = input()
            .flex_1()
            .min_w(px(0.0))
            .value(move || val.get())
            .placeholder(self.placeholder)
            .disabled(move || dis_in.get())
            .text_size(px(font_sz))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_change(move |next: &str| {
                let s = next.to_string();
                val.set(s.clone());
                if let Some(cb) = &oc {
                    cb(s);
                }
            })
            .style_with(move |s| s.text_color(ctx.palette().ink));

        if let Some(cb) = os {
            inp = inp.on_submit(move |submitted: &str| cb(submitted.to_string()));
        }

        field = field.child(inp);

        if self.clearable {
            let oc_clear = on_change.clone();
            field = field.child(when(
                move || !val.get().is_empty(),
                move || {
                    let oc_inner = oc_clear.clone();
                    let clear_hov = signal(false);
                    aui_pop_in(
                        0.0,
                        aui_press(
                            PRESS_SCALE_ICON,
                            view()
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .cursor(Cursor::Pointer)
                                .transition_colors()
                                .duration(DUR_INSTANT_MS)
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_enter(move |_: &MouseEvent| clear_hov.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| clear_hov.set(false))
                                .on_press(move || {
                                    val.set(String::new());
                                    if let Some(cb) = &oc_inner {
                                        cb(String::new());
                                    }
                                })
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.bg(if clear_hov.get() {
                                        p.hover
                                    } else {
                                        hsla(0.0, 0.0, 0.0, 0.0)
                                    })
                                })
                                .child(aui_icon_reactive(AuiIcon::Close, 11.0, move || {
                                    let p = ctx.palette();
                                    if clear_hov.get() { p.ink } else { p.ink_3 }
                                })),
                        ),
                    )
                },
            ));
        } else if let Some(ic) = self.trailing_icon {
            field = field.child(aui_icon_reactive(ic, icon_sz, move || ctx.palette().ink_3));
        }

        if let Some(err_sig) = error {
            let has_err = signal(untracked(|| {
                err_sig.get().is_some_and(|m| !m.is_empty())
            }));
            let err_watch = err_sig.clone();
            effect(move || {
                has_err.set(err_watch.get().is_some_and(|m| !m.is_empty()));
            });
            return view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(field)
                .child(aui_collapsible(
                    move || has_err.get(),
                    move || {
                        let e_inner = err_sig.clone();
                        aui_fade_up(
                            0.0,
                            text(move || e_inner.get().unwrap_or_default())
                                .text_size(px(11.5))
                                .style_with(move |s| s.text_color(ctx.palette().danger)),
                        )
                        .into_element()
                    },
                ))
                .into_element();
        }

        field.into_element()
    }
}

// =========================================================================
// AuiTextarea (multiline native text input)
// =========================================================================

pub struct AuiTextarea {
    value: Signal<String>,
    placeholder: String,
    min_height: f32,
    disabled: Reactive<bool>,
    invalid: Reactive<bool>,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl AuiTextarea {
    pub fn new(value: Signal<String>) -> Self {
        Self {
            value,
            placeholder: String::new(),
            min_height: 76.0,
            disabled: Reactive::Static(false),
            invalid: Reactive::Static(false),
            on_change: None,
        }
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn min_height(mut self, h: f32) -> Self {
        self.min_height = h;
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    pub fn invalid(mut self, invalid: impl IntoReactive<bool>) -> Self {
        self.invalid = invalid.into_reactive();
        self
    }

    pub fn on_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiTextarea {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let val = self.value;
        let focused = signal(false);
        let disabled = Rc::new(self.disabled);
        let invalid = Rc::new(self.invalid);
        let on_change = self.on_change;

        let dis_s = disabled.clone();
        let inv_s = invalid.clone();
        view()
            .w_full()
            .min_h(px(self.min_height))
            .p(px(10.0))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let p = ctx.palette();
                let border = if inv_s.get() {
                    p.danger
                } else if focused.get() {
                    p.accent
                } else {
                    p.line_strong
                };
                s.bg(if dis_s.get() { p.field } else { p.surface })
                    .border_color(border)
                    .opacity(if dis_s.get() { 0.55 } else { 1.0 })
            })
            .child(
                input()
                    .w_full()
                    .min_h(px((self.min_height - 20.0).max(40.0)))
                    .multiline(true)
                    .value(move || val.get())
                    .placeholder(self.placeholder)
                    .disabled(move || disabled.get())
                    .text_size(px(13.0))
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .on_change(move |next: &str| {
                        let s = next.to_string();
                        val.set(s.clone());
                        if let Some(cb) = &on_change {
                            cb(s);
                        }
                    })
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            )
            .into_element()
    }
}

// =========================================================================
// AuiField (Label + Required marker + Control + Hint / Error)
// =========================================================================

pub struct AuiField {
    label: String,
    required: bool,
    hint: Option<String>,
    error: Option<Reactive<Option<String>>>,
    control: AnyElement,
}

impl AuiField {
    pub fn new(label: impl Into<String>, control: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            required: false,
            hint: None,
            error: None,
            control: control.into_element(),
        }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn error(mut self, err: impl IntoReactive<Option<String>>) -> Self {
        self.error = Some(err.into_reactive());
        self
    }
}

impl IntoElement for AuiField {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let mut lbl_row = view()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(
                text(self.label)
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );

        if self.required {
            lbl_row = lbl_row.child(
                text("*")
                    .text_size(px(12.5))
                    .style_with(move |s| s.text_color(ctx.palette().danger)),
            );
        }

        let mut col = view()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(lbl_row)
            .child(self.control);

        let hint = self.hint;
        if let Some(err) = self.error {
            let err = Rc::new(err);
            col = col.child(dynamic(move || {
                if let Some(e) = err.get().filter(|s| !s.is_empty()) {
                    aui_fade_up(
                        0.0,
                        text(e)
                            .text_size(px(11.5))
                            .style_with(move |s| s.text_color(ctx.palette().danger)),
                    )
                    .into_element()
                } else if let Some(h) = &hint {
                    text(h.clone())
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3))
                        .into_element()
                } else {
                    view().into_element()
                }
            }));
        } else if let Some(h) = hint {
            col = col.child(
                text(h)
                    .text_size(px(11.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
            );
        }

        col.into_element()
    }
}
