//! Track A Imperative Toast Notification Queue: `AuiToastHost`, `AuiToastHandle`, `use_aui_toast()`.
//!
//! Backed by `nsh_base::{ToastManager, ToastStack, ToastStackState, ToastMotion::sonner()}`
//! for stacked Sonner-style layering, spring expansion on hover (pausing auto-dismiss),
//! swipe/Escape dismissal, and terminal status-line fallback.

use std::{rc::Rc, time::Duration};

use nsh_base::{
    Anchor, SwipeDirection, ToastManager, ToastMotion, ToastOptions, ToastStackState,
    ToastTransitionStatus, toast, toast_stack,
};
use nsh_core::{prelude::*, time::now};

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant},
    controls::basic::{AuiButton, AuiIconButton},
    icons::{AuiIcon, aui_icon_reactive},
    motion::use_aui_clock,
    theme::{AuiSize, AuiTone, RADIUS_CARD, aui_surface_popover, use_aui_theme},
};

#[derive(Clone)]
pub struct AuiToastSpec {
    pub title: String,
    pub description: Option<String>,
    pub tone: AuiTone,
    pub duration_ms: Option<u64>,
    pub action_label: Option<String>,
    pub on_action: Option<Rc<dyn Fn()>>,
}

impl AuiToastSpec {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: AuiTone::Neutral,
            duration_ms: Some(4200),
            action_label: None,
            on_action: None,
        }
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn tone(mut self, tone: AuiTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn duration_ms(mut self, ms: Option<u64>) -> Self {
        self.duration_ms = ms;
        self
    }

    pub fn action(mut self, label: impl Into<String>, f: impl Fn() + 'static) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(Rc::new(f));
        self
    }
}

#[derive(Clone)]
struct ToastEntry {
    id: u64,
    spec: AuiToastSpec,
    status: ToastTransitionStatus,
}

impl PartialEq for ToastEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.status == other.status && self.spec.title == other.spec.title
    }
}

/// Imperative handle provided by `AuiRoot` / `provide_aui_toast()` to fire notifications anywhere.
#[derive(Clone, Copy)]
pub struct AuiToastHandle {
    manager: Stored<ToastManager<u64, AuiToastSpec>>,
    next_id: Stored<u64>,
    visible: Signal<Vec<ToastEntry>>,
}

impl AuiToastHandle {
    fn sync(self) {
        let items: Vec<ToastEntry> = self.manager.with(|m| {
            m.visible(4)
                .map(|(id, spec, status)| ToastEntry {
                    id: *id,
                    spec: spec.clone(),
                    status,
                })
                .collect()
        });
        self.visible.set(items);
    }

    pub fn push(self, spec: AuiToastSpec) -> u64 {
        let id = self.next_id.get() + 1;
        self.next_id.replace(id);
        let timeout = spec.duration_ms.map(Duration::from_millis);
        self.manager.with(|m| {
            m.push(id, spec, ToastOptions::timeout(timeout), now());
        });
        self.sync();
        id
    }

    pub fn info(self, title: impl Into<String>) -> u64 {
        self.push(AuiToastSpec::new(title).tone(AuiTone::Accent))
    }

    pub fn success(self, title: impl Into<String>) -> u64 {
        self.push(AuiToastSpec::new(title).tone(AuiTone::Success))
    }

    pub fn warning(self, title: impl Into<String>) -> u64 {
        self.push(AuiToastSpec::new(title).tone(AuiTone::Warning))
    }

    pub fn error(self, title: impl Into<String>) -> u64 {
        self.push(AuiToastSpec::new(title).tone(AuiTone::Danger))
    }

    pub fn dismiss(self, id: u64) {
        self.manager.with(|m| m.dismiss(&id, now()));
        self.sync();
    }

    pub fn clear_all(self) {
        let ids: Vec<u64> = self.visible.get_untracked().iter().map(|e| e.id).collect();
        for id in ids {
            self.manager.with(|m| m.dismiss(&id, now()));
        }
        self.sync();
    }
}

