//! Core context-aware Fluent Builder controls:
//! `AuiButton`, `AuiIconButton`, `AuiChip`, `AuiBadge`, `AuiKbd`,
//! `AuiDivider`, `AuiSkeleton`, `AuiTextRow`, and `AuiEmptyState`.

use std::rc::Rc;

use nsh_core::{
    element::{IntoReactive, Reactive},
    prelude::*,
};

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_progress_ring},
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        DUR_FAST_MS, DUR_INSTANT_MS, PRESS_SCALE, PRESS_SCALE_ICON, aui_pop_in, aui_press_when,
        aui_pulse_dot, use_aui_clock,
    },
    theme::{
        AuiRadius, AuiSize, AuiTagHue, AuiTone, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL,
        derive_tag_colors, use_aui_theme, with_alpha,
    },
};

// =========================================================================
// AuiButton (Fluent Builder)
// =========================================================================

pub struct AuiButton {
    label: Reactive<String>,
    variant: AuiButtonVariant,
    size: AuiButtonSize,
    icon: Option<AuiIcon>,
    trailing_icon: Option<AuiIcon>,
    disabled: Reactive<bool>,
    loading: Reactive<bool>,
    full_width: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl AuiButton {
    pub fn new(label: impl IntoReactive<String>) -> Self {
        Self {
            label: label.into_reactive(),
            variant: AuiButtonVariant::Secondary,
            size: AuiButtonSize::Md,
            icon: None,
            trailing_icon: None,
            disabled: Reactive::Static(false),
            loading: Reactive::Static(false),
            full_width: false,
            on_press: None,
        }
    }

    pub fn variant(mut self, variant: AuiButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: AuiButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn trailing_icon(mut self, icon: AuiIcon) -> Self {
        self.trailing_icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    pub fn loading(mut self, loading: impl IntoReactive<bool>) -> Self {
        self.loading = loading.into_reactive();
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn on_press(mut self, f: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiButton {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let hov = signal(false);
        let variant = self.variant;
        let size = self.size;
        let disabled = Rc::new(self.disabled);
        let loading = Rc::new(self.loading);
        let label = Rc::new(self.label);
        let on_press = self.on_press;

        let (height, pad_x, font_sz, icon_sz) = match size {
            AuiButtonSize::Xs => (26.0, 9.0, 12.0, 12.5),
            AuiButtonSize::Sm => (29.0, 12.0, 12.5, 13.5),
            AuiButtonSize::Md => (34.0, 15.0, 13.0, 14.5),
        };

        let is_inactive = {
            let d = disabled.clone();
            let l = loading.clone();
            move || d.get() || l.get()
        };
        let enabled_sig = signal(!untracked(&is_inactive));
        {
            let inact_eff = is_inactive.clone();
            effect(move || {
                enabled_sig.set(!inact_eff());
            });
        }

        let fg_fn = move || {
            let p = ctx.palette();
            match variant {
                AuiButtonVariant::Primary => p.on_primary,
                AuiButtonVariant::Accent => p.on_accent,
                AuiButtonVariant::Success => p.on_accent,
                AuiButtonVariant::Danger => p.on_accent,
                AuiButtonVariant::Secondary => p.ink,
                AuiButtonVariant::Ghost => {
                    if hov.get() { p.ink } else { p.ink_2 }
                }
            }
        };

        let mut btn = view()
            .h(px(height))
            .px(px(pad_x))
            .rounded(px(RADIUS_PILL))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hov.set(false));

        if self.full_width {
            btn = btn.w_full();
        }

        let inact_press = is_inactive.clone();
        if let Some(cb) = on_press {
            btn = btn.on_press(move || {
                if !inact_press() {
                    cb();
                }
            });
        }

        let inact_style = is_inactive.clone();
        btn = btn.style_with(move |s| {
            let p = ctx.palette();
            let h = hov.get();
            let off = inact_style();
            let s = s
                .cursor(if off { Cursor::Default } else { Cursor::Pointer })
                .opacity(if off { 0.50 } else { 1.0 });

            match variant {
                AuiButtonVariant::Primary => s
                    .bg(if h && !off { with_alpha(p.ink, 0.90) } else { p.ink })
                    .shadow(crate::theme::AuiPalette::shadow_filled_highlight()),
                AuiButtonVariant::Accent => s
                    .bg(if h && !off { p.accent_ink } else { p.accent })
                    .shadow(crate::theme::AuiPalette::shadow_filled_highlight()),
                AuiButtonVariant::Success => s
                    .bg(if h && !off { with_alpha(p.success, 0.90) } else { p.success })
                    .shadow(crate::theme::AuiPalette::shadow_filled_highlight()),
                AuiButtonVariant::Danger => s
                    .bg(if h && !off { with_alpha(p.danger, 0.90) } else { p.danger })
                    .shadow(crate::theme::AuiPalette::shadow_filled_highlight()),
                AuiButtonVariant::Secondary => s
                    .border_1()
                    .bg(if h && !off { p.inset } else { p.surface })
                    .border_color(p.btn_ring)
                    .shadow(p.shadow_btn()),
                AuiButtonVariant::Ghost => s.bg(if h && !off {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                }),
            }
        });

        let load_view = loading.clone();
        let lead_icon = self.icon;
        btn = btn.child(dynamic(move || {
            if load_view.get() {
                let fg = fg_fn();
                aui_pop_in(
                    0.0,
                    aui_progress_ring(icon_sz, 1.8, with_alpha(fg, 0.25), fg, true, 0.30),
                )
            } else if let Some(ic) = lead_icon {
                view().child(aui_icon_reactive(ic, icon_sz, fg_fn))
            } else {
                view()
            }
        }));

        let lbl = label.clone();
        btn = btn.child(
            text(move || lbl.get())
                .text_size(px(font_sz))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(fg_fn())),
        );

        if let Some(ic) = self.trailing_icon {
            btn = btn.child(aui_icon_reactive(ic, icon_sz, fg_fn));
        }

        aui_press_when(PRESS_SCALE, move || enabled_sig.get(), btn).into_element()
    }
}

// =========================================================================
// AuiIconButton (Fluent Builder)
// =========================================================================

pub struct AuiIconButton {
    icon: AuiIcon,
    size: AuiSize,
    variant: AuiButtonVariant,
    disabled: Reactive<bool>,
    label: Option<String>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl AuiIconButton {
    pub fn new(icon: AuiIcon) -> Self {
        Self {
            icon,
            size: AuiSize::Sm,
            variant: AuiButtonVariant::Ghost,
            disabled: Reactive::Static(false),
            label: None,
            on_press: None,
        }
    }

    pub fn size(mut self, size: AuiSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: AuiButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Accessibility label exposed to screen readers and automated UI queries.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_press(mut self, f: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiIconButton {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let hov = signal(false);
        let box_sz = self.size.control_height();
        let icon_sz = self.size.icon_size();
        let variant = self.variant;
        let disabled = Rc::new(self.disabled);
        let on_press = self.on_press;

        let dis_eff = disabled.clone();
        let enabled_sig = signal(!untracked(|| dis_eff.get()));
        effect(move || {
            enabled_sig.set(!dis_eff.get());
        });

        let mut btn = view()
            .w(px(box_sz))
            .h(px(box_sz))
            .rounded(px(RADIUS_CONTROL))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hov.set(false));

        if let Some(lbl) = self.label {
            btn = btn.label(lbl);
        }

        let dis_p = disabled.clone();
        if let Some(cb) = on_press {
            btn = btn.on_press(move || {
                if !dis_p.get() {
                    cb();
                }
            });
        }

        let dis_s = disabled.clone();
        btn = btn
            .style_with(move |s| {
                let p = ctx.palette();
                let h = hov.get();
                let off = dis_s.get();
                let s = s
                    .cursor(if off { Cursor::Default } else { Cursor::Pointer })
                    .opacity(if off { 0.45 } else { 1.0 });
                match variant {
                    AuiButtonVariant::Secondary => s
                        .border_1()
                        .bg(if h && !off { p.inset } else { p.surface })
                        .border_color(p.btn_ring)
                        .shadow(p.shadow_btn()),
                    AuiButtonVariant::Primary => s.bg(p.ink),
                    _ => s.bg(if h && !off {
                        p.hover
                    } else {
                        hsla(0.0, 0.0, 0.0, 0.0)
                    }),
                }
            })
            .child(aui_icon_reactive(self.icon, icon_sz, move || {
                let p = ctx.palette();
                match variant {
                    AuiButtonVariant::Primary => p.on_primary,
                    _ if hov.get() => p.ink,
                    _ => p.ink_2,
                }
            }));

        aui_press_when(PRESS_SCALE_ICON, move || enabled_sig.get(), btn).into_element()
    }
}

// =========================================================================
// AuiChip (inline monospace code chip per spec/components/01-atoms.md §2)
// =========================================================================

pub struct AuiChip {
    label: Reactive<String>,
    tone: AuiTone,
}

impl AuiChip {
    pub fn new(label: impl IntoReactive<String>) -> Self {
        Self {
            label: label.into_reactive(),
            tone: AuiTone::Neutral,
        }
    }

    pub fn tone(mut self, tone: AuiTone) -> Self {
        self.tone = tone;
        self
    }
}

impl IntoElement for AuiChip {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let tone = self.tone;
        let label = Rc::new(self.label);
        view()
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(RADIUS_CHIP))
            .flex()
            .items_center()
            .style_with(move |s| {
                let p = ctx.palette();
                let (bg, _, _, _) = tone.colors(p);
                s.bg(if tone == AuiTone::Neutral { p.inset } else { bg })
            })
            .child(
                text(move || label.get())
                    .text_size(px(12.0))
                    .font_family("JetBrains Mono, ui-monospace, monospace")
                    .style_with(move |s| {
                        let p = ctx.palette();
                        let (_, _, ink, _) = tone.colors(p);
                        s.text_color(ink)
                    }),
            )
            .into_element()
    }
}

// =========================================================================
// AuiBadge (context-aware semantic status pill / tag pill)
// =========================================================================

pub struct AuiBadge {
    label: Reactive<String>,
    tone: Option<AuiTone>,
    hue: Option<AuiTagHue>,
    dot: bool,
    pulse: bool,
}

impl AuiBadge {
    pub fn new(label: impl IntoReactive<String>) -> Self {
        Self {
            label: label.into_reactive(),
            tone: Some(AuiTone::Neutral),
            hue: None,
            dot: false,
            pulse: false,
        }
    }

    pub fn tone(mut self, tone: AuiTone) -> Self {
        self.tone = Some(tone);
        self.hue = None;
        self
    }

    pub fn hue(mut self, hue: AuiTagHue) -> Self {
        self.hue = Some(hue);
        self.tone = None;
        self
    }

    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    /// Enable live animated pulsing status dot (automatically enables `.dot()`).
    pub fn pulse(mut self) -> Self {
        self.dot = true;
        self.pulse = true;
        self
    }
}

impl IntoElement for AuiBadge {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let tone = self.tone;
        let hue = self.hue;
        let show_dot = self.dot;
        let is_pulse = self.pulse;
        let label = Rc::new(self.label);

        let resolve = move || {
            let p = ctx.palette();
            if let Some(h) = hue {
                let base = h.base_color();
                let (fill, border, ink) = derive_tag_colors(p, base);
                (fill, border, ink, base)
            } else {
                tone.unwrap_or(AuiTone::Neutral).colors(p)
            }
        };

        let mut pill = view()
            .h(px(22.0))
            .px(px(8.0))
            .rounded(px(RADIUS_PILL))
            .border_1()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let (fill, border, _, _) = resolve();
                s.bg(fill).border_color(border)
            });

        if show_dot {
            if is_pulse {
                pill = pill.child(aui_pulse_dot(6.0, move || {
                    let (_, _, _, dot) = resolve();
                    dot
                }));
            } else {
                pill = pill.child(
                    view()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded(px(RADIUS_PILL))
                        .style_with(move |s| {
                            let (_, _, _, dot) = resolve();
                            s.bg(dot)
                        }),
                );
            }
        }

        pill.child(
            text(move || label.get())
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| {
                    let (_, _, ink, _) = resolve();
                    s.text_color(ink)
                }),
        )
        .into_element()
    }
}

