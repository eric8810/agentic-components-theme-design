//! `PromptBar` — Adaptive Hero/Compact agent composer with native `aui_popover` menus
//! for `+` / `@` Sources (Figma, Slack, Gmail with Connect toggle, attachments),
//! `/` Slash commands, Model picker (`Sprinkles 5`, `Vanilla 1`, `Freezer Burn 0.4`),
//! live Dictation `aui_equalizer`, and tactile Send pill.

use nsh_core::{element::input, prelude::*};

use crate::{
    atoms::{aui_equalizer, aui_glide_menu},
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Debug)]
pub struct PromptBarProps {
    pub tall: bool,
    pub placeholder: String,
}

impl Default for PromptBarProps {
    fn default() -> Self {
        Self {
            tall: false,
            placeholder: "Write a message…".to_string(),
        }
    }
}

struct SourceItem {
    name: &'static str,
    desc: &'static str,
    icon: AuiIcon,
    attach: bool,
    connect: bool,
}

const SOURCES: &[SourceItem] = &[
    SourceItem {
        name: "Add photos & files",
        desc: "Upload from your computer",
        icon: AuiIcon::Paperclip,
        attach: true,
        connect: false,
    },
    SourceItem {
        name: "Scoop Data",
        desc: "Sales & churn metrics",
        icon: AuiIcon::ChartBar,
        attach: false,
        connect: false,
    },
    SourceItem {
        name: "Flavor records",
        desc: "60 makers, tags, links",
        icon: AuiIcon::Layers,
        attach: false,
        connect: false,
    },
    SourceItem {
        name: "Web search",
        desc: "Real-time news and info",
        icon: AuiIcon::Globe,
        attach: false,
        connect: false,
    },
    SourceItem {
        name: "Figma",
        desc: "Design-to-code workflows",
        icon: AuiIcon::BrandFigma,
        attach: false,
        connect: false,
    },
    SourceItem {
        name: "Slack",
        desc: "Read and manage Slack",
        icon: AuiIcon::BrandSlack,
        attach: false,
        connect: false,
    },
    SourceItem {
        name: "Gmail",
        desc: "Read and manage Gmail",
        icon: AuiIcon::BrandGmail,
        attach: false,
        connect: true,
    },
];

const COMMANDS: &[(&str, &str)] = &[
    ("/compare", "Flavor vs. last summer"),
    ("/churn-plan", "Draft a churn schedule"),
    ("/restock", "Build a reorder list"),
    ("/draft-email", "Write a supplier email"),
    ("/summarize", "Digest the thread so far"),
];

const MODELS: &[(&str, &str)] = &[
    ("Sprinkles 5", "Flagship"),
    ("Vanilla 1", "Basic"),
    ("Freezer Burn 0.4", "Stale"),
];

const DEMO_FILES: &[&str] = &["flavor-chart.png", "summer-menu.pdf", "pos-export.csv"];
const DICTATION_TEXT: &str = "Compare pistachio weekends to last summer";

