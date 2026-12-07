//! Dedicated interactive playground pages for all 15 Agentic UI Primitives in `crates/aui-nsh`.

use std::rc::Rc;

use aui_nsh::{
    AgentScreenMode, AgentScreenProps, ApprovalCardProps, ContextCardsProps,
    LoadingStateProps, LoadingVariant, PromptBarProps, SidebarNavCallbacks, SidebarRecentItem,
    StreamingTextProps, TaskRowsProps, TaskRowsVariant, ThinkingStateProps, ThinkingVariant,
    ToolChipsProps, agent_screen, approval_card, aui_card_box, aui_switch, context_cards,
    diff_table, insight_cards, loading_state, prompt_bar, recommendation_card, records_table,
    selection_actions, sidebar_nav, streaming_text, task_rows, thinking_state, tool_chips,
    theme::RADIUS_WINDOW,
};
use nsh_core::prelude::*;

use crate::catalog::{GalleryPage, event_callout, page_intro, segmented_control, specimen_frame};

pub fn primitive_section(
    page: GalleryPage,
    replay_epoch: Signal<u64>,
    dark: Signal<bool>,
) -> View {
    match page {
        GalleryPage::LoadingState => loading_state_page(replay_epoch, dark),
        GalleryPage::ThinkingState => thinking_state_page(replay_epoch, dark),
        GalleryPage::StreamingText => streaming_text_page(replay_epoch, dark),
        GalleryPage::ToolChips => tool_chips_page(replay_epoch, dark),
        GalleryPage::PromptBar => prompt_bar_page(dark),
        GalleryPage::ApprovalCard => approval_card_page(replay_epoch, dark),
        GalleryPage::RecommendationCard => recommendation_card_page(replay_epoch, dark),
        GalleryPage::TaskRows => task_rows_page(replay_epoch, dark),
        GalleryPage::DiffTable => diff_table_page(replay_epoch, dark),
        GalleryPage::SelectionActions => selection_actions_page(replay_epoch, dark),
        GalleryPage::InsightCards => insight_cards_page(replay_epoch, dark),
        GalleryPage::ContextCards => context_cards_page(replay_epoch, dark),
        GalleryPage::AgentScreen => agent_screen_page(replay_epoch, dark),
        GalleryPage::RecordsTable => records_table_page(dark),
        GalleryPage::SidebarNav => sidebar_nav_page(dark),
        _ => view(),
    }
}

fn loading_state_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let variant = signal(LoadingVariant::Drive);
    let show_elapsed = signal(true);

    let controls = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(segmented_control(
            &[
                ("Drive", LoadingVariant::Drive),
                ("Dots", LoadingVariant::Dots),
                ("Orbit", LoadingVariant::Orbit),
                ("Surfer", LoadingVariant::Surfer),
            ],
            variant,
            dark,
        ))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text("Elapsed")
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
                .child(aui_switch(show_elapsed, dark)),
        );

    let live = dynamic(move || {
        let _ep = replay_epoch.get();
        let v = variant.get();
        let label = match v {
            LoadingVariant::Drive => "Thinking",
            LoadingVariant::Dots => "Scanning suppliers",
            LoadingVariant::Orbit => "Synthesizing brief",
            LoadingVariant::Surfer => "Running long batch…",
        };
        loading_state(
            LoadingStateProps {
                variant: v,
                label: label.to_string(),
                show_elapsed: show_elapsed.get(),
            },
            dark,
        )
    });

    let all_four = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(28.0))
        .child(loading_state(
            LoadingStateProps {
                variant: LoadingVariant::Drive,
                label: "Drive".to_string(),
                show_elapsed: false,
            },
            dark,
        ))
        .child(loading_state(
            LoadingStateProps {
                variant: LoadingVariant::Dots,
                label: "Dots".to_string(),
                show_elapsed: false,
            },
            dark,
        ))
        .child(loading_state(
            LoadingStateProps {
                variant: LoadingVariant::Orbit,
                label: "Orbit".to_string(),
                show_elapsed: false,
            },
            dark,
        ));

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::LoadingState, dark))
        .child(specimen_frame(
            "Interactive Playground",
            "Switch between the 3 pixel-matrix wavefronts and the Canvas Subway Surfers mini-scene",
            Some(controls.into_element()),
            live,
            dark,
        ))
        .child(specimen_frame(
            "Side-by-Side Pixel Matrices",
            "Drive, Dots, and Orbit wavefront rhythms running simultaneously",
            None,
            all_four,
            dark,
        ))
}