// =========================================================================
// AuiKbd (Keyboard shortcut keycap pill)
// =========================================================================

pub struct AuiKbd {
    keys: String,
}

impl AuiKbd {
    pub fn new(keys: impl Into<String>) -> Self {
        Self { keys: keys.into() }
    }
}

impl IntoElement for AuiKbd {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        view()
            .h(px(20.0))
            .px(px(5.0))
            .rounded(px(5.0))
            .border_1()
            .flex()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.field).border_color(p.line_strong)
            })
            .child(
                text(self.keys)
                    .text_size(px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family("JetBrains Mono, ui-monospace, monospace")
                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
            )
            .into_element()
    }
}

// =========================================================================
// AuiDivider
// =========================================================================

pub struct AuiDivider {
    vertical: bool,
    soft: bool,
    label: Option<String>,
}

impl Default for AuiDivider {
    fn default() -> Self {
        Self::horizontal()
    }
}

impl AuiDivider {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            soft: false,
            label: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            vertical: true,
            soft: false,
            label: None,
        }
    }

    pub fn soft(mut self) -> Self {
        self.soft = true;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl IntoElement for AuiDivider {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let soft = self.soft;
        let line_color = move || {
            let p = ctx.palette();
            if soft { p.line_soft } else { p.line }
        };

        if self.vertical {
            return view()
                .w(px(1.0))
                .h_full()
                .flex_shrink_0()
                .style_with(move |s| s.bg(line_color()))
                .into_element();
        }

        if let Some(lbl) = self.label {
            return view()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(view().flex_1().h(px(1.0)).style_with(move |s| s.bg(line_color())))
                .child(
                    text(lbl)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                )
                .child(view().flex_1().h(px(1.0)).style_with(move |s| s.bg(line_color())))
                .into_element();
        }

        view()
            .w_full()
            .h(px(1.0))
            .style_with(move |s| s.bg(line_color()))
            .into_element()
    }
}

