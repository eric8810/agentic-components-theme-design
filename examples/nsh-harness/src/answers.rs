//! All 12 Agent Scenario Answer Storyboards matching `AssistantResponse.vue` + `ReplyBlock.vue` 1:1.
//!
//! Every scenario follows authentic staged Agent choreography:
//! 1. Initial `LoadingState` thinking beat (`scenario.beat_ms()`)
//! 2. Word-by-word streaming prose (`stream_line`, `streaming_text_with_done`, or `AuiMarkdown::stream_words`)
//!    with blinking inline caret
//! 3. Structured cards (`RecommendationCard`, `ApprovalCard`, `ToolChips`, `DiffTable`,
//!    `SelectionActions`, `InsightCards`, `AuiPermissionCard`, `AuiCodeDiffEditor`) reveal via
//!    `aui_fade_up` ONLY AFTER the preceding prose/stage completes — never slapped on at `t=0`.

use aui_nsh::{
    AuiCodeDiffEditor, AuiCodeDiffLine, AuiCodeHunk, AuiMarkdown, AuiPermissionCard,
    AuiPermissionDecision, AuiRiskLevel, AuiTermLine, AuiTermStatus, AuiTerminalStream,
    aui_code_block, aui_fade_up,
    motion::{
        AuiClock, DUR_CARET_BLINK_MS, STREAM_LINE_MS, aui_after, provide_aui_clock, slice_words,
        use_aui_clock, use_stream_words,
    },
    primitives::{
        ApprovalCardProps, LoadingStateProps, LoadingVariant, StreamingTextProps, ThinkingRow,
        ThinkingStateProps, ThinkingVariant, ToolChipsProps, approval_card, diff_table,
        insight_cards, loading_state, recommendation_card, selection_actions,
        streaming_text_with_done, thinking_state, tool_chips_with_done,
    },
    theme::use_aui_theme,
    use_aui_toast,
};
use nsh_core::prelude::*;

use crate::scenarios::ScenarioId;

/// Word-by-word streaming lead/answer line (`StreamLine.vue` 1:1) with blinking streaming caret.
pub fn stream_line(
    copy: &'static str,
    secondary_tone: bool,
    on_done: Option<Box<dyn Fn() + 'static>>,
) -> View {
    let theme = use_aui_theme().theme;
    let clock = use_aui_clock();
    let (words, done) = use_stream_words(copy.to_string(), 0, STREAM_LINE_MS);
    let fired = stored(false);
    let cb = stored(on_done);
    effect(move || {
        if done.get() && !fired.replace(true) {
            cb.with(|f| {
                if let Some(func) = f {
                    func();
                }
            });
        }
    });

    let mut caret = view()
        .w(px(2.0))
        .h(px(14.0))
        .rounded(px(1.0))
        .style_with(move |s| {
            let p = theme.get().palette();
            s.bg(if secondary_tone { p.ink_3 } else { p.ink })
        });
    if !clock.is_instant() && !reduce_motion() {
        caret = caret.animation(
            KeyframeAnimation::new(Keyframes::Pulse).duration(DUR_CARET_BLINK_MS),
        );
    }

    view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .child(
            text(move || slice_words(copy, words.get()))
                .text_size(px(13.5))
                .style_with(move |s| {
                    let p = theme.get().palette();
                    s.text_color(if secondary_tone { p.ink_2 } else { p.ink })
                }),
        )
        .child(when(move || !done.get(), move || caret.clone()))
}