fn thinking_state_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let variant = signal(ThinkingVariant::Steps);
    let auto_collapse = signal(false);
    let status = signal("Running trace…".to_string());

    let controls = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(segmented_control(
            &[
                ("Steps", ThinkingVariant::Steps),
                ("Reasoning", ThinkingVariant::Reasoning),
                ("Search", ThinkingVariant::Search),
                ("Coding", ThinkingVariant::Coding),
            ],
            variant,
            dark,
        ))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text("Auto-collapse")
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
                .child(aui_switch(auto_collapse, dark)),
        );

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        let v = variant.get();
        let ac = auto_collapse.get();
        thinking_state(
            ThinkingStateProps {
                variant: v,
                auto_collapse: ac,
                ..ThinkingStateProps::default()
            },
            dark,
            Some(Box::new(move || {
                status.set(format!("on_settled() fired for {v:?}"));
            })),
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::ThinkingState, dark))
        .child(event_callout("Lifecycle:", status, dark))
        .child(specimen_frame(
            "Staged Reasoning Trace",
            "Switch variants or hit Replay in the header to re-run step-by-step choreography",
            Some(controls.into_element()),
            body,
            dark,
        ))
}

fn streaming_text_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let last_fu = signal("Click a follow-up chip or expand 10 sources…".to_string());

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        streaming_text(
            StreamingTextProps::default(),
            dark,
            Some(Box::new(move |prompt: String| {
                last_fu.set(format!("on_follow_up(\"{prompt}\")"));
            })),
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::StreamingText, dark))
        .child(event_callout("Callback:", last_fu, dark))
        .child(specimen_frame(
            "Live Word-by-Word Prose Stream",
            "Includes inline citation pill, Copy/Regenerate/Vote actions, collapsible 10 sources drawer, and follow-up chips",
            None,
            body,
            dark,
        ))
}

fn tool_chips_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        tool_chips(ToolChipsProps::default(), dark)
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::ToolChips, dark))
        .child(specimen_frame(
            "Stepped Tool Calls & HoverCard Diffs",
            "Click any row to spring-expand its trace; hover a diff filename chip to summon the native floating diff HoverCard",
            None,
            body,
            dark,
        ))
}

fn prompt_bar_page(dark: Signal<bool>) -> View {
    let tall = signal(true);
    let last_prompt = signal("Type a prompt or open +, /, or model menus…".to_string());

    let controls = segmented_control(&[("Compact", false), ("Tall Hero", true)], tall, dark);

    let body = dynamic(move || {
        let is_tall = tall.get();
        prompt_bar(
            PromptBarProps {
                tall: is_tall,
                placeholder: if is_tall {
                    "Ask anything about your creamery ops…".to_string()
                } else {
                    "Reply or use / commands…".to_string()
                },
            },
            dark,
            move |submitted: String| {
                last_prompt.set(format!("on_send(\"{submitted}\")"));
            },
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::PromptBar, dark))
        .child(event_callout("Submitted:", last_prompt, dark))
        .child(specimen_frame(
            "Agent Prompt Composer",
            "Try the +, /, and Vanilla 1 native Popover menus or toggle voice input for the live Equalizer",
            Some(controls.into_element()),
            body,
            dark,
        ))
}

fn approval_card_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let payload_log = signal("Answer all 3 questions to observe on_submitted payload…".to_string());

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        approval_card(
            ApprovalCardProps::default(),
            dark,
            Some(Box::new(move |answers| {
                let mut parts: Vec<String> = answers
                    .iter()
                    .map(|(q, picks)| format!("Q{}={picks:?}", q + 1))
                    .collect();
                parts.sort();
                payload_log.set(format!("Approved -> {}", parts.join(", ")));
            })),
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::ApprovalCard, dark))
        .child(event_callout("Decision:", payload_log, dark))
        .child(specimen_frame(
            "Multi-Question Agent Approval",
            "Radio questions auto-advance with a spring slide & rolling odometer counter; step 2 supports multi-select checkboxes",
            None,
            body,
            dark,
        ))
}

