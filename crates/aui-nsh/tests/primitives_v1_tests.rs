//! Phase 3 headless tests verifying controlled, data-driven v1.0 Agent Primitive Builders.

#![cfg(all(feature = "primitives", feature = "fixtures"))]

use aui_nsh::{fixtures, prelude::*};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[component]
fn ControlledPrimitivesShowcase() -> impl IntoElement {
    let log = signal("Ready".to_string());
    let (cols, rows) = fixtures::sample_data_records();

    AuiRoot::new()
        .clock(AuiClock::instant())
        .child(
            scroll().w_full().h_full().child(
                view()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(dynamic(move || text(format!("Log: {}", log.get()))))
                    .child(
                        AuiDiffTable::new("Release cleanup", fixtures::menu_cleanup_diff_rows())
                            .on_apply(move |ids| log.set(format!("Applied:{:?}", ids))),
                    )
                    .child(
                        AuiRecommendationCard::new(
                            "Approve inventory action?",
                            fixtures::restock_recommendation_options(),
                        )
                        .on_accept(move |id| log.set(format!("Accepted:{id}")))
                        .on_decline(move || log.set("Declined".to_string())),
                    )
                    .child(
                        AuiSelectionActions::new(
                            "Pistachio holds the top slot.",
                            "Churn it early Saturday.",
                            fixtures::launch_note_rewrite_presets(),
                        )
                        .on_keep(move |txt| log.set(format!("Kept:{txt}"))),
                    )
                    .child(
                        AuiDataRecordsTable::new(cols, rows)
                            .on_row_press(move |id| log.set(format!("Row:{id}"))),
                    ),
            ),
        )
}

#[test]
fn controlled_v1_primitives_emit_domain_callbacks() {
    let mut cfg = EngineConfig::new(Root::of::<ControlledPrimitivesShowcase>());
    cfg.viewport = Size::new(px(1100.0), px(1200.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Log: Ready").unwrap();

    // 1. DiffTable controlled apply
    app.press("Rocky Road").unwrap();
    app.wait_for("Apply 2 changes").unwrap();
    app.press("Apply 2 changes").unwrap();
    app.wait_for("Log: Applied:[\"bubblegum\", \"pistachio\"]").unwrap();

    // 2. RecommendationCard controlled alternatives + accept
    app.press("Alternatives").unwrap();
    app.wait_for("Switch to Vanilla Madagascar").unwrap();
    app.press("Switch to Vanilla Madagascar").unwrap();
    app.press("Configure").unwrap();
    app.wait_for("Log: Accepted:vanilla-madagascar").unwrap();

    // 3. SelectionActions controlled preset + keep
    app.press("Shorten").unwrap();
    app.wait_for("Keep").unwrap();
    app.press("Keep").unwrap();
    app.wait_for("Log: Kept:Churn pistachio early Saturday so it firms before the afternoon rush.")
        .unwrap();

    // 4. Schema-driven AuiDataRecordsTable
    app.press("agent-router").unwrap();
    app.wait_for("Log: Row:svc-1").unwrap();
}