/// Authentic `ReplyBlock.vue` 1:1 gate: streams `intro` word-by-word first, and ONLY mounts
/// the structured card with `aui_fade_up` once `intro` finishes streaming!
fn reply_block<F, E>(intro: &'static str, artifact: F) -> View
where
    F: Fn() -> E + 'static,
    E: IntoElement,
{
    let clock = use_aui_clock();
    let ready = signal(clock.is_instant());
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(stream_line(
            intro,
            true,
            Some(Box::new(move || ready.set(true))),
        ))
        .child(when(
            move || ready.get(),
            move || aui_fade_up(0.0, artifact()),
        ))
}

/// Settled historical assistant turn wrapped in an isolated `Region::Dynamic` owner scope
/// with `AuiClock::instant()` so earlier turns do not replay their entrance choreography when
/// the user sends a follow-up message in the same thread.
pub fn settled_assistant_response(
    scenario: ScenarioId,
    dark: Signal<bool>,
    on_follow_up: std::rc::Rc<dyn Fn(String)>,
) -> AnyElement {
    dynamic(move || {
        provide_aui_clock(AuiClock::instant());
        assistant_response(scenario, dark, on_follow_up.clone())
    })
}

/// Top-level assistant message turn with authentic initial thinking beat (`LoadingState`)
/// before revealing the scenario's staged answer choreography.
pub fn assistant_response(
    scenario: ScenarioId,
    dark: Signal<bool>,
    on_follow_up: std::rc::Rc<dyn Fn(String)>,
) -> View {
    let clock = use_aui_clock();
    let answered = signal(clock.is_instant());
    if !clock.is_instant() {
        let _ = aui_after(scenario.beat_ms(), move || answered.set(true));
    }

    view()
        .w_full()
        .flex()
        .flex_col()
        .child(when(
            move || !answered.get(),
            move || {
                if scenario == ScenarioId::Surfer {
                    loading_state(
                        LoadingStateProps {
                            variant: LoadingVariant::Surfer,
                            label: "Auditing launch plan (Subway Surfers active)".to_string(),
                            show_elapsed: true,
                        },
                        dark,
                    )
                } else {
                    loading_state(
                        LoadingStateProps {
                            variant: LoadingVariant::Dots,
                            label: "Thinking".to_string(),
                            show_elapsed: false,
                        },
                        dark,
                    )
                }
            },
        ))
        .child(when(
            move || answered.get(),
            move || {
                let fu = on_follow_up.clone();
                aui_fade_up(0.0, render_scenario_answer(scenario, dark, fu))
            },
        ))
}

fn render_scenario_answer(
    scenario: ScenarioId,
    dark: Signal<bool>,
    on_follow_up: std::rc::Rc<dyn Fn(String)>,
) -> View {
    match scenario {
        ScenarioId::Appeal => parking_appeal_answer(dark),
        ScenarioId::Todos => reply_block(
            "Three things are time-sensitive. I put the checklist in the side panel, ordered by how soon they'll bite — and there's one call worth making first.",
            move || recommendation_card(dark),
        ),
        ScenarioId::Workload => workload_answer(dark, on_follow_up),
        ScenarioId::Offboarding => offboarding_answer(dark),
        ScenarioId::FindTicket => find_ticket_answer(dark),
        ScenarioId::Suppliers => stream_line(
            "The grid's on the left. Ask me to filter, enrich, or add a column — I'll update the table live and show my work here.",
            true,
            None,
        ),
        ScenarioId::Restock => restock_answer(dark),
        ScenarioId::Edits => reply_block(
            "I staged the changes as a reviewable draft — nothing is applied yet. Sweep through and approve what looks right.",
            move || diff_table(dark),
        ),
        ScenarioId::Rewrite => reply_block(
            "Select any passage and hand it to me. I highlighted a line below — pick an action or describe the edit.",
            move || selection_actions(dark),
        ),
        ScenarioId::Surfer => stream_line(
            "All done. Thanks for locking in with me.",
            false,
            None,
        ),
        ScenarioId::DeployMigration => deploy_migration_answer(),
        ScenarioId::ReviewDiff => review_diff_answer(),
    }
}

/// Track B flagship flow:
/// 1. Progressive `AuiMarkdown` streaming with blinking caret
/// 2. `AuiPermissionCard` fades up ONLY after Markdown finishes
/// 3. `AuiTerminalStream` mounts ONLY AFTER human authorization, streaming log lines live!
fn deploy_migration_answer() -> View {
    let clock = use_aui_clock();
    let toast = use_aui_toast();
    let md_done = signal(clock.is_instant());
    let term_visible = signal(false);
    let term_status = signal(AuiTermStatus::Running);
    let term_lines: Signal<Vec<AuiTermLine>> = signal(Vec::new());

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            AuiMarkdown::new(
                "### Cold-Chain Schema Migration\n\nI verified the migration in staging and coordinated the **3-agent swarm** on the right. Approve execution below to run against production:",
            )
            .stream_words(32)
            .on_done(move || md_done.set(true)),
        )
        .child(when(
            move || md_done.get(),
            move || {
                aui_fade_up(
                    0.0,
                    AuiPermissionCard::new(
                        "shell.exec",
                        "Apply cold-chain certification expiry migration to primary database",
                    )
                    .risk(AuiRiskLevel::High)
                    .payload_preview(
                        "{\n  \"command\": \"sqlx migrate run --database-url $COLDCHAIN_DB\",\n  \"backupSnapshot\": \"snap-20261206-pre\",\n  \"dryRun\": false\n}",
                    )
                    .on_decide(move |decision| {
                        term_visible.set(true);
                        match decision {
                            AuiPermissionDecision::Denied => {
                                term_lines.set(vec![
                                    AuiTermLine::dim("$ sqlx migrate run --database-url $COLDCHAIN_DB"),
                                    AuiTermLine::stderr("Execution cancelled by operator (no schema changes applied)"),
                                ]);
                                term_status.set(AuiTermStatus::Exited(1));
                                if let Some(t) = toast {
                                    t.warning("Migration execution denied");
                                }
                            }
                            _ => {
                                let all_lines = vec![
                                    AuiTermLine::ansi(
                                        "\x1b[1;36m$\x1b[0m \x1b[1msqlx migrate run\x1b[0m \x1b[2m--database-url $COLDCHAIN_DB\x1b[0m",
                                    ),
                                    AuiTermLine::ansi(
                                        "\x1b[32m✓\x1b[0m Applied \x1b[36m20261206_add_cold_chain_cert_expiry.sql\x1b[0m \x1b[2m(14.2ms)\x1b[0m",
                                    ),
                                    AuiTermLine::ansi(
                                        "\x1b[33m›\x1b[0m Running post-migration verification checks…",
                                    ),
                                    AuiTermLine::ansi(
                                        "\x1b[1;32m60 supplier records verified · 0 schema regressions\x1b[0m",
                                    ),
                                ];
                                if clock.is_instant() {
                                    term_lines.set(all_lines);
                                    term_status.set(AuiTermStatus::Exited(0));
                                    if let Some(t) = toast {
                                        t.success("Migration approved and completed");
                                    }
                                } else {
                                    term_status.set(AuiTermStatus::Running);
                                    term_lines.set(vec![all_lines[0].clone()]);
                                    let l1 = all_lines[1].clone();
                                    let l2 = all_lines[2].clone();
                                    let l3 = all_lines[3].clone();
                                    let _ = aui_after(360, move || {
                                        let mut v = term_lines.get_untracked();
                                        v.push(l1);
                                        term_lines.set(v);
                                    });
                                    let _ = aui_after(760, move || {
                                        let mut v = term_lines.get_untracked();
                                        v.push(l2);
                                        term_lines.set(v);
                                    });
                                    let _ = aui_after(1180, move || {
                                        let mut v = term_lines.get_untracked();
                                        v.push(l3);
                                        term_lines.set(v);
                                        term_status.set(AuiTermStatus::Exited(0));
                                        if let Some(t) = toast {
                                            t.success("Migration approved and completed");
                                        }
                                    });
                                }
                            }
                        }
                    }),
                )
            },
        ))
        .child(when(
            move || term_visible.get(),
            move || {
                aui_fade_up(
                    0.0,
                    AuiTerminalStream::new(
                        "sqlx migrate run --database-url $COLDCHAIN_DB",
                        term_lines,
                        term_status,
                    )
                    .elapsed("0.42s")
                    .on_copy(move |_| {
                        if let Some(t) = toast {
                            t.info("Copied terminal output");
                        }
                    }),
                )
            },
        ))
}