// =========================================================================
// AuiSkeleton (low-contrast breathing shimmer placeholder)
// =========================================================================

pub struct AuiSkeleton {
    width: Option<f32>,
    height: f32,
    radius: AuiRadius,
}

impl AuiSkeleton {
    pub fn new(height: f32) -> Self {
        Self {
            width: None,
            height,
            radius: AuiRadius::Control,
        }
    }

    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    pub fn radius(mut self, r: AuiRadius) -> Self {
        self.radius = r;
        self
    }
}

impl IntoElement for AuiSkeleton {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let pulse = animated_value(1.0);
        if !clock.is_instant() && !reduce_motion() {
            let anim = Animation::sequence([
                Animation::timing(&pulse, 0.45, Timing::new(900.0, Easing::EaseInOut)),
                Animation::timing(&pulse, 1.0, Timing::new(900.0, Easing::EaseInOut)),
            ])
            .looped(None);
            let _ = anim.start();
        }

        let mut el = view()
            .h(px(self.height))
            .rounded(px(self.radius.px_value()))
            .bind_opacity(&pulse)
            .style_with(move |s| s.bg(ctx.palette().field));
        if let Some(w) = self.width {
            el = el.w(px(w));
        } else {
            el = el.w_full();
        }
        el.into_element()
    }
}