/// Provide a toast notification queue in the current reactive scope and return its handle + host view.
pub fn provide_aui_toast(anchor: Anchor) -> (AuiToastHandle, View) {
    let clock = use_aui_clock();
    let manager = stored(ToastManager::<u64, AuiToastSpec>::new(ToastMotion::sonner()));
    let next_id = stored(0u64);
    let visible = signal(Vec::<ToastEntry>::new());
    let stack_state = ToastStackState::new();

    let handle = AuiToastHandle {
        manager,
        next_id,
        visible,
    };
    provide_context(handle);

    if !clock.is_instant() {
        let state_tick = stack_state.clone();
        set_interval(Duration::from_millis(60), move || {
            let changed = manager.with(|m| m.advance(now(), state_tick.is_expanded()).changed);
            if changed {
                handle.sync();
            }
        });
    }

    let ctx = use_aui_theme();
    let host = view().child(when(
        move || !visible.get().is_empty(),
        move || {
            let stack_el = toast_stack()
                .placement(anchor)
                .state(stack_state.clone())
                .w(px(360.0))
                .child(each(
                    visible,
                    |e| e.id,
                    move |entry_sig, _| {
                        let entry = entry_sig.get_untracked();
                        let id = entry.id;
                        let tone = entry.spec.tone;
                        let icon = match tone {
                            AuiTone::Success => AuiIcon::CheckCircle,
                            AuiTone::Warning => AuiIcon::AlertTriangle,
                            AuiTone::Danger => AuiIcon::XCircle,
                            AuiTone::Accent => AuiIcon::Info,
                            AuiTone::Neutral => AuiIcon::Bell,
                        };

                        let mut text_col = view()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                text(entry.spec.title.clone())
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            );
                        if let Some(desc) = entry.spec.description.clone() {
                            text_col = text_col.child(
                                text(desc)
                                    .text_size(px(12.0))
                                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                            );
                        }

                        let mut card = aui_surface_popover()
                            .w_full()
                            .px(px(12.0))
                            .py(px(10.0))
                            .rounded(px(RADIUS_CARD))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(aui_icon_reactive(icon, 16.0, move || {
                                let (_, _, _, dot) = tone.colors(ctx.palette());
                                dot
                            }))
                            .child(text_col);

                        if let Some(act_lbl) = entry.spec.action_label.clone() {
                            let cb = entry.spec.on_action.clone();
                            card = card.child(
                                AuiButton::new(act_lbl)
                                    .variant(AuiButtonVariant::Secondary)
                                    .size(AuiButtonSize::Xs)
                                    .on_press(move || {
                                        if let Some(f) = &cb {
                                            f();
                                        }
                                        handle.dismiss(id);
                                    }),
                            );
                        }

                        card = card.child(
                            AuiIconButton::new(AuiIcon::Close)
                                .size(AuiSize::Xs)
                                .on_press(move || handle.dismiss(id)),
                        );

                        toast()
                            .transition_status(move || entry_sig.get().status)
                            .swipe_direction(SwipeDirection::Right)
                            .accessibility_label(entry.spec.title)
                            .on_dismiss_request(move || handle.dismiss(id))
                            .w_full()
                            .child(card)
                    },
                ));

            let mut frame = view()
                .w_full()
                .h_full()
                .p(px(18.0))
                .pointer_events(PointerEvents::BoxNone)
                .flex()
                .flex_col();
            frame = match anchor {
                Anchor::TopLeft => frame.justify_start().items_start(),
                Anchor::TopCenter => frame.justify_start().items_center(),
                Anchor::TopRight => frame.justify_start().items_end(),
                Anchor::BottomLeft => frame.justify_end().items_start(),
                Anchor::BottomCenter => frame.justify_end().items_center(),
                Anchor::BottomRight => frame.justify_end().items_end(),
                _ => frame.justify_end().items_end(),
            };

            overlay()
                .pointer_events(PointerEvents::BoxNone)
                .child(frame.child(stack_el))
        },
    ));

    (handle, host)
}

/// Read the active `AuiToastHandle` from context (provided automatically by `AuiRoot`).
pub fn use_aui_toast() -> Option<AuiToastHandle> {
    use_context::<AuiToastHandle>()
}
