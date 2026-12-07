//! `ThinkingState` — Staged reasoning trace (`Steps`, `Reasoning`, `Search`, `Coding`)
//! with shimmering active label, rotating vector chevron, `aui_collapsible` spring height
//! reveal, vertical rail, colored source dots / Globe icon, and auto-collapse on settle.

use nsh_core::prelude::*;

use crate::{
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThinkingVariant {
    Steps,
    Reasoning,
    Search,
    Coding,
}

#[derive(Clone, Debug)]
pub struct ThinkingRow {
    pub primary: String,
    pub secondary: Option<String>,
    pub mono: bool,
    pub add: Option<u32>,
    pub del: Option<u32>,
}

impl ThinkingRow {
    pub fn new(primary: impl Into<String>) -> Self {
        Self {
            primary: primary.into(),
            secondary: None,
            mono: false,
            add: None,
            del: None,
        }
    }

    pub fn with_secondary(mut self, sec: impl Into<String>) -> Self {
        self.secondary = Some(sec.into());
        self
    }

    pub fn with_mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn with_diff(mut self, add: u32, del: u32) -> Self {
        self.add = Some(add);
        self.del = Some(del);
        self
    }
}

#[derive(Clone, Debug)]
pub struct ThinkingStateProps {
    pub variant: ThinkingVariant,
    pub active_label: Option<String>,
    pub done_label: Option<String>,
    pub query: Option<String>,
    pub rows: Option<Vec<ThinkingRow>>,
    pub auto_collapse: bool,
}

impl Default for ThinkingStateProps {
    fn default() -> Self {
        Self {
            variant: ThinkingVariant::Steps,
            active_label: None,
            done_label: None,
            query: None,
            rows: None,
            auto_collapse: true,
        }
    }
}

fn default_bundle(variant: ThinkingVariant) -> (String, String, Option<String>, Vec<ThinkingRow>) {
    match variant {
        ThinkingVariant::Steps => (
            "Thinking".to_string(),
            "Thought for 4 seconds".to_string(),
            None,
            vec![
                ThinkingRow::new("Reading flavor briefs"),
                ThinkingRow::new("Scanning supplier lists"),
                ThinkingRow::new("Comparing tasting notes").with_secondary("6 flavors"),
                ThinkingRow::new("Writing the scoop report"),
            ],
        ),
        ThinkingVariant::Reasoning => (
            "Thinking".to_string(),
            "Thought for 4 seconds".to_string(),
            None,
            vec![
                ThinkingRow::new(
                    "Summer demand spikes for stone-fruit flavors — peach and apricot lead.",
                ),
                ThinkingRow::new(
                    "I should check cone inventory before promoting a waffle-bowl special.",
                ),
            ],
        ),
        ThinkingVariant::Search => (
            "Searching the web".to_string(),
            "Searched the web".to_string(),
            Some("best waffle cone supplier".to_string()),
            vec![
                ThinkingRow::new("Joy Cone").with_secondary("joycone.com"),
                ThinkingRow::new("WebstaurantStore").with_secondary("webstaurantstore.com"),
                ThinkingRow::new("The Konery").with_secondary("thekonery.com"),
            ],
        ),
        ThinkingVariant::Coding => (
            "Running tools".to_string(),
            "Ran 3 tools".to_string(),
            None,
            vec![
                ThinkingRow::new("Read").with_secondary("flavors.ts").with_mono(),
                ThinkingRow::new("Edit")
                    .with_secondary("ChurnSchedule.tsx")
                    .with_mono()
                    .with_diff(74, 41),
                ThinkingRow::new("Run").with_secondary("npm run freeze").with_mono(),
            ],
        ),
    }
}

/// Render `ThinkingState` with staged choreography, `aui_collapsible` spring height reveal,
/// and optional `on_settled` callback fired once all steps complete.
pub fn thinking_state(
    props: ThinkingStateProps,
    dark: Signal<bool>,
    on_settled: Option<Box<dyn Fn() + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let (def_active, def_done, def_query, def_rows) = default_bundle(props.variant);
    let active_label = props.active_label.unwrap_or(def_active);
    let done_label = props.done_label.unwrap_or(def_done);
    let query = props.query.or(def_query);
    let rows = props.rows.unwrap_or(def_rows);
    let variant = props.variant;
    let auto_collapse = props.auto_collapse;

    let clock = use_aui_clock();
    // Stages: 0 = starting, 1 = open header, 2 = partial rows, 3 = all rows (settled), 4 = auto-collapsed
    let stage = signal(if clock.is_instant() {
        if auto_collapse { 4usize } else { 3usize }
    } else {
        1usize
    });
    let manual_expanded = signal(None::<bool>);
    let settled_cb = stored(on_settled);

    if clock.is_instant() {
        settled_cb.with(|cb| {
            if let Some(f) = cb {
                f();
            }
        });
    } else {
        // Staged beat schedule matching ThinkingState.vue
        let _t1 = aui_after(THINKING_STEP_MS, move || {
            stage.set(2);
            let _t2 = aui_after(THINKING_STEP_MS * 2, move || {
                stage.set(3);
                settled_cb.with(|cb| {
                    if let Some(f) = cb {
                        f();
                    }
                });
                if auto_collapse {
                    let _t3 = aui_after(1200, move || {
                        stage.set(4);
                    });
                }
            });
        });
    }

    let is_expanded = move || {
        manual_expanded.get().unwrap_or_else(|| {
            let s = stage.get();
            if auto_collapse {
                s >= 1 && s < 4
            } else {
                s >= 1
            }
        })
    };
    let is_working = move || stage.get() < 3;

    let header = view()
        .h(px(28.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(7.0))
        .cursor(Cursor::Pointer)
        .on_press(move || {
            let next = !is_expanded();
            manual_expanded.set(Some(next));
        })
        .child(aui_icon_reactive(AuiIcon::Sparkle, 15.0, move || {
            let p = _aui_pal.get();
            if is_working() { p.ink_2 } else { p.ink_3 }
        }))
        .child(aui_shimmer_text(
            move || {
                if is_working() {
                    active_label.clone()
                } else {
                    done_label.clone()
                }
            },
            is_working,
            13.0,
            FontWeight::MEDIUM,
            dark,
        ))
        .child(aui_chevron_animated(
            AuiIcon::ChevronRight,
            13.0,
            is_expanded,
            90.0,
            move || _aui_pal.get().ink_3,
        ));

    let rows_clone = rows.clone();
    let query_clone = query.clone();
    let body = aui_collapsible(is_expanded, move || {
        let mut trace = view()
            .pt(px(6.0))
            .pl(px(7.0))
            .flex()
            .flex_row()
            .gap(px(12.0));

        // Vertical connecting rail
        let rail = view()
            .w(px(1.5))
            .rounded(px(RADIUS_PILL))
            .style_with(move |s| s.bg(_aui_pal.get().line_strong));

        let mut list = view().flex_1().flex().flex_col().gap(px(7.0)).pb(px(4.0));

        if let Some(q) = &query_clone {
            let q_str = q.clone();
            list = list.child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(RADIUS_CHIP))
                    .border_1()
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(p.field).border_color(p.line)
                    })
                    .child(aui_icon_reactive(AuiIcon::Search, 13.0, move || {
                        _aui_pal.get().ink_3
                    }))
                    .child(
                        text(q_str)
                            .text_size(px(12.5))
                            .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                    ),
            );
        }

        let total = rows_clone.len();
        for (idx, row) in rows_clone.iter().enumerate() {
            let primary = row.primary.clone();
            let secondary = row.secondary.clone();
            let add = row.add;
            let del = row.del;
            let row_visible = move || {
                let s = stage.get();
                let cap = if s < 2 {
                    1
                } else if s == 2 {
                    2.min(total)
                } else {
                    total
                };
                idx < cap
            };
            let row_done = move || stage.get() >= 3 || idx + 1 < stage.get().max(1);

            let leading: AnyElement = match variant {
                ThinkingVariant::Search => {
                    let dot_hue = match idx % 3 {
                        0 => AuiTagHue::Cyan.base_color(),
                        1 => AuiTagHue::Amber.base_color(),
                        _ => AuiTagHue::Green.base_color(),
                    };
                    view()
                        .w(px(14.0))
                        .h(px(14.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(with_alpha(dot_hue, 0.16))
                        .child(aui_icon_reactive(AuiIcon::Globe, 10.0, move || dot_hue))
                        .into_element()
                }
                _ => view()
                    .w(px(14.0))
                    .h(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(when(
                        row_done,
                        move || {
                            aui_icon_reactive(AuiIcon::Check, 12.0, move || {
                                _aui_pal.get().ink_3
                            })
                        },
                    ))
                    .child(when(
                        move || !row_done(),
                        move || {
                            view()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded(px(RADIUS_PILL))
                                .style_with(move |s| s.bg(_aui_pal.get().accent))
                        },
                    ))
                    .into_element(),
            };

            let mut row_el = view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.0))
                .child(leading)
                .child(
                    text(primary)
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                );

            if let Some(sec) = secondary {
                row_el = row_el.child(
                    text(sec)
                        .text_size(px(12.0))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                );
            }
            if let Some(a) = add {
                row_el = row_el.child(
                    text(format!("+{}", a))
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().success)),
                );
            }
            if let Some(d) = del {
                row_el = row_el.child(
                    text(format!("-{}", d))
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().danger)),
                );
            }

            list = list.child(when(row_visible, move || aui_fade_up(0.0, row_el.clone())));
        }

        trace = trace.child(rail).child(list);
        trace.into_element()
    });

    view().flex().flex_col().child(header).child(body)
}
