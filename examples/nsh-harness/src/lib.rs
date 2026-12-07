//! Beautiful UI Ice Cream Harness on Native Shell (NSH) — built cleanly on the
//! reusable `aui-nsh` crate (`crates/aui-nsh`), achieving 1:1 visual, icon, and
//! compositor motion parity with `beautifului.dev/harness`.

pub mod answers;
pub mod empty_state;
pub mod scenarios;
pub mod workspace;

use std::rc::Rc;

use aui_nsh::{
    AuiCitationInspector, AuiCitationMatch, AuiClock, AuiCommandAction, AuiCommandPalette,
    AuiContextMenu, AuiContextMenuItem, AuiFileNode, AuiFileStatus, AuiFileTree, AuiIcon, AuiKbd,
    AuiRoot, AuiSubagentNode, AuiSubagentStatus, AuiSubagentTree, AuiTheme, AuiThreadViewport,
    AuiTokenBudgetMeter, AuiWindow, PromptBarProps, SidebarNavCallbacks, aui_fade_up,
    aui_icon_button, aui_icon_reactive, aui_press,
    motion::{DUR_FAST_MS, DUR_INSTANT_MS, DUR_NORMAL_MS, PRESS_SCALE, aui_after, use_aui_clock},
    primitives::{
        AgentScreenProps, ContextCardsProps, LoadingStateProps, LoadingVariant, TaskRowsProps,
        TaskRowsVariant, agent_screen, context_cards, loading_state, prompt_bar, sidebar_nav,
        task_rows,
    },
    theme::{
        ARTIFACT_PANE_W, HEADER_BAR_H, INSPECTOR_PANE_W, RADIUS_CONTROL, RADIUS_PILL,
        RADIUS_WINDOW, READING_COLUMN_MAX_W, use_aui_theme,
    },
    use_aui_toast,
};
use nsh_core::prelude::*;

use crate::{
    answers::{assistant_response, settled_assistant_response},
    empty_state::empty_state,
    scenarios::{ChatMsg, ChatThread, SUGGESTION_POOL, ScenarioId, match_scenario, sidebar_recents},
    workspace::{property_config_inspector, suppliers_workspace, use_this_modal},
};

/// Root NSH desktop component with live 1.0x cinematic motion (`AuiClock::live()`).
///
/// In NSH 0.8 (window model v2), `run_app` keeps its host window invisible; desktop apps
/// declare their visible native window explicitly via `nsh_core::element::desktop::window()`.
#[component]
pub fn App() -> impl IntoElement {
    AuiWindow::new("main")
        .title("Beautiful UI v1.0 — Agentic Harness (aui-nsh)")
        .size(1380.0, 860.0)
        .quit_on_last_window_closed(true)
        .content(|| app_with_clock(AuiClock::live()))
}

/// Deterministic root NSH component for headless integration tests (`AuiClock::instant()`).
#[component]
pub fn TestApp() -> impl IntoElement {
    app_with_clock(AuiClock::instant())
}

/// Build the full v1.0 Flagship Harness shell wrapped in `AuiRoot` (`live()` or `instant()`).
pub fn app_with_clock(clock: AuiClock) -> impl IntoElement {
    let theme_sig = signal(AuiTheme::Light);

    AuiRoot::new()
        .theme_signal(theme_sig)
        .clock(clock)
        .content(move || harness_body(theme_sig))
}