/// Track B flagship flow:
/// 1. Progressive `AuiMarkdown` streaming with blinking caret
/// 2. `AuiCodeDiffEditor` fades up ONLY after Markdown finishes, with staggered hunk entrance
fn review_diff_answer() -> View {
    let clock = use_aui_clock();
    let toast = use_aui_toast();
    let md_done = signal(clock.is_instant());
    let hunks = vec![
        AuiCodeHunk::new(
            "hunk-theme-presets",
            "@@ -18,3 +18,5 @@ pub enum AuiTheme",
            vec![
                AuiCodeDiffLine::ctx(18, 18, "pub enum AuiTheme {"),
                AuiCodeDiffLine::del(19, "    Light, Dark,"),
                AuiCodeDiffLine::add(19, "    Light, Dark, WarmPaper, HighContrast,"),
                AuiCodeDiffLine::add(20, "    Custom(AuiPalette),"),
                AuiCodeDiffLine::ctx(20, 21, "}"),
            ],
        ),
        AuiCodeHunk::new(
            "hunk-root-provider",
            "@@ -152,2 +154,3 @@ impl IntoElement for AuiRoot",
            vec![
                AuiCodeDiffLine::del(152, "provide_aui_theme(dark);"),
                AuiCodeDiffLine::add(154, "let ctx = provide_aui_theme_signal(theme_sig);"),
                AuiCodeDiffLine::add(155, "let (_toast, host) = provide_aui_toast(self.toast_anchor);"),
            ],
        ),
    ];

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            AuiMarkdown::new(
                "### Multi-Theme & `AuiRoot` Diff Review\n\nI staged **2 hunks** in `crates/aui-nsh/src/theme.rs` and opened the workspace tree & spec citation on the right. Toggle `Unified / Split` or approve individual hunks:",
            )
            .stream_words(30)
            .on_done(move || md_done.set(true)),
        )
        .child(when(
            move || md_done.get(),
            move || {
                let h = hunks.clone();
                aui_fade_up(
                    0.0,
                    AuiCodeDiffEditor::new("crates/aui-nsh/src/theme.rs", h).on_apply(move |ids| {
                        if let Some(t) = toast {
                            t.success(format!("Applied {} diff hunks to workspace", ids.len()));
                        }
                    }),
                )
            },
        ))
}