fn recommendation_card_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        recommendation_card(dark)
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::RecommendationCard, dark))
        .child(specimen_frame(
            "Actionable Agent Proposal",
            "Inspect Alternatives inline or resolve via Accept / Decline",
            None,
            body,
            dark,
        ))
}

fn task_rows_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let variant = signal(TaskRowsVariant::Capsules);
    let controls = segmented_control(
        &[
            ("Capsules", TaskRowsVariant::Capsules),
            ("List", TaskRowsVariant::List),
        ],
        variant,
        dark,
    );

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        task_rows(
            TaskRowsProps {
                variant: variant.get(),
                ..TaskRowsProps::default()
            },
            dark,
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::TaskRows, dark))
        .child(specimen_frame(
            "Execution Task Rows",
            "Click any row to morph capsule corner radius (22px ↔ 14px) and expand execution details",
            Some(controls.into_element()),
            body,
            dark,
        ))
}

fn diff_table_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        diff_table(dark)
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::DiffTable, dark))
        .child(specimen_frame(
            "Proposed Batch Edits Review",
            "Toggle individual rows to update the Apply N changes action live",
            None,
            body,
            dark,
        ))
}

fn selection_actions_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        selection_actions(dark)
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::SelectionActions, dark))
        .child(specimen_frame(
            "Inline Text Selection Rewrite",
            "Pick Improve, Shorter, Longer, Formal, or Casual to preview the inline red/green diff, then Keep or Discard",
            None,
            body,
            dark,
        ))
}

fn insight_cards_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let last_fu = signal("Navigate pages or click a follow-up prompt…".to_string());

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        insight_cards(
            dark,
            Some(Box::new(move |prompt: String| {
                last_fu.set(format!("on_follow_up(\"{prompt}\")"));
            })),
        )
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::InsightCards, dark))
        .child(event_callout("Callback:", last_fu, dark))
        .child(specimen_frame(
            "3-Page Analytical Insight Deck",
            "Includes a native Canvas dual-series chart on page 1, highlights on page 2, and next steps on page 3",
            None,
            body,
            dark,
        ))
}

fn context_cards_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        context_cards(ContextCardsProps::default(), dark)
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::ContextCards, dark))
        .child(specimen_frame(
            "Retrieved Knowledge Chunks",
            "Hit Replay to watch the staggered chunk fade-up followed by the 700ms delayed source chip pop-in",
            None,
            body,
            dark,
        ))
}

fn agent_screen_page(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let mode = signal(AgentScreenMode::Working);
    let controls = segmented_control(
        &[
            ("Working", AgentScreenMode::Working),
            ("Loading → Working", AgentScreenMode::Loading),
        ],
        mode,
        dark,
    );

    let body = dynamic(move || {
        let _ep = replay_epoch.get();
        let m = mode.get();
        view().max_w(px(420.0)).child(agent_screen(
            AgentScreenProps {
                initial_mode: m,
                auto_ready_ms: if m == AgentScreenMode::Loading {
                    Some(2200)
                } else {
                    None
                },
                ..AgentScreenProps::default()
            },
            dark,
        ))
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::AgentScreen, dark))
        .child(specimen_frame(
            "Live Agent Browser Viewport",
            "Hover the viewport to reveal Open (fullscreen backdrop-blur modal) or press Teach a task to toggle REC",
            Some(controls.into_element()),
            body,
            dark,
        ))
}

