//! Catalog metadata, 27-view page index, and shared specimen frame builders for the AUI NSH Gallery.

use aui_nsh::{
    AuiButtonSize, AuiButtonVariant, AuiIcon, AuiTagHue, aui_button, aui_icon_reactive,
    aui_surface_card, aui_tag_pill, use_aui_theme,
    theme::{RADIUS_CARD, RADIUS_CONTROL},
};
use nsh_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GalleryGroup {
    System,
    Controls,
    Conversation,
    Decisions,
    Artifacts,
    NextGen,
}

impl GalleryGroup {
    pub const ALL: &'static [GalleryGroup] = &[
        GalleryGroup::System,
        GalleryGroup::Controls,
        GalleryGroup::Conversation,
        GalleryGroup::Decisions,
        GalleryGroup::Artifacts,
        GalleryGroup::NextGen,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Controls => "Controls (Track A)",
            Self::Conversation => "Conversation",
            Self::Decisions => "Decisions",
            Self::Artifacts => "Artifacts & Shell",
            Self::NextGen => "Next-Gen (Track B)",
        }
    }

    pub const fn tag_hue(self) -> AuiTagHue {
        match self {
            Self::System => AuiTagHue::Purple,
            Self::Controls => AuiTagHue::Orange,
            Self::Conversation => AuiTagHue::Cyan,
            Self::Decisions => AuiTagHue::Amber,
            Self::Artifacts => AuiTagHue::Green,
            Self::NextGen => AuiTagHue::Magenta,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GalleryPage {
    // System (5)
    Overview,
    Foundations,
    Icons,
    Motion,
    Atoms,
    // Track A General Controls (3)
    FormsInputs,
    OverlaysFeedback,
    LayoutSurfaces,
    // Conversation & Reasoning (5)
    LoadingState,
    ThinkingState,
    StreamingText,
    ToolChips,
    PromptBar,
    // Decisions & Workflows (5)
    ApprovalCard,
    RecommendationCard,
    TaskRows,
    DiffTable,
    SelectionActions,
    // Artifacts & Workspace Shell (5)
    InsightCards,
    ContextCards,
    AgentScreen,
    RecordsTable,
    SidebarNav,
    // Track B Next-Gen Agent Primitives (4)
    MarkdownCitations,
    TerminalPermissions,
    WorkspaceCodeDiff,
    SwarmBudgetVoice,
}

impl GalleryPage {
    pub const ALL: &'static [GalleryPage] = &[
        Self::Overview,
        Self::Foundations,
        Self::Icons,
        Self::Motion,
        Self::Atoms,
        Self::FormsInputs,
        Self::OverlaysFeedback,
        Self::LayoutSurfaces,
        Self::LoadingState,
        Self::ThinkingState,
        Self::StreamingText,
        Self::ToolChips,
        Self::PromptBar,
        Self::ApprovalCard,
        Self::RecommendationCard,
        Self::TaskRows,
        Self::DiffTable,
        Self::SelectionActions,
        Self::InsightCards,
        Self::ContextCards,
        Self::AgentScreen,
        Self::RecordsTable,
        Self::SidebarNav,
        Self::MarkdownCitations,
        Self::TerminalPermissions,
        Self::WorkspaceCodeDiff,
        Self::SwarmBudgetVoice,
    ];

    pub const PRIMITIVES: &'static [GalleryPage] = &[
        Self::LoadingState,
        Self::ThinkingState,
        Self::StreamingText,
        Self::ToolChips,
        Self::PromptBar,
        Self::ApprovalCard,
        Self::RecommendationCard,
        Self::TaskRows,
        Self::DiffTable,
        Self::SelectionActions,
        Self::InsightCards,
        Self::ContextCards,
        Self::AgentScreen,
        Self::RecordsTable,
        Self::SidebarNav,
    ];

    pub const fn group(self) -> GalleryGroup {
        match self {
            Self::Overview | Self::Foundations | Self::Icons | Self::Motion | Self::Atoms => {
                GalleryGroup::System
            }
            Self::FormsInputs | Self::OverlaysFeedback | Self::LayoutSurfaces => {
                GalleryGroup::Controls
            }
            Self::LoadingState
            | Self::ThinkingState
            | Self::StreamingText
            | Self::ToolChips
            | Self::PromptBar => GalleryGroup::Conversation,
            Self::ApprovalCard
            | Self::RecommendationCard
            | Self::TaskRows
            | Self::DiffTable
            | Self::SelectionActions => GalleryGroup::Decisions,
            Self::InsightCards
            | Self::ContextCards
            | Self::AgentScreen
            | Self::RecordsTable
            | Self::SidebarNav => GalleryGroup::Artifacts,
            Self::MarkdownCitations
            | Self::TerminalPermissions
            | Self::WorkspaceCodeDiff
            | Self::SwarmBudgetVoice => GalleryGroup::NextGen,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Foundations => "Foundations",
            Self::Icons => "Icons",
            Self::Motion => "Motion & Overlays",
            Self::Atoms => "Atoms",
            Self::FormsInputs => "Forms & Inputs",
            Self::OverlaysFeedback => "Overlays & Feedback",
            Self::LayoutSurfaces => "Layout & Surfaces",
            Self::LoadingState => "LoadingState",
            Self::ThinkingState => "ThinkingState",
            Self::StreamingText => "StreamingText",
            Self::ToolChips => "ToolChips",
            Self::PromptBar => "PromptBar",
            Self::ApprovalCard => "ApprovalCard",
            Self::RecommendationCard => "RecommendationCard",
            Self::TaskRows => "TaskRows",
            Self::DiffTable => "DiffTable",
            Self::SelectionActions => "SelectionActions",
            Self::InsightCards => "InsightCards",
            Self::ContextCards => "ContextCards",
            Self::AgentScreen => "AgentScreen",
            Self::RecordsTable => "RecordsTable",
            Self::SidebarNav => "SidebarNav",
            Self::MarkdownCitations => "Markdown & Citations",
            Self::TerminalPermissions => "Terminal & Permissions",
            Self::WorkspaceCodeDiff => "Workspace & CodeDiff",
            Self::SwarmBudgetVoice => "Swarm, Budget & Voice",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Overview => {
                "Production crates/aui-nsh v1.0: 90 vector SVG icons, multi-theme AuiRoot, Track A controls, and 25 Agent primitives."
            }
            Self::Foundations => {
                "Multi-preset themes (Cool Slate Light/Dark, Warm Paper, High Contrast), 10 tag hues, radii (6/8/10/14px), and elevation stacks."
            }
            Self::Icons => {
                "All 90 normalized 24×24 semantic SVG vector icons rendered natively via Canvas with zero Unicode fallback glyphs."
            }
            Self::Motion => {
                "Display-refresh compositor springs, blur reveals, layout transitions, odometer digits, native Popover, and HoverCard overlays."
            }
            Self::Atoms => {
                "Foundational controls: buttons, icon buttons, switches, theme toggles, chips, pills, progress rings, equalizer, code blocks, and glide menus."
            }
            Self::FormsInputs => {
                "Track A production form controls: AuiField, AuiTextInput, AuiTextarea, AuiCheckbox, AuiRadioGroup, AuiSwitchControl, and AuiSelect/Combobox."
            }
            Self::OverlaysFeedback => {
                "Track A overlays & global feedback: AuiTabs (Pill/Underline), AuiDialog, AuiSheet (Left/Right/Bottom), AuiTooltip, AuiToastHost, and ⌘K CommandPalette."
            }
            Self::LayoutSurfaces => {
                "Track A workspace layout & structural micro-controls: draggable AuiSplitPane, AuiTextRow, AuiSkeleton, AuiDivider, AuiKbd, and AuiEmptyState."
            }
            Self::LoadingState => {
                "120fps pixel wavefront loaders (Drive, Dots, Orbit) and animated Canvas Surfer mini-scene with shimmering label & elapsed timer."
            }
            Self::ThinkingState => {
                "Staged reasoning traces (Steps, Reasoning, Search, Coding) with animated chevron, spring collapsible rail, and auto-collapse."
            }
            Self::StreamingText => {
                "55ms/word live prose reveal with inline domain citation pill, 4 vector actions, collapsible sources drawer, and follow-up chips."
            }
            Self::ToolChips => {
                "Stepped tool call log with icon↔chevron hover-swap, per-row trace expansion, and native floating HoverCard diff previews."
            }
            Self::PromptBar => {
                "Compact & tall hero prompt composers with native Popover attach/command/model menus, live voice equalizer, and tactile send."
            }
            Self::ApprovalCard => {
                "Multi-question agent decision flow with spring vertical slide, odometer digit counter, 480ms auto-advance, checkboxes, and summary bar."
            }
            Self::RecommendationCard => {
                "Actionable proposal card with inline alternatives switcher, confidence rationale, and Accept / Decline resolution state."
            }
            Self::TaskRows => {
                "Capsules (22px↔14px radius morph) and List execution rows with timed pending→failed→retry→done choreography and spinning rings."
            }
            Self::DiffTable => {
                "Proposed batch edit review table with per-row toggle checkboxes, deletion/addition pills, and live Apply N changes action."
            }
            Self::SelectionActions => {
                "Inline editorial rewrite surface with quick-action chips (Improve, Shorter, Longer, Formal, Casual), red/green diff preview, and Keep/Discard."
            }
            Self::InsightCards => {
                "3-page analytical summary deck with native Canvas dual-series line chart, highlights, next steps, and interactive follow-up triggers."
            }
            Self::ContextCards => {
                "Retrieved knowledge & RAG chunk cards with staggered fade-up entrance and 700ms delayed PDF/CSV source chip pop-in."
            }
            Self::AgentScreen => {
                "Live browser viewport transitioning Loading→Working with compositor-drifting cursor, fullscreen backdrop-blur viewer, and REC timer."
            }
            Self::RecordsTable => {
                "60-supplier interactive spreadsheet with view filters (All/Gelato/Wholesale/Dairy-free), column sorting, and AI Enrich column creation."
            }
            Self::SidebarNav => {
                "Persistent 224px↔52px animated navigation rail with x=26 icon alignment, native WorkspaceMenu Popover, glide hover pill, and live search."
            }
            Self::MarkdownCitations => {
                "Track B streaming-safe AuiMarkdown (nsh-base TextView + unclosed-fence repair + AuiCodeBlock) paired with AuiCitationInspector."
            }
            Self::TerminalPermissions => {
                "Track B AuiTerminalStream live execution console (Running / exit 0 / exit N) paired with risk-tiered AuiPermissionCard."
            }
            Self::WorkspaceCodeDiff => {
                "Track B workspace suite: AuiFileTree with Git/AI markers, AuiCodeDiffEditor (Unified/Split Hunk Review), and multi-version AuiArtifactViewer."
            }
            Self::SwarmBudgetVoice => {
                "Track B orchestration & multimodal suite: AuiSubagentTree swarm trace, AuiTokenBudgetMeter threshold bars, and 16-bar AuiMultimodalVoiceBar."
            }
        }
    }

    pub const fn icon(self) -> AuiIcon {
        match self {
            Self::Overview => AuiIcon::Compass,
            Self::Foundations => AuiIcon::Sliders,
            Self::Icons => AuiIcon::Sparkle,
            Self::Motion => AuiIcon::Bolt,
            Self::Atoms => AuiIcon::Layers,
            Self::FormsInputs => AuiIcon::Pencil,
            Self::OverlaysFeedback => AuiIcon::Bell,
            Self::LayoutSurfaces => AuiIcon::Columns,
            Self::LoadingState => AuiIcon::Refresh,
            Self::ThinkingState => AuiIcon::SparkleSoft,
            Self::StreamingText => AuiIcon::AlignLeft,
            Self::ToolChips => AuiIcon::Terminal,
            Self::PromptBar => AuiIcon::ChatBubble,
            Self::ApprovalCard => AuiIcon::CheckCircle,
            Self::RecommendationCard => AuiIcon::ArrowUpRight,
            Self::TaskRows => AuiIcon::Check,
            Self::DiffTable => AuiIcon::CodeBrackets,
            Self::SelectionActions => AuiIcon::Tone,
            Self::InsightCards => AuiIcon::ChartBar,
            Self::ContextCards => AuiIcon::FileText,
            Self::AgentScreen => AuiIcon::Globe,
            Self::RecordsTable => AuiIcon::TableGrid,
            Self::SidebarNav => AuiIcon::PanelLeft,
            Self::MarkdownCitations => AuiIcon::BookOpen,
            Self::TerminalPermissions => AuiIcon::ShieldAlert,
            Self::WorkspaceCodeDiff => AuiIcon::FolderOpen,
            Self::SwarmBudgetVoice => AuiIcon::GitBranch,
        }
    }

    pub const fn is_wide(self) -> bool {
        matches!(
            self,
            Self::Overview | Self::Icons | Self::RecordsTable | Self::WorkspaceCodeDiff
        )
    }

    pub const fn supports_replay(self) -> bool {
        !matches!(
            self,
            Self::Overview
                | Self::Foundations
                | Self::Icons
                | Self::Atoms
                | Self::FormsInputs
                | Self::OverlaysFeedback
                | Self::LayoutSurfaces
        )
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&p| p == self).unwrap_or(0)
    }

    pub fn prev(self) -> Self {
        let i = self.index();
        let len = Self::ALL.len();
        Self::ALL[(i + len - 1) % len]
    }

    pub fn next(self) -> Self {
        let i = self.index();
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// Page heading + description block at the top of each gallery section.
pub fn page_intro(page: GalleryPage, dark: Signal<bool>) -> View {
    let ctx = use_aui_theme();
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    text(page.title())
                        .text_size(px(22.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                )
                .child(aui_tag_pill(
                    page.group().label(),
                    page.group().tag_hue(),
                    dark,
                )),
        )
        .child(
            text(page.subtitle())
                .text_size(px(13.5))
                .style_with(move |s| s.text_color(ctx.palette().ink_2)),
        )
}

/// Framed showcase stage wrapping a live component specimen on a subtle canvas well.
pub fn specimen_frame(
    title: impl Into<String>,
    caption: impl Into<String>,
    controls: Option<AnyElement>,
    body: impl IntoElement,
    _dark: Signal<bool>,
) -> View {
    let ctx = use_aui_theme();
    let title_s = title.into();
    let caption_s = caption.into();

    let mut header = view()
        .w_full()
        .px(px(14.0))
        .py(px(10.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .style_with(move |s| s.border_color(ctx.palette().line))
        .child(
            view()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    text(title_s)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                )
                .child(
                    text(caption_s)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                ),
        );

    if let Some(ctrl) = controls {
        header = header.child(ctrl);
    }

    aui_surface_card()
        .w_full()
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header)
        .child(
            view()
                .w_full()
                .p(px(22.0))
                .style_with(move |s| s.bg(ctx.palette().inset))
                .child(body),
        )
}

/// Small segmented option selector pill group for variant/mode controls in specimen headers.
pub fn segmented_control<T: Copy + PartialEq + 'static>(
    options: &[(&'static str, T)],
    selected: Signal<T>,
    _dark: Signal<bool>,
) -> View {
    view().child(aui_nsh::AuiSegmentedControl::new(selected, options.to_vec()))
}

/// Compact inline label + status callout showing live component events (callbacks).
pub fn event_callout(label: impl Into<String>, value: Signal<String>, dark: Signal<bool>) -> View {
    let ctx = use_aui_theme();
    let prefix = label.into();
    view()
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(RADIUS_CONTROL))
        .border_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(p.surface).border_color(p.line)
        })
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(aui_icon_reactive(AuiIcon::Terminal, 13.0, move || {
                    ctx.palette().ink_3
                }))
                .child(
                    text(prefix)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                )
                .child(dynamic(move || {
                    text(value.get())
                        .text_size(px(12.0))
                        .font_family("JetBrains Mono, ui-monospace, monospace")
                        .style_with(move |s| s.text_color(ctx.palette().ink))
                })),
        )
        .child(aui_button(
            "Clear",
            AuiButtonVariant::Ghost,
            AuiButtonSize::Xs,
            dark,
            move || value.set("Waiting for interaction…".to_string()),
        ))
}