fn parking_appeal_answer(dark: Signal<bool>) -> View {
    let clock = use_aui_clock();
    // 0 = boot, 1 = think, 2 = working, 3 = done
    let stage = signal(if clock.is_instant() { 3usize } else { 0usize });

    let appeal_rows = vec![
        ThinkingRow::new("Opening the city parking portal"),
        ThinkingRow::new("Locating citation #A4471902"),
        ThinkingRow::new("Filling out the appeal form"),
        ThinkingRow::new("Attaching evidence").with_secondary("2 photos · permit"),
    ];

    view()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(stream_line(
            "Spinning up a browser — you can watch it work in the panel on the right, or click in to take a look.",
            true,
            Some(Box::new(move || {
                if stage.get_untracked() == 0 {
                    stage.set(1);
                }
            })),
        ))
        .child(when(
            move || stage.get() >= 1,
            move || {
                let rows = appeal_rows.clone();
                aui_fade_up(
                    0.0,
                    thinking_state(
                        ThinkingStateProps {
                            variant: ThinkingVariant::Steps,
                            active_label: Some("Working the appeal".to_string()),
                            done_label: Some("Filed the appeal".to_string()),
                            query: None,
                            rows: Some(rows),
                            auto_collapse: true,
                        },
                        dark,
                        Some(Box::new(move || {
                            if stage.get_untracked() == 1 {
                                stage.set(2);
                                let _ = aui_after(1600, move || stage.set(3));
                            }
                        })),
                    ),
                )
            },
        ))
        .child(when(
            move || stage.get() == 2,
            move || {
                loading_state(
                    LoadingStateProps {
                        variant: LoadingVariant::Dots,
                        label: "Submitting the appeal".to_string(),
                        show_elapsed: false,
                    },
                    dark,
                )
            },
        ))
        .child(when(
            move || stage.get() >= 3,
            move || {
                aui_fade_up(
                    0.0,
                    stream_line(
                        "Done — the appeal for citation #A4471902 is submitted. The city portal returned confirmation PA-6621 and it's now under review; you'll hear back within 14 days. I attached the two curb-sign photos and your resident permit as evidence.",
                        false,
                        None,
                    ),
                )
            },
        ))
}

