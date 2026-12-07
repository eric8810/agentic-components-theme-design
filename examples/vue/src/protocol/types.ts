export type Tone = "neutral" | "accent" | "success" | "warning" | "danger";

export interface TraceRow {
  id: string;
  primary: string;
  secondary?: string;
  mono?: boolean;
  status: "running" | "done";
  add?: number;
  del?: number;
}

export interface CitationSource {
  id: string;
  name: string;
  domain: string;
  href: string;
  color: string;
}

export interface ToolCallItem {
  id: string;
  kind: "think" | "write" | "run" | "read";
  label: string;
  chip: string;
  monoChip?: boolean;
  detail: { text: string; tone?: "add" | "default" }[];
}

export interface FileDiffSummary {
  path: string;
  add: number;
  del: number;
  lines: { text: string; tone: "ctx" | "add" | "del" }[];
}

export interface ApprovalQuestion {
  id: string;
  prompt: string;
  mode: "single" | "multiple";
  options: string[];
}

export interface TaskItem {
  id: string;
  label: string;
  metric: string;
  step?: number;
  status: "pending" | "running" | "failed" | "completed";
  details: { label: string; meta: string }[];
}