fn harness_body(theme_sig: Signal<AuiTheme>) -> View {
    let ctx = use_aui_theme();
    let toast = use_aui_toast();
    let dark = ctx.dark;

    let collapsed = signal(false);
    let chats: Signal<Vec<ChatThread>> = signal(vec![ChatThread {
        id: 1,
        title: None,
        messages: Vec::new(),
    }]);
    let active_id = signal(1usize);
    let next_chat_id = stored(1usize);
    let next_msg_id = stored(0usize);
    let msg_epoch = signal(0u64);
    let suggestion_offset = signal(0usize);
    let closed_pane_msg_id = signal(0usize);
    let active_sheet_view = signal("Main".to_string());
    let prop_view = signal(None::<String>);
    let use_modal_open = signal(false);
    let palette_open = signal(false);

    // Active chat title signal for sidebar highlight
    let active_title = signal(None::<String>);
    effect(move || {
        let aid = active_id.get();
        let list = chats.get();
        let title = list
            .iter()
            .find(|c| c.id == aid)
            .and_then(|c| c.title.clone());
        active_title.set(title);
        prop_view.set(None);
    });

    let append_exchange = move |target_chat_id: usize, prompt: String, sc: ScenarioId| {
        let u_id = next_msg_id.get() + 1;
        let a_id = u_id + 1;
        next_msg_id.replace(a_id);
        let mut list = chats.get_untracked();
        if let Some(chat) = list.iter_mut().find(|c| c.id == target_chat_id) {
            if chat.title.is_none() {
                let t = if prompt.chars().count() > 28 {
                    format!("{}…", prompt.chars().take(28).collect::<String>().trim_end())
                } else {
                    prompt.clone()
                };
                chat.title = Some(t);
            }
            chat.messages.push(ChatMsg::User {
                id: u_id,
                text: prompt,
            });
            chat.messages.push(ChatMsg::Assistant {
                id: a_id,
                scenario: sc,
            });
        }
        closed_pane_msg_id.set(0);
        chats.set(list);
        msg_epoch.set(msg_epoch.get_untracked() + 1);
    };

    let send_in_active: Rc<dyn Fn(String, ScenarioId)> = Rc::new(move |txt: String, sc: ScenarioId| {
        let aid = active_id.get_untracked();
        append_exchange(aid, txt, sc);
    });

    let follow_up_cb: Rc<dyn Fn(String)> = {
        let send = send_in_active.clone();
        Rc::new(move |txt: String| {
            let sc = match_scenario(&txt);
            send(txt, sc);
        })
    };

    let new_chat_cb: Rc<dyn Fn()> = Rc::new(move || {
        let nid = next_chat_id.get() + 1;
        next_chat_id.replace(nid);
        let mut list = chats.get_untracked();
        list.push(ChatThread {
            id: nid,
            title: None,
            messages: Vec::new(),
        });
        chats.set(list);
        active_id.set(nid);
    });

    let pick_recent_cb: Rc<dyn Fn(String, String)> = Rc::new(move |sc_str: String, label: String| {
        let sc = ScenarioId::from_str(&sc_str);
        let prompt = sc.default_prompt().to_string();
        let list = chats.get_untracked();
        if let Some(existing) = list
            .iter()
            .find(|c| c.title.as_deref() == Some(label.as_str()))
        {
            let eid = existing.id;
            active_id.set(eid);
            closed_pane_msg_id.set(0);
            return;
        }
        let aid = active_id.get_untracked();
        let is_empty = list
            .iter()
            .find(|c| c.id == aid)
            .map(|c| c.messages.is_empty())
            .unwrap_or(false);
        if is_empty {
            let mut updated = list;
            if let Some(c) = updated.iter_mut().find(|c| c.id == aid) {
                c.title = Some(label);
            }
            chats.set(updated);
            append_exchange(aid, prompt, sc);
        } else {
            let nid = next_chat_id.get() + 1;
            next_chat_id.replace(nid);
            let mut updated = list;
            updated.push(ChatThread {
                id: nid,
                title: Some(label),
                messages: Vec::new(),
            });
            chats.set(updated);
            active_id.set(nid);
            append_exchange(nid, prompt, sc);
        }
    });

    let open_suppliers_cb: Rc<dyn Fn()> = {
        let pick = pick_recent_cb.clone();
        Rc::new(move || {
            pick("suppliers".to_string(), "Supplier records".to_string());
        })
    };

    let shuffle_cb: Rc<dyn Fn()> = Rc::new(move || {
        suggestion_offset.set((suggestion_offset.get_untracked() + 3) % SUGGESTION_POOL.len());
    });

    let close_chat = move |cid: usize| {
        let mut list = chats.get_untracked();
        list.retain(|c| c.id != cid);
        if list.is_empty() {
            let nid = next_chat_id.get() + 1;
            next_chat_id.replace(nid);
            list.push(ChatThread {
                id: nid,
                title: None,
                messages: Vec::new(),
            });
            chats.set(list);
            active_id.set(nid);
            return;
        }
        let fallback = list.last().map(|c| c.id).unwrap_or(1);
        chats.set(list);
        if active_id.get_untracked() == cid {
            active_id.set(fallback);
        }
    };

    // Sidebar Navigation
    let sidebar = sidebar_nav(
        collapsed,
        active_title,
        sidebar_recents(),
        dark,
        SidebarNavCallbacks {
            on_new_chat: new_chat_cb.clone(),
            on_select_recent: pick_recent_cb.clone(),
            on_open_suppliers: open_suppliers_cb,
            on_open_use_modal: Rc::new(move || use_modal_open.set(true)),
        },
    );

    // Global ⌘K Command Palette covering all scenarios, workspace, and 4 theme presets
    let cmd_pick = pick_recent_cb.clone();
    let cmd_new = new_chat_cb.clone();
    let cmd_actions = vec![
        AuiCommandAction::new("new", "New chat thread")
            .group("Workspace")
            .icon(AuiIcon::Plus)
            .shortcut("⌘N"),
        AuiCommandAction::new("sc:deploy-migration", "Deploy schema migration")
            .group("v1.0 Agent Flows")
            .icon(AuiIcon::ShieldAlert)
            .keywords(vec!["terminal", "permission", "swarm", "sqlx"]),
        AuiCommandAction::new("sc:review-diff", "Review v1.0 theme diff")
            .group("v1.0 Agent Flows")
            .icon(AuiIcon::FolderOpen)
            .keywords(vec!["code", "hunk", "file tree", "citation"]),
        AuiCommandAction::new("sc:suppliers", "Supplier records (60-row grid)")
            .group("Scenarios")
            .icon(AuiIcon::TableGrid),
        AuiCommandAction::new("sc:appeal", "Parking ticket appeal")
            .group("Scenarios")
            .icon(AuiIcon::Globe),
        AuiCommandAction::new("sc:todos", "Urgent to-dos this morning")
            .group("Scenarios")
            .icon(AuiIcon::CheckCircle),
        AuiCommandAction::new("sc:workload", "Workload summary & Insights")
            .group("Scenarios")
            .icon(AuiIcon::ChartBar),
        AuiCommandAction::new("sc:offboarding", "Off-board a supplier")
            .group("Scenarios")
            .icon(AuiIcon::Users),
        AuiCommandAction::new("theme:light", "Theme: Cool Slate Light")
            .group("Appearance")
            .icon(AuiIcon::Sun),
        AuiCommandAction::new("theme:warm", "Theme: Warm Paper")
            .group("Appearance")
            .icon(AuiIcon::BookOpen),
        AuiCommandAction::new("theme:dark", "Theme: Cool Slate Dark")
            .group("Appearance")
            .icon(AuiIcon::Moon),
        AuiCommandAction::new("theme:hc", "Theme: High Contrast")
            .group("Appearance")
            .icon(AuiIcon::Sliders),
    ];
    let cmd_palette = AuiCommandPalette::new(palette_open, cmd_actions).on_select(move |id| {
        if id == "new" {
            cmd_new();
        } else if let Some(sc_key) = id.strip_prefix("sc:") {
            let label = match sc_key {
                "deploy-migration" => "Deploy schema migration",
                "review-diff" => "Review v1.0 theme diff",
                "suppliers" => "Supplier records",
                "appeal" => "Parking ticket appeal",
                "todos" => "Urgent to-dos this morning",
                "workload" => "Workload summary",
                "offboarding" => "Off-board a supplier",
                _ => "Workspace",
            };
            cmd_pick(sc_key.to_string(), label.to_string());
        } else if let Some(t_key) = id.strip_prefix("theme:") {
            let next = match t_key {
                "light" => AuiTheme::Light,
                "warm" => AuiTheme::WarmPaper,
                "dark" => AuiTheme::Dark,
                "hc" => AuiTheme::HighContrast,
                _ => return,
            };
            theme_sig.set(next);
            if let Some(t) = toast {
                t.info(format!("Theme: {}", next.label()));
            }
        }
    });

    // Multi-Tab Strip Header inside main chat panel (with right-click AuiContextMenu, Theme cycler, Token budget & ⌘K)
    let new_tab_cb = new_chat_cb.clone();
    let new_tab_ctx = new_chat_cb.clone();
    let theme_hov = signal(false);
    let cmd_hov = signal(false);
    let tab_bar = view()
        .h(px(HEADER_BAR_H))
        .px(px(10.0))
        .border_b_1()
        .transition_colors()
        .duration(DUR_NORMAL_MS)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface).border_color(p.line)
        })
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .child(dynamic(move || {
                    let list = chats.get();
                    let aid = active_id.get();
                    let mut row = view()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .overflow_hidden();

                    for chat in list {
                        let cid = chat.id;
                        let is_cur = cid == aid;
                        let label = chat.title.unwrap_or_else(|| "New chat".to_string());
                        let hov = signal(false);
                        let nc_ctx = new_tab_ctx.clone();
                        let tab_pill = aui_press(
                            PRESS_SCALE,
                            view()
                                .h(px(28.0))
                                .px(px(10.0))
                                .flex_shrink_0()
                                .rounded(px(RADIUS_CONTROL))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || active_id.set(cid))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(if is_cur {
                                p.hover
                            } else if hov.get() {
                                p.field
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(
                            text(label)
                                .text_size(px(12.5))
                                .font_weight(if is_cur {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.text_color(if is_cur { p.ink } else { p.ink_2 })
                                }),
                        )
                        .child(
                            view()
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_press(move || close_chat(cid))
                                .child(aui_icon_reactive(AuiIcon::Close, 10.5, move || {
                                    ctx.palette().ink_3
                                })),
                        ),
                );
                row = row.child(AuiContextMenu::new(
                    tab_pill,
                    vec![
                        AuiContextMenuItem::action("New chat")
                            .icon(AuiIcon::Plus)
                            .shortcut("⌘N")
                            .on_select(move || nc_ctx()),
                        AuiContextMenuItem::separator(),
                        AuiContextMenuItem::action("Close tab")
                            .icon(AuiIcon::Close)
                            .destructive()
                            .on_select(move || close_chat(cid)),
                        ],
                    ));
                }
                row
            })),
        )
        .child(
            view()
                .flex_shrink_0()
                .pl(px(8.0))
                .border_l_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .style_with(move |s| s.border_color(ctx.palette().line))
                .child(
                    AuiTokenBudgetMeter::new(52_400, 200_000)
                        .breakdown(36_200, 11_400, 4_800, 0.142)
                        .width(172.0),
                )
                .child(aui_press(
                    PRESS_SCALE,
                    view()
                        .h(px(26.0))
                        .px(px(8.0))
                        .rounded(px(RADIUS_CONTROL))
                        .border_1()
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .on_mouse_enter(move |_: &MouseEvent| theme_hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| theme_hov.set(false))
                        .on_press(move || {
                            let next = match theme_sig.get_untracked() {
                                AuiTheme::Light => AuiTheme::WarmPaper,
                                AuiTheme::WarmPaper => AuiTheme::Dark,
                                AuiTheme::Dark => AuiTheme::HighContrast,
                                _ => AuiTheme::Light,
                            };
                            theme_sig.set(next);
                            if let Some(t) = toast {
                                t.info(format!("Theme: {}", next.label()));
                            }
                        })
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(if theme_hov.get() { p.hover } else { p.field })
                                .border_color(if theme_hov.get() {
                                    p.line_strong
                                } else {
                                    p.line
                                })
                        })
                        .child(aui_icon_reactive(AuiIcon::Sliders, 11.5, move || {
                            ctx.palette().ink_2
                        }))
                        .child(dynamic(move || {
                            text(theme_sig.get().label())
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| s.text_color(ctx.palette().ink_2))
                        })),
                ))
                .child(aui_press(
                    PRESS_SCALE,
                    view()
                        .h(px(26.0))
                        .px(px(7.0))
                        .rounded(px(RADIUS_CONTROL))
                        .border_1()
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .on_mouse_enter(move |_: &MouseEvent| cmd_hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| cmd_hov.set(false))
                        .on_press(move || palette_open.set(true))
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(if cmd_hov.get() { p.hover } else { p.surface })
                                .border_color(if cmd_hov.get() {
                                    p.line_strong
                                } else {
                                    p.line
                                })
                        })
                        .child(
                            text("Command")
                                .text_size(px(11.0))
                                .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                        )
                        .child(AuiKbd::new("⌘K")),
                ))
                .child(aui_icon_button(AuiIcon::Plus, 14.5, 28.0, dark, move || {
                    new_tab_cb();
                })),
        );

    // Main Content Area (switches smoothly between Home EmptyState, Active Thread + Optional Side Pane, and Suppliers Workspace!)
    let send_empty = send_in_active.clone();
    let send_docked = send_in_active.clone();
    let fu_thread = follow_up_cb.clone();

    let main_stage = dynamic(move || {
        let aid = active_id.get();
        let list = chats.get();
        let current = list
            .iter()
            .find(|c| c.id == aid)
            .cloned()
            .unwrap_or_else(|| ChatThread {
                id: 1,
                title: None,
                messages: Vec::new(),
            });

        let has_messages = !current.messages.is_empty();
        let last_workspace = current.messages.iter().rev().find_map(|m| match m {
            ChatMsg::Assistant { scenario, .. } if scenario.is_workspace() => Some(*scenario),
            _ => None,
        });
        let last_pane = current.messages.iter().rev().find_map(|m| match m {
            ChatMsg::Assistant { id, scenario } if scenario.pane_title().is_some() => {
                Some((*id, *scenario))
            }
            _ => None,
        });
        let active_pane = last_pane.filter(|(id, _)| *id != closed_pane_msg_id.get());

        // Chat column (shared between normal full-width mode and docked inspector mode)
        let send_e = send_empty.clone();
        let shuf = shuffle_cb.clone();
        let send_d = send_docked.clone();
        let fu = fu_thread.clone();

        let chat_panel_body = if !has_messages {
            empty_state(suggestion_offset, dark, send_e, shuf)
        } else {
            let mut thread_col = view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(22.0));

            let total_msgs = current.messages.len();
            for (idx, msg) in current.messages.into_iter().enumerate() {
                let is_historical = idx + 2 < total_msgs;
                match msg {
                    ChatMsg::User { text: utxt, .. } => {
                        let bubble = view()
                            .max_w(px(520.0))
                            .px(px(14.0))
                            .py(px(9.0))
                            .rounded(px(RADIUS_PILL))
                            .border_1()
                            .style_with(move |s| {
                                let p = ctx.palette();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(
                                text(utxt)
                                    .text_size(px(13.5))
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            );
                        thread_col = thread_col.child(
                            view().w_full().flex().flex_row().justify_end().child(
                                if is_historical {
                                    bubble
                                } else {
                                    aui_fade_up(0.0, bubble)
                                },
                            ),
                        );
                    }
                    ChatMsg::Assistant { scenario, .. } => {
                        if is_historical {
                            thread_col = thread_col.child(settled_assistant_response(
                                scenario,
                                dark,
                                fu.clone(),
                            ));
                        } else {
                            thread_col =
                                thread_col.child(assistant_response(scenario, dark, fu.clone()));
                        }
                    }
                }
            }

            let composer_slot = view()
                .w_full()
                .px(px(20.0))
                .pb(px(16.0))
                .pt(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    view().w_full().max_w(px(READING_COLUMN_MAX_W)).child(prompt_bar(
                        PromptBarProps {
                            tall: false,
                            placeholder: "Reply or try another scenario…".to_string(),
                        },
                        dark,
                        move |txt| {
                            let sc = match_scenario(&txt);
                            send_d(txt, sc);
                        },
                    )),
                );

            view()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .child(
                    AuiThreadViewport::new(thread_col)
                        .follow_signal(msg_epoch)
                        .bottom_slot(composer_slot),
                )
        };

        // Case A: Full Spreadsheet Workspace (Suppliers) + Docked Chat/PropertyConfig Inspector
        if last_workspace.is_some() {
            let tb_insp = tab_bar.clone();
            let right_inspector = view()
                .w(px(INSPECTOR_PANE_W))
                .h_full()
                .flex_shrink_0()
                .rounded(px(RADIUS_WINDOW))
                .overflow_hidden()
                .border_1()
                .flex()
                .flex_col()
                .style_with(move |s| {
                    let p = theme_sig.get().palette();
                    s.bg(p.surface)
                        .border_color(p.card_ring)
                        .shadow(p.shadow_card())
                })
                .child(when(
                    move || prop_view.get().is_some(),
                    move || property_config_inspector(prop_view, active_sheet_view, dark),
                ))
                .child(when(
                    move || prop_view.get().is_none(),
                    move || {
                        view()
                            .flex_1()
                            .min_h(px(0.0))
                            .flex()
                            .flex_col()
                            .child(tb_insp.clone())
                            .child(chat_panel_body.clone())
                    },
                ));

            return view()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .flex()
                .flex_row()
                .gap(px(10.0))
                .child(suppliers_workspace(active_sheet_view, prop_view, dark))
                .child(right_inspector);
        }

        // Case B: Standard Chat Window + Optional Right Artifact Side Pane (Agent / Tasks / Context)
        let chat_window = view()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .rounded(px(RADIUS_WINDOW))
            .overflow_hidden()
            .border_1()
            .flex()
            .flex_col()
            .style_with(move |s| {
                let p = theme_sig.get().palette();
                s.bg(p.surface)
                    .border_color(p.card_ring)
                    .shadow(p.shadow_card())
            })
            .child(tab_bar.clone())
            .child(chat_panel_body);

        let mut stage_row = view()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_row()
            .gap(px(10.0))
            .child(chat_window);

        if let Some((pane_msg_id, pane_sc)) = active_pane {
            let pane_title = pane_sc.pane_title().unwrap_or("Artifact");
            // Authentic `PaneBody.vue` 1:1 gathering beat: show centered `LoadingState("Gathering")`
            // for `pane_sc.beat_ms()`, then lazily mount + `aui_fade_up` the artifact content so its
            // internal animations play cleanly once revealed!
            let clock = use_aui_clock();
            let pane_ready = signal(clock.is_instant());
            if !clock.is_instant() {
                let _ = aui_after(pane_sc.beat_ms(), move || pane_ready.set(true));
            }

            let side_pane = aui_fade_up(
                0.0,
                view()
                    .w(px(ARTIFACT_PANE_W))
                    .h_full()
                    .flex_shrink_0()
                    .rounded(px(RADIUS_WINDOW))
                    .overflow_hidden()
                    .border_1()
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        let p = theme_sig.get().palette();
                        s.bg(p.surface)
                            .border_color(p.card_ring)
                            .shadow(p.shadow_card())
                    })
                    .child(
                        view()
                            .h(px(HEADER_BAR_H))
                            .px(px(14.0))
                            .border_b_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .style_with(move |s| {
                                s.border_color(theme_sig.get().palette().line)
                            })
                            .child(
                                text(pane_title)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(theme_sig.get().palette().ink)
                                    }),
                            )
                            .child(aui_icon_button(AuiIcon::Close, 13.0, 26.0, dark, move || {
                                closed_pane_msg_id.set(pane_msg_id);
                            })),
                    )
                    .child(when(
                        move || !pane_ready.get(),
                        move || {
                            view()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .pb(px(40.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(loading_state(
                                    LoadingStateProps {
                                        variant: LoadingVariant::Dots,
                                        label: "Gathering".to_string(),
                                        show_elapsed: false,
                                    },
                                    dark,
                                ))
                        },
                    ))
                    .child(when(
                        move || pane_ready.get(),
                        move || {
                            let pane_body: AnyElement = match pane_sc {
                                ScenarioId::Appeal => {
                                    agent_screen(AgentScreenProps::default(), dark).into_element()
                                }
                                ScenarioId::Todos => task_rows(
                                    TaskRowsProps {
                                        variant: TaskRowsVariant::Capsules,
                                        ..TaskRowsProps::default()
                                    },
                                    dark,
                                )
                                .into_element(),
                                ScenarioId::FindTicket => {
                                    context_cards(ContextCardsProps::default(), dark).into_element()
                                }
                                ScenarioId::DeployMigration => AuiSubagentTree::new(
                                    "Migration Swarm",
                                    vec![
                                        AuiSubagentNode::new(
                                            "planner",
                                            "Schema Planner",
                                            "Sprinkles 5",
                                            AuiSubagentStatus::Done,
                                        )
                                        .summary(
                                            "Generated zero-downtime migration script & rollback plan",
                                        )
                                        .metrics("12.4k tok", "1.8s")
                                        .steps(vec![
                                            "Inspected 60 supplier records",
                                            "Verified nullable cert_expires_at column",
                                        ]),
                                        AuiSubagentNode::new(
                                            "runner",
                                            "Verification Runner",
                                            "Vanilla 1",
                                            AuiSubagentStatus::Running,
                                        )
                                        .summary("Watching post-migration health checks")
                                        .metrics("4.1k tok", "0.9s")
                                        .steps(vec![
                                            "Running sqlx check",
                                            "Validating index selectivity",
                                        ]),
                                    ],
                                )
                                .into_element(),
                                ScenarioId::ReviewDiff => {
                                    let sel_file =
                                        signal(Some("crates/aui-nsh/src/theme.rs".to_string()));
                                    let tree = AuiFileTree::new(
                                        vec![AuiFileNode::dir(
                                            "crates/aui-nsh/src",
                                            "src",
                                            vec![
                                                AuiFileNode::file(
                                                    "crates/aui-nsh/src/theme.rs",
                                                    "theme.rs",
                                                )
                                                .status(AuiFileStatus::AgentEditing),
                                                AuiFileNode::file(
                                                    "crates/aui-nsh/src/shell.rs",
                                                    "shell.rs",
                                                )
                                                .status(AuiFileStatus::Modified),
                                                AuiFileNode::file(
                                                    "crates/aui-nsh/src/lib.rs",
                                                    "lib.rs",
                                                )
                                                .status(AuiFileStatus::Added),
                                            ],
                                        )],
                                        sel_file,
                                    )
                                    .title("Workspace files")
                                    .default_expanded(vec!["crates/aui-nsh/src"])
                                    .on_select(move |path| {
                                        if let Some(t) = toast {
                                            t.info(format!("Opened {path}"));
                                        }
                                    });
                                    let cite = AuiCitationInspector::new(
                                        AuiCitationMatch::new(
                                            "spec-06",
                                            "spec/06-aui-nsh-production-design.md",
                                            "AuiRoot provides AuiTheme, AuiClock, and AuiToastHost implicitly to every descendant component.",
                                        )
                                        .context(
                                            "Section 4.1",
                                            "Mount AuiRoot once at the application root:",
                                            "Eliminates dark: Signal<bool> prop threading across controls.",
                                        )
                                        .relevance(3)
                                        .url("spec/06-aui-nsh-production-design.md"),
                                    );
                                    view()
                                        .w_full()
                                        .flex()
                                        .flex_col()
                                        .gap(px(12.0))
                                        .child(aui_fade_up(0.0, tree))
                                        .child(aui_fade_up(120.0, cite))
                                        .into_element()
                                }
                                _ => view().into_element(),
                            };
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .min_w(px(0.0))
                                .child(aui_fade_up(0.0, view().p(px(14.0)).child(pane_body)))
                        },
                    )),
            );

            stage_row = stage_row.child(side_pane);
        }

        stage_row
    });

    view()
        .w_full()
        .h_full()
        .flex()
        .flex_row()
        .transition_colors()
        .duration(DUR_FAST_MS)
        .style_with(move |s| s.bg(ctx.palette().canvas))
        .child(sidebar)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .p(px(10.0))
                .pl(px(0.0))
                .flex()
                .flex_row()
                .child(main_stage),
        )
        .child(use_this_modal(use_modal_open, dark))
        .child(cmd_palette)
}

#[cfg(test)]
mod tests {
    use aui_nsh::{AuiIcon, SUPPLIER_RECORDS};
    use nsh_core::canvas::svg_path;

    #[test]
    fn all_55_plus_vector_icons_parse_cleanly() {
        assert!(AuiIcon::ALL.len() >= 55, "expected 55+ semantic icons");
        for &ic in AuiIcon::ALL {
            let g = ic.glyph();
            assert!(
                !g.strokes.is_empty() || !g.fills.is_empty(),
                "{:?} has no geometry",
                ic
            );
            for d in g.strokes {
                let p = svg_path(d);
                assert!(!p.is_empty(), "empty stroke path for {:?}", ic);
            }
            for d in g.fills {
                let p = svg_path(d);
                assert!(!p.is_empty(), "empty fill path for {:?}", ic);
            }
        }
    }

    #[test]
    fn suppliers_catalog_matches_60_records() {
        assert_eq!(SUPPLIER_RECORDS.len(), 60);
    }
}
