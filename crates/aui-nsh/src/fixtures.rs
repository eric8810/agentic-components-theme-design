//! Demo fixtures (`#[cfg(feature = "fixtures")]`) separated from core production primitives.
//!
//! Enables Storybook / Gallery / Harness showcases without bloating production apps.

use crate::{
    icons::AuiIcon,
    primitives::builders::{
        AuiDiffKind, AuiDiffRow, AuiRecommendationOption, AuiRewritePreset, AuiTableRow,
    },
};

pub fn menu_cleanup_diff_rows() -> Vec<AuiDiffRow> {
    vec![
        AuiDiffRow::new("rocky", "Rocky Road", "Classic", "aurora-scoops", AuiDiffKind::Removed),
        AuiDiffRow::new("bubblegum", "Bubblegum", "Retro", "kumo-creamery", AuiDiffKind::Removed),
        AuiDiffRow::new("mint", "Mint Chip", "Classic", "maple-orbit", AuiDiffKind::Unchanged),
        AuiDiffRow::new("pistachio", "Sicilian Pistachio", "Artisan", "bronte-orchards", AuiDiffKind::Added),
    ]
}

pub fn restock_recommendation_options() -> Vec<AuiRecommendationOption> {
    vec![
        AuiRecommendationOption::new("cone-king", "Reorder from Cone King · 7-day lead")
            .rationale("Covers projected weekend demand while keeping freezer headroom above 18%.")
            .confidence(3, "High confidence")
            .cta("Accept")
            .entity("Cone King")
            .value_pill("7-day lead"),
        AuiRecommendationOption::new("vanilla-madagascar", "Switch to Vanilla Madagascar")
            .rationale("Higher gross margin (+6.2 pts), requires cold-chain carrier verification.")
            .confidence(2, "Needs review")
            .cta("Configure")
            .entity("Madagascar Direct")
            .value_pill("+6.2 pts"),
        AuiRecommendationOption::new("full-restock", "Full restock across every SKU")
            .rationale("Unthrottled batch order across all 12 active flavors.")
            .confidence(0, "No signal")
            .cta("Accept full restock"),
    ]
}

pub fn launch_note_rewrite_presets() -> Vec<AuiRewritePreset> {
    vec![
        AuiRewritePreset::new(
            "Improve",
            "Churn pistachio first thing Saturday so the batch fully firms before the afternoon rush.",
        )
        .icon(AuiIcon::Sparkle),
        AuiRewritePreset::new(
            "Shorten",
            "Churn pistachio early Saturday so it firms before the afternoon rush.",
        )
        .icon(AuiIcon::Shorten),
        AuiRewritePreset::new(
            "Change tone",
            "Kick off Saturday with pistachio — it'll set nicely before the afternoon crowd.",
        )
        .icon(AuiIcon::Tone),
        AuiRewritePreset::new(
            "Fix grammar",
            "Churn pistachio first thing on Saturday so the batch firms up before the afternoon rush.",
        )
        .icon(AuiIcon::Grammar),
    ]
}

pub fn sample_data_records() -> (Vec<&'static str>, Vec<AuiTableRow>) {
    let cols = vec!["Service", "Region", "Latency", "Status"];
    let rows = vec![
        AuiTableRow::new("svc-1", vec!["agent-router", "us-west-2", "18 ms", "Healthy"], "Core")
            .tags(vec!["Core", "Low-latency"]),
        AuiTableRow::new("svc-2", vec!["tool-sandbox", "eu-central-1", "42 ms", "Healthy"], "Runtime")
            .tags(vec!["Runtime", "Isolated"]),
        AuiTableRow::new("svc-3", vec!["vector-index", "us-east-1", "9 ms", "Healthy"], "Retrieval")
            .tags(vec!["Retrieval", "Core"]),
        AuiTableRow::new("svc-4", vec!["audit-ledger", "ap-northeast-1", "64 ms", "Degraded"], "Security")
            .tags(vec!["Security"]),
    ];
    (cols, rows)
}