fn records_table_page(dark: Signal<bool>) -> View {
    let view_filter = signal(None::<String>);
    let last_prop = signal("Sort columns, switch views, or click + New property…".to_string());

    let controls = segmented_control(
        &[
            ("All (60)", None),
            ("Gelato", Some("Gelato")),
            ("Wholesale", Some("Wholesale")),
            ("Dairy-free", Some("Dairy-free")),
        ],
        {
            // Bridge &'static str option to Signal<Option<String>>
            let sel = signal(None::<&'static str>);
            effect(move || {
                view_filter.set(sel.get().map(str::to_string));
            });
            sel
        },
        dark,
    );

    let table = records_table(
        view_filter,
        dark,
        Some(Box::new(move |prop_name: String| {
            last_prop.set(format!("on_open_property(\"{prop_name}\")"));
        })),
    );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(page_intro(GalleryPage::RecordsTable, dark))
        .child(event_callout("Table action:", last_prop, dark))
        .child(specimen_frame(
            "60-Supplier Records Table",
            "Try sorting any column header, filtering by view, or clicking + New property -> Run to synthesize AI Competitors",
            Some(controls.into_element()),
            view().w_full().h(px(520.0)).flex().flex_col().child(table),
            dark,
        ))
}

fn sidebar_nav_page(dark: Signal<bool>) -> View {
    let _aui_pal = aui_nsh::aui_palette_handle(dark);
    let collapsed = signal(false);
    let active_title = signal(Some("Supplier records".to_string()));
    let last_action = signal("Interact with the framed SidebarNav specimen below…".to_string());

    let recents = vec![
        SidebarRecentItem {
            id: "appeal".to_string(),
            label: "Parking ticket appeal".to_string(),
        },
        SidebarRecentItem {
            id: "suppliers".to_string(),
            label: "Supplier records".to_string(),
        },
        SidebarRecentItem {
            id: "todos".to_string(),
            label: "Urgent to-dos this morning".to_string(),
        },
        SidebarRecentItem {
            id: "workload".to_string(),
            label: "Workload summary".to_string(),
        },
    ];

    let controls = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text("Collapsed rail")
                .text_size(px(11.5))
                .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
        )
        .child(aui_switch(collapsed, dark));

    let framed_shell = aui_card_box(dark)
        .w_full()
        .h(px(500.0))
        .rounded(px(RADIUS_WINDOW))
        .overflow_hidden()
        .flex()
        .flex_row()
        .style_with(move |s| s.bg(_aui_pal.get().canvas))
        .child(sidebar_nav(
            collapsed,
            active_title,
            recents,
            dark,
            SidebarNavCallbacks {
                on_new_chat: Rc::new(move || {
                    active_title.set(None);
                    last_action.set("on_new_chat()".to_string());
                }),
                on_select_recent: Rc::new(move |id, label| {
                    active_title.set(Some(label.clone()));
                    last_action.set(format!("on_select_recent(\"{id}\", \"{label}\")"));
                }),
                on_open_suppliers: Rc::new(move || {
                    active_title.set(Some("Supplier records".to_string()));
                    last_action.set("on_open_suppliers()".to_string());
                }),
                on_open_use_modal: Rc::new(move || {
                    last_action.set("on_open_use_modal()".to_string());
                }),
            },
        ))
        .child(
            view()
                .flex_1()
                .h_full()
                .p(px(10.0))
                .pl(px(0.0))
                .flex()
                .child(
                    aui_card_box(dark)
                        .flex_1()
                        .h_full()
                        .rounded(px(RADIUS_WINDOW))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .child(
                            text("Embedded App Content Area")
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(dynamic(move || {
                            let active = active_title
                                .get()
                                .unwrap_or_else(|| "New chat".to_string());
                            text(format!("Active thread: {active}"))
                                .text_size(px(12.5))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                })
                        })),
                ),
        );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(page_intro(GalleryPage::SidebarNav, dark))
        .child(event_callout("Sidebar event:", last_action, dark))
        .child(specimen_frame(
            "Framed SidebarNav Specimen",
            "Click the collapse button, open the Ice Cream workspace popover, filter recents, or switch themes",
            Some(controls.into_element()),
            framed_shell,
            dark,
        ))
}