/// Render `PromptBar` with native popovers, dictation equalizer, attachment chips, and submit callback.
pub fn prompt_bar(
    props: PromptBarProps,
    dark: Signal<bool>,
    on_send: impl Fn(String) + 'static,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let input_ref = element_ref();
    let draft = signal(String::new());
    let composer_focused = signal(false);
    let plus_open = signal(false);
    let slash_open = signal(false);
    let slash_hov = signal(Some(0usize));
    let model_open = signal(false);
    let model_idx = signal(1usize); // Vanilla 1 default
    let model_hov = signal(Some(1usize));
    let attachments: Signal<Vec<String>> = signal(Vec::new());
    let gmail_connected = signal(false);
    let listening = signal(false);
    let file_cursor = signal(0usize);
    let listen_timer = stored(None::<Spawned<()>>);
    let send_cb = stored(Box::new(on_send) as Box<dyn Fn(String) + 'static>);

    // Keyboard flows (`↑`/`↓` + `Enter`) for Slash Command and Model Picker popovers
    on_key("down", move |_| {
        if slash_open.get_untracked() {
            let n = COMMANDS.len();
            let next = slash_hov.get_untracked().map(|i| (i + 1) % n).unwrap_or(0);
            slash_hov.set(Some(next));
        } else if model_open.get_untracked() {
            let n = MODELS.len();
            let next = model_hov.get_untracked().map(|i| (i + 1) % n).unwrap_or(0);
            model_hov.set(Some(next));
        }
    });
    on_key("up", move |_| {
        if slash_open.get_untracked() {
            let n = COMMANDS.len();
            let next = slash_hov
                .get_untracked()
                .map(|i| if i == 0 { n - 1 } else { i - 1 })
                .unwrap_or(n - 1);
            slash_hov.set(Some(next));
        } else if model_open.get_untracked() {
            let n = MODELS.len();
            let next = model_hov
                .get_untracked()
                .map(|i| if i == 0 { n - 1 } else { i - 1 })
                .unwrap_or(n - 1);
            model_hov.set(Some(next));
        }
    });
    let commit_active_menu = move || -> bool {
        if slash_open.get_untracked() {
            let idx = slash_hov.get_untracked().unwrap_or(0).min(COMMANDS.len() - 1);
            draft.set(format!("{} ", COMMANDS[idx].0));
            slash_open.set(false);
            let _ = aui_after(16, move || input_ref.focus());
            return true;
        }
        if model_open.get_untracked() {
            let idx = model_hov
                .get_untracked()
                .unwrap_or(model_idx.get_untracked())
                .min(MODELS.len() - 1);
            model_idx.set(idx);
            model_open.set(false);
            return true;
        }
        false
    };
    on_key("enter", move |_| {
        let _ = commit_active_menu();
    });

    let can_send = move || !draft.get().trim().is_empty() || !attachments.get().is_empty();

    let fire_send = move || {
        let txt = draft.get_untracked().trim().to_string();
        let files = attachments.get_untracked();
        if txt.is_empty() && files.is_empty() {
            return;
        }
        let payload = if !txt.is_empty() {
            txt
        } else {
            format!("Analyze {}", files.join(", "))
        };
        draft.set(String::new());
        attachments.set(Vec::new());
        plus_open.set(false);
        slash_open.set(false);
        model_open.set(false);
        send_cb.with(|f| f(payload));
    };

    // '+' Sources Popover
    let plus_trigger = aui_press(
        PRESS_SCALE_ICON,
        view()
            .w(px(28.0))
            .h(px(28.0))
            .rounded(px(RADIUS_CONTROL))
            .flex()
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .on_press(move || {
                let next = !plus_open.get_untracked();
                model_open.set(false);
                slash_open.set(false);
                plus_open.set(next);
            })
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if plus_open.get() {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(aui_icon_reactive(AuiIcon::Plus, 15.0, move || {
                let p = _aui_pal.get();
                if plus_open.get() { p.ink } else { p.ink_3 }
            })),
    );

    let plus_popover = aui_popover(
        plus_open,
        Placement::Top,
        Align::Start,
        8.0,
        plus_trigger,
        move || {
            let hov_idx = signal(None::<usize>);
            let rows: Vec<AnyElement> = SOURCES
                .iter()
                .map(|item| {
                    let name = item.name;
                    let desc = item.desc;
                    let icon = item.icon;
                    let is_attach = item.attach;
                    let is_connect = item.connect;
                    view()
                        .h(px(44.0))
                        .w_full()
                        .px(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .cursor(Cursor::Pointer)
                        .on_press(move || {
                            if is_attach {
                                let idx = file_cursor.get_untracked();
                                let fname = DEMO_FILES[idx % DEMO_FILES.len()].to_string();
                                file_cursor.set(idx + 1);
                                let mut list = attachments.get_untracked();
                                if !list.contains(&fname) {
                                    list.push(fname);
                                    attachments.set(list);
                                }
                                plus_open.set(false);
                            } else if is_connect {
                                gmail_connected.set(!gmail_connected.get_untracked());
                            } else {
                                let cur = draft.get_untracked();
                                let sep = if cur.is_empty() || cur.ends_with(' ') {
                                    ""
                                } else {
                                    " "
                                };
                                draft.set(format!("{}{}@{} ", cur, sep, name));
                                plus_open.set(false);
                            }
                        })
                        .child(
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(9.0))
                                .child(aui_icon_reactive(icon, 15.0, move || {
                                    _aui_pal.get().ink_2
                                }))
                                .child(
                                    view()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            text(name)
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .style_with(move |s| {
                                                    s.text_color(
                                                        _aui_pal.get().ink,
                                                    )
                                                }),
                                        )
                                        .child(
                                            text(desc)
                                                .text_size(px(11.0))
                                                .style_with(move |s| {
                                                    s.text_color(
                                                        _aui_pal.get().ink_3,
                                                    )
                                                }),
                                        ),
                                ),
                        )
                        .child(when(
                            move || is_connect,
                            move || {
                                view()
                                    .h(px(22.0))
                                    .px(px(8.0))
                                    .rounded(px(RADIUS_PILL))
                                    .border_1()
                                    .transition_colors()
                                    .duration(DUR_FAST_MS)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        if gmail_connected.get() {
                                            s.bg(p.success_tint).border_color(p.success)
                                        } else {
                                            s.bg(p.surface).border_color(p.btn_ring)
                                        }
                                    })
                                    .child(
                                        text(move || {
                                            if gmail_connected.get() {
                                                "Connected".to_string()
                                            } else {
                                                "Connect".to_string()
                                            }
                                        })
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            let p = _aui_pal.get();
                                            s.text_color(if gmail_connected.get() {
                                                p.success
                                            } else {
                                                p.ink
                                            })
                                        }),
                                    )
                            },
                        ))
                        .into_element()
                })
                .collect();

            aui_popover_box(dark)
                .w(px(270.0))
                .p(px(5.0))
                .child(aui_glide_menu(44.0, 2.0, dark, rows, hov_idx))
                .into_element()
        },
    );

    // '/' Slash Commands Popover
    let slash_trigger = aui_press(
        PRESS_SCALE_ICON,
        view()
            .h(px(26.0))
            .px(px(7.0))
            .rounded(px(RADIUS_CHIP))
            .flex()
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .on_press(move || {
                let next = !slash_open.get_untracked();
                plus_open.set(false);
                model_open.set(false);
                if next {
                    slash_hov.set(Some(0));
                }
                slash_open.set(next);
            })
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if slash_open.get() {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(
                text("/")
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.text_color(if slash_open.get() { p.ink } else { p.ink_3 })
                    }),
            ),
    );

    let slash_popover = aui_popover(
        slash_open,
        Placement::Top,
        Align::Start,
        8.0,
        slash_trigger,
        move || {
            let rows: Vec<AnyElement> = COMMANDS
                .iter()
                .map(|&(cmd, desc)| {
                    view()
                        .h(px(30.0))
                        .w_full()
                        .px(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor(Cursor::Pointer)
                        .on_press(move || {
                            draft.set(format!("{} ", cmd));
                            slash_open.set(false);
                            let _ = aui_after(16, move || input_ref.focus());
                        })
                        .child(
                            text(cmd)
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(
                            text(desc)
                                .text_size(px(11.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_3)
                                }),
                        )
                        .into_element()
                })
                .collect();
            aui_popover_box(dark)
                .w(px(240.0))
                .p(px(5.0))
                .child(aui_glide_menu(30.0, 2.0, dark, rows, slash_hov))
                .into_element()
        },
    );

    // Model Picker Popover
    let model_trigger = aui_press(
        PRESS_SCALE,
        view()
            .h(px(26.0))
            .px(px(8.0))
            .rounded(px(RADIUS_CHIP))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .cursor(Cursor::Pointer)
            .on_press(move || {
                let next = !model_open.get_untracked();
                plus_open.set(false);
                slash_open.set(false);
                if next {
                    model_hov.set(Some(model_idx.get_untracked()));
                }
                model_open.set(next);
            })
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if model_open.get() {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(
                text(move || MODELS[model_idx.get()].0.to_string())
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
            )
            .child(aui_chevron_animated(
                AuiIcon::ChevronDown,
                11.0,
                move || model_open.get(),
                180.0,
                move || _aui_pal.get().ink_3,
            )),
    );

    let model_popover = aui_popover(
        model_open,
        Placement::Top,
        Align::Start,
        8.0,
        model_trigger,
        move || {
            let rows: Vec<AnyElement> = MODELS
                .iter()
                .enumerate()
                .map(|(idx, &(name, tag))| {
                    view()
                        .h(px(30.0))
                        .w_full()
                        .px(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor(Cursor::Pointer)
                        .on_press(move || {
                            model_idx.set(idx);
                            model_open.set(false);
                        })
                        .child(
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    text(name)
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink)
                                        }),
                                )
                                .child(
                                    text(tag)
                                        .text_size(px(11.0))
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink_3)
                                        }),
                                ),
                        )
                        .child(when(
                            move || model_idx.get() == idx,
                            move || {
                                aui_pop_in(
                                    0.0,
                                    aui_icon_reactive(AuiIcon::Check, 13.0, move || {
                                        _aui_pal.get().ink
                                    }),
                                )
                            },
                        ))
                        .into_element()
                })
                .collect();
            aui_popover_box(dark)
                .w(px(206.0))
                .p(px(5.0))
                .child(aui_glide_menu(30.0, 2.0, dark, rows, model_hov))
                .into_element()
        },
    );

    // Dictation mic / equalizer button
    let mic_btn = aui_press(
        PRESS_SCALE_ICON,
        view()
            .h(px(28.0))
            .min_w(px(28.0))
            .px(px(6.0))
            .rounded(px(RADIUS_CONTROL))
            .flex()
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(DUR_FAST_MS)
            .on_press(move || {
                let next = !listening.get_untracked();
                listening.set(next);
                if let Some(t) = listen_timer.replace(None) {
                    t.cancel();
                }
                if next {
                    let task = aui_after(1600, move || {
                        let cur = draft.get_untracked();
                        let updated = if cur.trim().is_empty() {
                            DICTATION_TEXT.to_string()
                        } else {
                            format!("{} {}", cur.trim_end(), DICTATION_TEXT)
                        };
                        draft.set(updated);
                        listening.set(false);
                    });
                    listen_timer.replace(task);
                }
            })
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if listening.get() {
                    p.accent_tint
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(when(
                move || listening.get(),
                move || {
                    aui_pop_in(
                        0.0,
                        aui_equalizer(move || _aui_pal.get().accent),
                    )
                },
            ))
            .child(when(
                move || !listening.get(),
                move || {
                    aui_icon_reactive(AuiIcon::Mic, 14.5, move || {
                        _aui_pal.get().ink_3
                    })
                },
            )),
    );

    // Send arrow circle button
    let send_btn = aui_press(
        PRESS_SCALE_ICON,
        view()
            .w(px(28.0))
            .h(px(28.0))
            .rounded(px(RADIUS_PILL))
            .flex()
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(DUR_FAST_MS)
            .on_press(move || fire_send())
            .style_with(move |s| {
                let p = _aui_pal.get();
                if can_send() {
                    s.bg(p.ink).shadow(AuiPalette::shadow_filled_highlight())
                } else {
                    s.bg(p.hover_strong)
                }
            })
            .child(aui_icon_reactive(AuiIcon::ArrowUp, 14.5, move || {
                let p = _aui_pal.get();
                if can_send() { p.on_primary } else { p.ink_3 }
            })),
    );

    // Attachment chips strip
    let attachments_bar = when(
        move || !attachments.get().is_empty(),
        move || {
            dynamic(move || {
                let files = attachments.get();
                let mut row = view()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0));
                for fname in files {
                    let f_label = fname.clone();
                    let f_rem = fname.clone();
                    row = row.child(aui_pop_in(
                        0.0,
                        view()
                            .h(px(24.0))
                            .px(px(8.0))
                            .rounded(px(RADIUS_CHIP))
                            .border_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(aui_icon_reactive(AuiIcon::FileText, 12.0, move || {
                                _aui_pal.get().ink_3
                            }))
                            .child(
                                text(f_label)
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_2)
                                    }),
                            )
                            .child(
                                view()
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor(Cursor::Pointer)
                                    .on_press(move || {
                                        let mut cur = attachments.get_untracked();
                                        cur.retain(|x| x != &f_rem);
                                        attachments.set(cur);
                                    })
                                    .child(aui_icon_reactive(AuiIcon::Close, 10.0, move || {
                                        _aui_pal.get().ink_3
                                    })),
                            ),
                    ));
                }
                row
            })
        },
    );

    let radius = if props.tall {
        RADIUS_COMPOSER_TALL
    } else {
        RADIUS_WINDOW
    };
    let input_h = if props.tall { 62.0 } else { 32.0 };
    let placeholder = props.placeholder.clone();

    view()
        .w_full()
        .rounded(px(radius))
        .border_1()
        .flex()
        .flex_col()
        .transition_colors()
        .duration(DUR_FAST_MS)
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.surface)
                .border_color(if composer_focused.get() {
                    p.accent
                } else {
                    p.card_ring
                })
                .shadow(p.shadow_card())
        })
        .child(attachments_bar)
        .child(
            view()
                .px(px(14.0))
                .pt(px(if props.tall { 12.0 } else { 8.0 }))
                .pb(px(4.0))
                .child(
                    input()
                        .element_ref(&input_ref)
                        .w_full()
                        .h(px(input_h))
                        .multiline(props.tall)
                        .text_size(px(if props.tall { 14.0 } else { 13.5 }))
                        .placeholder(placeholder)
                        .value(move || draft.get())
                        .on_focus(move || composer_focused.set(true))
                        .on_blur(move || composer_focused.set(false))
                        .on_change(move |val: &str| {
                            draft.set(val.to_string());
                            if val == "/" {
                                slash_hov.set(Some(0));
                                slash_open.set(true);
                            } else if slash_open.get_untracked() && !val.starts_with('/') {
                                slash_open.set(false);
                            }
                        })
                        .on_submit(move |_: &str| {
                            if !commit_active_menu() {
                                fire_send();
                            }
                        })
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(hsla(0.0, 0.0, 0.0, 0.0)).text_color(p.ink)
                        }),
                ),
        )
        .child(
            view()
                .px(px(10.0))
                .pb(px(8.0))
                .pt(px(2.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(plus_popover)
                        .child(slash_popover)
                        .child(model_popover),
                )
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(mic_btn)
                        .child(send_btn),
                ),
        )
}