/// Authentic `WorkloadAnswer.vue` 1:1: streams `StreamingText` to completion FIRST,
/// and ONLY THEN fades up `InsightCards`.
fn workload_answer(
    dark: Signal<bool>,
    on_follow_up: std::rc::Rc<dyn Fn(String)>,
) -> View {
    let clock = use_aui_clock();
    let show_cards = signal(clock.is_instant());
    let fu1 = on_follow_up.clone();
    let fu2 = on_follow_up.clone();
    view()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(streaming_text_with_done(
            StreamingTextProps::default(),
            dark,
            Some(Box::new(move |t| fu1(t))),
            Some(Box::new(move || show_cards.set(true))),
        ))
        .child(when(
            move || show_cards.get(),
            move || {
                let fu = fu2.clone();
                aui_fade_up(0.0, insight_cards(dark, Some(Box::new(move |t| fu(t)))))
            },
        ))
}

/// Authentic `OffboardingAnswer.vue` 1:1: streams intro -> fades up `ApprovalCard` ->
/// `LoadingState("Archiving vendor")` -> streams final confirmation.
fn offboarding_answer(dark: Signal<bool>) -> View {
    // 0 = form, 1 = archiving, 2 = done
    let stage = signal(0usize);

    view()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(reply_block(
            "Before I archive the vendor, confirm a few details. Single questions advance on their own; multi-selects wait for Confirm.",
            move || {
                approval_card(
                    ApprovalCardProps {
                        resettable: false,
                        ..ApprovalCardProps::default()
                    },
                    dark,
                    Some(Box::new(move |_| {
                        stage.set(1);
                        let _ = aui_after(1100, move || stage.set(2));
                    })),
                )
            },
        ))
        .child(when(
            move || stage.get() == 1,
            move || {
                aui_fade_up(
                    0.0,
                    loading_state(
                        LoadingStateProps {
                            variant: LoadingVariant::Dots,
                            label: "Archiving vendor".to_string(),
                            show_elapsed: false,
                        },
                        dark,
                    ),
                )
            },
        ))
        .child(when(
            move || stage.get() >= 2,
            move || {
                aui_fade_up(
                    0.0,
                    stream_line(
                        "Done — I archived Fjord Dairy, moved its 3 open orders to Northwind Creamery, and flagged the cold-chain certificate for renewal. Nothing else in the workflow references the vendor.",
                        false,
                        None,
                    ),
                )
            },
        ))
}

fn find_ticket_answer(dark: Signal<bool>) -> View {
    let clock = use_aui_clock();
    let settled = signal(clock.is_instant());
    view()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(thinking_state(
            ThinkingStateProps {
                variant: ThinkingVariant::Search,
                ..ThinkingStateProps::default()
            },
            dark,
            Some(Box::new(move || settled.set(true))),
        ))
        .child(when(
            move || settled.get(),
            move || {
                aui_fade_up(
                    0.0,
                    stream_line(
                        "Found it — the flavor page redesign ticket, plus the two docs it references. The retrieved chunks are in the side panel.",
                        true,
                        None,
                    ),
                )
            },
        ))
}

/// Authentic `Restock` choreography: streams intro -> fades up stepped `ToolChips` ->
/// reveals `ChurnSchedule.ts` code block ONLY AFTER tool steps settle!
fn restock_answer(dark: Signal<bool>) -> View {
    let clock = use_aui_clock();
    let tools_done = signal(clock.is_instant());
    let sample_code = r#"export function buildRestockPlan(skus: FlavorSku[], freezerMinC = -12) {
  const coldSlots = skus.filter((s) => s.tempC <= freezerMinC && s.daysCover < 7);
  return coldSlots
    .sort((a, b) => b.marginPts - a.marginPts)
    .map((s) => ({
      sku: s.id,
      supplier: s.preferredVendor,
      orderTubs: Math.ceil((14 - s.daysCover) * s.dailyVelocity),
    }));
}"#;

    reply_block(
        "I planned it out and staged the edits. Hover a file chip to preview its diff — nothing runs until you say so.",
        move || {
            view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(tool_chips_with_done(
                    ToolChipsProps::default(),
                    dark,
                    Some(Box::new(move || tools_done.set(true))),
                ))
                .child(when(
                    move || tools_done.get(),
                    move || {
                        aui_fade_up(
                            0.0,
                            aui_code_block("ChurnSchedule.ts", "TypeScript", sample_code, dark),
                        )
                    },
                ))
        },
    )
}
