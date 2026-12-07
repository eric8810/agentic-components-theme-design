//! Scenarios, keyword routing, suggestion pool, recent threads, and spreadsheet views
//! matching `examples/vue-harness/src/data/scenarios.ts` 1:1.

use aui_nsh::{AuiIcon, AuiTagHue, SidebarRecentItem, motion::scenario_beat_ms};
use nsh_core::prelude::{Hsla, hsla};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScenarioId {
    Appeal,
    Todos,
    Workload,
    Offboarding,
    FindTicket,
    Suppliers,
    Restock,
    Edits,
    Rewrite,
    Surfer,
    DeployMigration,
    ReviewDiff,
}

impl ScenarioId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Appeal => "appeal",
            Self::Todos => "todos",
            Self::Workload => "workload",
            Self::Offboarding => "offboarding",
            Self::FindTicket => "find-ticket",
            Self::Suppliers => "suppliers",
            Self::Restock => "restock",
            Self::Edits => "edits",
            Self::Rewrite => "rewrite",
            Self::Surfer => "surfer",
            Self::DeployMigration => "deploy-migration",
            Self::ReviewDiff => "review-diff",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "appeal" => Self::Appeal,
            "todos" => Self::Todos,
            "workload" => Self::Workload,
            "offboarding" => Self::Offboarding,
            "find-ticket" => Self::FindTicket,
            "suppliers" => Self::Suppliers,
            "restock" => Self::Restock,
            "edits" => Self::Edits,
            "rewrite" => Self::Rewrite,
            "surfer" => Self::Surfer,
            "deploy-migration" => Self::DeployMigration,
            "review-diff" => Self::ReviewDiff,
            _ => Self::Workload,
        }
    }

    pub const fn default_prompt(self) -> &'static str {
        match self {
            Self::Appeal => "Appeal my parking ticket — citation #A4471902.",
            Self::Todos => "What urgent to-dos need my attention this morning?",
            Self::Workload => "Prep a summary of my workload.",
            Self::Offboarding => "I need your approval before I off-board a supplier.",
            Self::FindTicket => "There was a ticket about redesigning the flavor page — can you find it?",
            Self::Suppliers => "Show me our supplier records.",
            Self::Restock => "Draft the batch restock function.",
            Self::Edits => "Propose edits to the flavor list.",
            Self::Rewrite => "Help me tighten this launch note.",
            Self::Surfer => "Can you audit the launch plan—and put Subway Surfers underneath so my attention span stays on payroll?",
            Self::DeployMigration => "Run the cold-chain schema migration and verify the test suite.",
            Self::ReviewDiff => "Review the v1.0 multi-theme diff across crates/aui-nsh.",
        }
    }

    pub fn beat_ms(self) -> u64 {
        match self {
            Self::DeployMigration | Self::ReviewDiff => 420,
            _ => scenario_beat_ms(self.as_str()),
        }
    }

    pub const fn pane_title(self) -> Option<&'static str> {
        match self {
            Self::Appeal => Some("Agent"),
            Self::Todos => Some("Tasks"),
            Self::FindTicket => Some("Context"),
            Self::DeployMigration => Some("Swarm"),
            Self::ReviewDiff => Some("Workspace"),
            _ => None,
        }
    }

    pub const fn is_workspace(self) -> bool {
        matches!(self, Self::Suppliers)
    }

    pub const fn icon(self) -> AuiIcon {
        match self {
            Self::Appeal => AuiIcon::Globe,
            Self::Suppliers => AuiIcon::TableGrid,
            Self::Todos => AuiIcon::CheckCircle,
            Self::FindTicket => AuiIcon::Search,
            Self::Restock => AuiIcon::CodeBrackets,
            Self::Rewrite => AuiIcon::Pencil,
            Self::Edits => AuiIcon::Layers,
            Self::Offboarding => AuiIcon::Users,
            Self::Surfer => AuiIcon::Bolt,
            Self::Workload => AuiIcon::ChartBar,
            Self::DeployMigration => AuiIcon::ShieldAlert,
            Self::ReviewDiff => AuiIcon::FolderOpen,
        }
    }
}

