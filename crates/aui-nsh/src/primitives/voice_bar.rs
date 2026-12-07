//! Track B Primitive: `AuiMultimodalVoiceBar` — Multimodal attachment thumbnail strip
//! (`40×40px` chips) + live 16-bar compositor voice waveform + live transcription + Stop CTA.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_waveform_bars},
    controls::basic::AuiButton,
    icons::{AuiIcon, aui_icon_reactive},
    motion::{DUR_INSTANT_MS, PRESS_SCALE_ICON, aui_pop_in, aui_press, aui_shimmer_text},
    theme::{RADIUS_CHIP, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuiAttachment {
    pub id: String,
    pub label: String,
    pub is_image: bool,
}

impl AuiAttachment {
    pub fn image(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            is_image: true,
        }
    }

    pub fn file(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            is_image: false,
        }
    }
}

pub struct AuiMultimodalVoiceBar {
    recording: Signal<bool>,
    transcript: Signal<String>,
    attachments: Signal<Vec<AuiAttachment>>,
    on_end: Option<Rc<dyn Fn(String)>>,
}

impl AuiMultimodalVoiceBar {
    pub fn new(
        recording: Signal<bool>,
        transcript: Signal<String>,
        attachments: Signal<Vec<AuiAttachment>>,
    ) -> Self {
        Self {
            recording,
            transcript,
            attachments,
            on_end: None,
        }
    }

    pub fn on_end(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_end = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiMultimodalVoiceBar {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let recording = self.recording;
        let transcript = self.transcript;
        let attachments = self.attachments;
        let on_end = self.on_end;

        let att_strip = dynamic(move || {
            let list = attachments.get();
            if list.is_empty() {
                return view().into_element();
            }
            let mut row = view()
                .w_full()
                .px(px(12.0))
                .pt(px(10.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0));
            for (idx, att) in list.into_iter().enumerate() {
                let rem_id = att.id.clone();
                let rem_hov = signal(false);
                row = row.child(aui_pop_in(
                    (idx as f32) * 35.0,
                    view()
                        .h(px(40.0))
                        .px(px(10.0))
                        .rounded(px(RADIUS_CHIP))
                        .border_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(7.0))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(p.field).border_color(p.line)
                        })
                        .child(aui_icon_reactive(
                            if att.is_image {
                                AuiIcon::Image
                            } else {
                                AuiIcon::Paperclip
                            },
                            15.0,
                            move || ctx.palette().ink_2,
                        ))
                        .child(
                            text(att.label)
                                .text_size(px(12.0))
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        )
                        .child(aui_press(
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
                                .on_mouse_enter(move |_: &MouseEvent| rem_hov.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| rem_hov.set(false))
                                .on_press(move || {
                                    let mut cur = attachments.get_untracked();
                                    cur.retain(|a| a.id != rem_id);
                                    attachments.set(cur);
                                })
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.bg(if rem_hov.get() {
                                        p.hover
                                    } else {
                                        hsla(0.0, 0.0, 0.0, 0.0)
                                    })
                                })
                                .child(aui_icon_reactive(AuiIcon::Close, 10.0, move || {
                                    let p = ctx.palette();
                                    if rem_hov.get() { p.ink } else { p.ink_3 }
                                })),
                        )),
                ));
            }
            row.into_element()
        });

        // 16-bar live pure-Y compositor voice waveform (constant bar width, pill caps)
        let peaks = [
            0.35f32, 0.75, 0.55, 0.95, 0.45, 0.85, 0.65, 1.0, 0.50, 0.88, 0.40, 0.78, 0.60, 0.92,
            0.48, 0.68,
        ];
        let wave = aui_waveform_bars(
            &peaks,
            move || recording.get(),
            2.5,
            3.0,
            26.0,
            move || {
                let p = ctx.palette();
                if recording.get() {
                    p.accent
                } else {
                    p.line_strong
                }
            },
        );

        let controls_row = view()
            .w_full()
            .p(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .child(wave)
                    .child(dynamic(move || {
                        let t = transcript.get();
                        if t.is_empty() && recording.get() {
                            aui_shimmer_text(
                                || "Listening…".to_string(),
                                || true,
                                13.0,
                                FontWeight::NORMAL,
                                ctx.dark,
                            )
                            .into_element()
                        } else {
                            let display = if t.is_empty() {
                                "Press Start Voice to dictate".to_string()
                            } else {
                                t
                            };
                            text(display)
                                .text_size(px(13.0))
                                .style_with(move |s| s.text_color(ctx.palette().ink_2))
                                .into_element()
                        }
                    })),
            )
            .child(dynamic(move || {
                let oe = on_end.clone();
                if recording.get() {
                    AuiButton::new("End")
                        .icon(AuiIcon::SquareStop)
                        .variant(AuiButtonVariant::Danger)
                        .size(AuiButtonSize::Sm)
                        .on_press(move || {
                            recording.set(false);
                            if let Some(cb) = &oe {
                                cb(transcript.get_untracked());
                            }
                        })
                        .into_element()
                } else {
                    AuiButton::new("Start Voice")
                        .icon(AuiIcon::Mic)
                        .variant(AuiButtonVariant::Primary)
                        .size(AuiButtonSize::Sm)
                        .on_press(move || recording.set(true))
                        .into_element()
                }
            }));

        aui_surface_card()
            .w_full()
            .flex()
            .flex_col()
            .child(att_strip)
            .child(controls_row)
            .into_element()
    }
}
