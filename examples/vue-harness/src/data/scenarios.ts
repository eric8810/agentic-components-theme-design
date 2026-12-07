export type ScenarioId =
  | "appeal"
  | "todos"
  | "workload"
  | "offboarding"
  | "find-ticket"
  | "suppliers"
  | "restock"
  | "edits"
  | "rewrite"
  | "surfer";

export type ScenarioMeta = {
  id: ScenarioId;
  prompt: string;
  beat: number;
  loadingVariant?: "Surfer";
  fullBleed?: boolean;
  paneTitle?: string;
  hasPane?: boolean;
  workspaceTitle?: string;
  hasWorkspace?: boolean;
};

export const SCENARIOS: Record<ScenarioId, ScenarioMeta> = {
  appeal: {
    id: "appeal",
    prompt: "Appeal my parking ticket — citation #A4471902.",
    beat: 500,
    paneTitle: "Agent",
    hasPane: true,
  },
  todos: {
    id: "todos",
    prompt: "What urgent to-dos need my attention this morning?",
    beat: 1100,
    paneTitle: "Tasks",
    hasPane: true,
  },
  workload: {
    id: "workload",
    prompt: "Prep a summary of my workload.",
    beat: 900,
  },
  offboarding: {
    id: "offboarding",
    prompt: "I need your approval before I off-board a supplier.",
    beat: 850,
  },
  "find-ticket": {
    id: "find-ticket",
    prompt: "There was a ticket about redesigning the flavor page — can you find it?",
    beat: 500,
    paneTitle: "Context",
    hasPane: true,
  },
  suppliers: {
    id: "suppliers",
    prompt: "Show me our supplier records.",
    beat: 700,
    workspaceTitle: "Suppliers",
    hasWorkspace: true,
  },
  restock: {
    id: "restock",
    prompt: "Draft the batch restock function.",
    beat: 500,
  },
  edits: {
    id: "edits",
    prompt: "Propose edits to the flavor list.",
    beat: 1000,
  },
  rewrite: {
    id: "rewrite",
    prompt: "Help me tighten this launch note.",
    beat: 700,
  },
  surfer: {
    id: "surfer",
    prompt:
      "Can you audit the launch plan—and put Subway Surfers underneath so my attention span stays on payroll?",
    beat: 18000,
    loadingVariant: "Surfer",
  },
};

const KEYWORDS: [ScenarioId, string[]][] = [
  ["appeal", ["appeal", "parking", "citation", "contest", "dispute", "fine", "browser"]],
  ["todos", ["todo", "to-do", "urgent", "morning", "attention", "task"]],
  ["workload", ["summary", "summarize", "workload", "overview", "recap", "digest"]],
  ["offboarding", ["approve", "approval", "off-board", "offboard", "confirm", "sign off"]],
  ["find-ticket", ["find", "search", "ticket", "where", "look up", "locate"]],
  ["suppliers", ["supplier", "records", "vendor", "table", "maker", "grid"]],
  ["restock", ["restock", "code", "function", "batch", "script", "reorder"]],
  ["edits", ["edit", "diff", "change", "propose", "update the", "flavor list"]],
  ["rewrite", ["rewrite", "tighten", "reword", "shorten", "note", "copy"]],
  ["surfer", ["subway", "surfer", "surfing", "attention span"]],
];

export function matchScenario(text: string): ScenarioId {
  const lower = text.toLowerCase();
  for (const [id, words] of KEYWORDS) {
    if (words.some((word) => lower.includes(word))) return id;
  }
  return "workload";
}

export const SUGGESTION_POOL: { id: ScenarioId; label: string }[] = [
  { id: "appeal", label: "Appeal my parking ticket" },
  { id: "suppliers", label: "Show me our supplier records" },
  { id: "todos", label: "What urgent to-dos need my attention this morning?" },
  { id: "workload", label: "Prep a summary of my workload" },
  { id: "find-ticket", label: "Find the ticket about the flavor page redesign" },
  { id: "restock", label: "Draft the batch restock function" },
  { id: "rewrite", label: "Tighten this launch note" },
];

export type SidebarRecent = {
  id: ScenarioId;
  label: string;
  prompt?: string;
};

export const RECENTS: SidebarRecent[] = [
  { id: "appeal", label: "Parking ticket appeal", prompt: SCENARIOS.appeal.prompt },
  { id: "suppliers", label: "Supplier records" },
  { id: "todos", label: "Urgent to-dos this morning" },
  { id: "find-ticket", label: "Flavor page ticket" },
  { id: "workload", label: "Workload summary" },
  { id: "offboarding", label: "Off-board a supplier" },
  { id: "restock", label: "Batch restock function" },
  { id: "edits", label: "Propose flavor edits" },
  { id: "surfer", label: "Subway surfing", prompt: SCENARIOS.surfer.prompt },
];

export const SPREADSHEET_VIEWS = [
  { name: "Main", color: "var(--aui-ink-3)", count: 60 },
  { name: "Gelato", color: "oklch(0.627 0.23 296.668)", count: 17 },
  { name: "Wholesale", color: "oklch(0.611 0.21 263.944)", count: 12 },
  { name: "Dairy-free", color: "oklch(0.671 0.118 219.351)", count: 9 },
] as const;

export type Msg =
  | { id: number; role: "user"; text: string }
  | { id: number; role: "assistant"; scenarioId: ScenarioId };

export type Chat = {
  id: number;
  title: string | null;
  messages: Msg[];
};