// =========================================================================
// AuiTextRow (Canonical key-value summary row per 01-atoms.md §11)
// =========================================================================

pub struct AuiTextRow {
    label: String,
    value: Reactive<String>,
    meta: Option<String>,
    divider: bool,
}

impl AuiTextRow {
    pub fn new(label: impl Into<String>, value: impl IntoReactive<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into_reactive(),
            meta: None,
            divider: false,
        }
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn divider(mut self) -> Self {
        self.divider = true;
        self
    }
}

impl IntoElement for AuiTextRow {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let val = Rc::new(self.value);
        let mut right = view()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(
                text(move || val.get())
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );

        if let Some(m) = self.meta {
            right = right.child(
                text(m)
                    .text_size(px(12.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
            );
        }

        let mut row = view()
            .w_full()
            .min_h(px(40.0))
            .py(px(8.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                text(self.label)
                    .text_size(px(13.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
            )
            .child(right);

        if self.divider {
            row = row
                .border_b_1()
                .style_with(move |s| s.border_color(ctx.palette().line));
        }

        row.into_element()
    }
}

// =========================================================================
// AuiEmptyState
// =========================================================================

pub struct AuiEmptyState {
    icon: AuiIcon,
    title: String,
    description: Option<String>,
    actions: Vec<AnyElement>,
}

impl AuiEmptyState {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            icon: AuiIcon::Inbox,
            title: title.into(),
            description: None,
            actions: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        self.icon = icon;
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_element());
        self
    }
}

impl IntoElement for AuiEmptyState {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let mut col = view()
            .w_full()
            .py(px(32.0))
            .px(px(20.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .child(
                view()
                    .w(px(42.0))
                    .h(px(42.0))
                    .rounded(px(RADIUS_CONTROL))
                    .border_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(p.field).border_color(p.line)
                    })
                    .child(aui_icon_reactive(self.icon, 20.0, move || {
                        ctx.palette().ink_2
                    })),
            )
            .child(
                text(self.title)
                    .text_size(px(14.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(ctx.palette().ink)),
            );

        if let Some(desc) = self.description {
            col = col.child(
                text(desc)
                    .text_size(px(12.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
            );
        }

        if !self.actions.is_empty() {
            let mut row = view().pt(px(6.0)).flex().flex_row().items_center().gap(px(8.0));
            for a in self.actions {
                row = row.child(a);
            }
            col = col.child(row);
        }

        col.into_element()
    }
}
