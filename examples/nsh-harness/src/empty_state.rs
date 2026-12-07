//! 4-Beat Home Entrance Storyboard (`EmptyState`) matching `EmptyState.vue` 1:1:
//! Beat 1 (170ms): `Hello Shane`
//! Beat 2 (330ms): `What can I help you with?`
//! Beat 3 (400ms): Tall Hero `PromptBar`
//! Beat 4 (550ms): 3 rotatable suggestion rows with unified vector icons + Shuffle utility bar.

use aui_nsh::{
    AuiIcon, PromptBarProps, aui_home_reveal, aui_icon_reactive, aui_press,
    motion::{
        HOME_BEAT_COMPOSER_MS, HOME_BEAT_FOOTER_MS, HOME_BEAT_GREETING_MS,
        HOME_BEAT_SUGGESTIONS_MS, PRESS_SCALE_ROW,
    },
    primitives::prompt_bar,
    theme::{RADIUS_CONTROL, READING_COLUMN_MAX_W, use_aui_theme},
};
use nsh_core::prelude::*;

use crate::scenarios::{SUGGESTION_POOL, ScenarioId, match_scenario};

pub fn empty_state(
    offset: Signal<usize>,
    dark: Signal<bool>,
    on_send: std::rc::Rc<dyn Fn(String, ScenarioId)>,
    on_shuffle: std::rc::Rc<dyn Fn()>,
) -> View {
    let theme = use_aui_theme().theme;
    let on_send_bar = on_send.clone();
    let on_send_list = on_send.clone();

    let greeting = aui_home_reveal(
        HOME_BEAT_GREETING_MS,
        text("Hello Shane")
            .text_size(px(26.0))
            .font_weight(FontWeight::NORMAL)
            .style_with(move |s| s.text_color(theme.get().palette().ink_3)),
    );

    let question = aui_home_reveal(
        HOME_BEAT_COMPOSER_MS,
        text("What can I help you with?")
            .text_size(px(26.0))
            .font_weight(FontWeight::NORMAL)
            .style_with(move |s| s.text_color(theme.get().palette().ink)),
    );

    let composer = aui_home_reveal(
        HOME_BEAT_SUGGESTIONS_MS,
        view().w_full().pt(px(22.0)).child(prompt_bar(
            PromptBarProps {
                tall: true,
                placeholder: "Ask anything about your creamery ops…".to_string(),
            },
            dark,
            move |txt| {
                let sc = match_scenario(&txt);
                on_send_bar(txt, sc);
            },
        )),
    );

    let suggestions = aui_home_reveal(
        HOME_BEAT_FOOTER_MS,
        view()
            .w_full()
            .pt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(dynamic(move || {
                let off = offset.get();
                let mut rows = view().flex().flex_col().gap(px(3.0));
                for i in 0..3 {
                    let (sid, label) = SUGGESTION_POOL[(off + i) % SUGGESTION_POOL.len()];
                    let hov = signal(false);
                    let cb = on_send_list.clone();
                    rows = rows.child(aui_press(
                        PRESS_SCALE_ROW,
                        view()
                            .h(px(36.0))
                            .px(px(10.0))
                            .rounded(px(RADIUS_CONTROL))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .cursor(Cursor::Pointer)
                            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                            .on_press(move || cb(label.to_string(), sid))
                            .style_with(move |s| {
                                let p = theme.get().palette();
                                s.bg(if hov.get() {
                                    p.hover
                                } else {
                                    hsla(0.0, 0.0, 0.0, 0.0)
                                })
                            })
                            .child(
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(aui_icon_reactive(sid.icon(), 15.0, move || {
                                        let p = theme.get().palette();
                                        if hov.get() { p.ink } else { p.ink_3 }
                                    }))
                                    .child(
                                        text(label)
                                            .text_size(px(13.5))
                                            .style_with(move |s| {
                                                let p = theme.get().palette();
                                                s.text_color(if hov.get() { p.ink } else { p.ink_2 })
                                            }),
                                    ),
                            )
                            .child(when(
                                move || hov.get(),
                                move || {
                                    aui_icon_reactive(AuiIcon::ArrowRight, 13.0, move || {
                                        theme.get().palette().ink_3
                                    })
                                },
                            )),
                    ));
                }
                rows
            }))
            .child(
                view()
                    .pt(px(10.0))
                    .px(px(6.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(7.0))
                            .child(aui_icon_reactive(AuiIcon::MoreHorizontal, 14.0, move || {
                                theme.get().palette().ink_3
                            }))
                            .child(
                                text("Connect your apps for a better experience")
                                    .text_size(px(12.0))
                                    .style_with(move |s| {
                                        s.text_color(theme.get().palette().ink_3)
                                    }),
                            )
                            .child(aui_icon_reactive(AuiIcon::ArrowRight, 12.0, move || {
                                theme.get().palette().ink_3
                            })),
                    )
                    .child({
                        let hov = signal(false);
                        let shuf = on_shuffle.clone();
                        aui_press(
                            PRESS_SCALE_ROW,
                            view()
                                .h(px(28.0))
                                .px(px(9.0))
                                .rounded(px(RADIUS_CONTROL))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .cursor(Cursor::Pointer)
                                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                                .on_press(move || shuf())
                                .style_with(move |s| {
                                    let p = theme.get().palette();
                                    s.bg(if hov.get() {
                                        p.hover
                                    } else {
                                        hsla(0.0, 0.0, 0.0, 0.0)
                                    })
                                })
                                .child(aui_icon_reactive(AuiIcon::Refresh, 13.0, move || {
                                    let p = theme.get().palette();
                                    if hov.get() { p.ink } else { p.ink_3 }
                                }))
                                .child(
                                    text("Shuffle")
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            let p = theme.get().palette();
                                            s.text_color(if hov.get() { p.ink } else { p.ink_3 })
                                        }),
                                ),
                        )
                    }),
            ),
    );

    view()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .px(px(32.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(
            view()
                .w_full()
                .max_w(px(READING_COLUMN_MAX_W - 60.0))
                .flex()
                .flex_col()
                .child(greeting)
                .child(question)
                .child(composer)
                .child(suggestions),
        )
}