pub fn match_scenario(text: &str) -> ScenarioId {
    let lower = text.to_lowercase();
    let rules: &[(ScenarioId, &[&str])] = &[
        (ScenarioId::DeployMigration, &["migrate", "migration", "deploy", "terminal", "permission", "sqlx", "swarm"]),
        (ScenarioId::ReviewDiff, &["review", "theme diff", "hunk", "patch", "aui-nsh", "code diff"]),
        (ScenarioId::Appeal, &["appeal", "parking", "citation", "contest", "dispute", "fine", "browser"]),
        (ScenarioId::Todos, &["todo", "to-do", "urgent", "morning", "attention", "task"]),
        (ScenarioId::Workload, &["summary", "summarize", "workload", "overview", "recap", "digest"]),
        (ScenarioId::Offboarding, &["approve", "approval", "off-board", "offboard", "confirm", "sign off"]),
        (ScenarioId::FindTicket, &["find", "search", "ticket", "where", "look up", "locate"]),
        (ScenarioId::Suppliers, &["supplier", "records", "vendor", "table", "maker", "grid"]),
        (ScenarioId::Restock, &["restock", "code", "function", "batch", "script", "reorder"]),
        (ScenarioId::Edits, &["edit", "diff", "change", "propose", "update the", "flavor list"]),
        (ScenarioId::Rewrite, &["rewrite", "tighten", "reword", "shorten", "note", "copy"]),
        (ScenarioId::Surfer, &["subway", "surfer", "surfing", "attention span"]),
    ];
    for &(id, kws) in rules {
        if kws.iter().any(|k| lower.contains(k)) {
            return id;
        }
    }
    ScenarioId::Workload
}

pub const SUGGESTION_POOL: &[(ScenarioId, &str)] = &[
    (ScenarioId::Appeal, "Appeal my parking ticket"),
    (ScenarioId::Suppliers, "Show me our supplier records"),
    (ScenarioId::Todos, "What urgent to-dos need my attention this morning?"),
    (ScenarioId::Workload, "Prep a summary of my workload"),
    (ScenarioId::FindTicket, "Find the ticket about the flavor page redesign"),
    (ScenarioId::Restock, "Draft the batch restock function"),
    (ScenarioId::Rewrite, "Tighten this launch note"),
];

pub fn sidebar_recents() -> Vec<SidebarRecentItem> {
    vec![
        ("appeal", "Parking ticket appeal"),
        ("suppliers", "Supplier records"),
        ("todos", "Urgent to-dos this morning"),
        ("find-ticket", "Flavor page ticket"),
        ("workload", "Workload summary"),
        ("offboarding", "Off-board a supplier"),
        ("restock", "Batch restock function"),
        ("edits", "Propose flavor edits"),
        ("deploy-migration", "Deploy schema migration"),
        ("review-diff", "Review v1.0 theme diff"),
        ("surfer", "Subway surfing"),
    ]
    .into_iter()
    .map(|(id, label)| SidebarRecentItem {
        id: id.to_string(),
        label: label.to_string(),
    })
    .collect()
}

pub struct SpreadsheetViewTab {
    pub name: &'static str,
    pub count: usize,
    pub dot: Hsla,
}

pub fn spreadsheet_views(ink_3: Hsla) -> [SpreadsheetViewTab; 4] {
    [
        SpreadsheetViewTab { name: "Main", count: 60, dot: ink_3 },
        SpreadsheetViewTab { name: "Gelato", count: 17, dot: AuiTagHue::Purple.base_color() },
        SpreadsheetViewTab { name: "Wholesale", count: 12, dot: hsla(0.61, 0.72, 0.56, 1.0) },
        SpreadsheetViewTab { name: "Dairy-free", count: 9, dot: AuiTagHue::Cyan.base_color() },
    ]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatMsg {
    User { id: usize, text: String },
    Assistant { id: usize, scenario: ScenarioId },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatThread {
    pub id: usize,
    pub title: Option<String>,
    pub messages: Vec<ChatMsg>,
}
