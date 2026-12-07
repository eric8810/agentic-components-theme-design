# 03 · Agent 数据与事件契约标准（Agent UI Protocol）

为确保在 **Vue、MyGo、GPUI、NSH** 等不同语言与渲染引擎中实现的组件不仅“视觉一致”，还能**无缝对接同一套 Agent 后端**，AUI 定义了一套与传输层解耦的 **Agent 数据结构与流式事件协议**。

机器可读 Schema：[`schemas/agent-protocol.schema.json`](../schemas/agent-protocol.schema.json)。

---

## 1. 分层解耦原则：渲染层只认标准化事件与块模型

```mermaid
flowchart LR
  B["Agent 后端<br/>(LLM / MCP / LangGraph / Go·Rust Agent)"] -->|"SSE / WS / gRPC / In-Process Channel"| N["Protocol Adapter<br/>(归一化为 StreamEvent)"]
  N --> S["Thread & Turn Store<br/>(不可变块列表 AgentTurn[])"]
  S --> P["AUI Primitives<br/>(纯渲染 + 意图事件回调)"]
  P -->|"UserAction (Prompt / Approval / DiffApply)"| B
```

- **原语不直接发网络请求**：所有组件仅接收结构化数据（Props / Model）并向外发射语义意图回调（如 `onSubmitted`、`onApplyDiff`、`onFollowUp`）。
- **演示态（Demo Mode）与生产态（Live Mode）严格分离**：原 `beautiful-ui` 组件自带内部定时脚本用于展示，AUI 标准要求生产实现默认处于**受控/外部驱动模式（Controlled / Event-Driven）**，计时动画与自动推进不得写死在组件内部。

---

## 2. 轮次生命周期状态机（Turn Lifecycle）

每个 Assistant 轮次（`AgentTurn`）遵循统一状态流转：

```mermaid
stateDiagram-v2
  [*] --> queued
  queued --> thinking: 首个状态/思考事件到达
  thinking --> executing: 发起工具调用或任务
  executing --> awaiting_approval: 需要人工确认/决策
  awaiting_approval --> executing: 用户提交 ApprovalResponse
  thinking --> streaming: 推理结束开始输出正文
  executing --> streaming: 工具执行完毕进入汇总
  streaming --> completed: 收到 text.done / turn.status(completed)
  thinking --> failed: 异常中止
  executing --> failed: 工具致命错误
  streaming --> cancelled: 用户中止生成
```

---

## 3. 事件流 → 组件原语映射表（Event-to-Primitive Binding）

| 事件类型 / 块类型 | 绑定原语组件 | 渲染语义与状态行为 |
| --- | --- | --- |
| `turn.status` (`queued` / `thinking`) | `LoadingState` | 显示 3×3 像素波前 + 扫光标签 + 等宽实时计时器；有实际内容块到达后平滑替换 |
| `trace.upsert` / `block.kind = "thinking"` | `ThinkingState` | `status: "active"` 时自动展开并扫光；`status: "settled"` 时展示耗时并可自动收起，仍允许用户手动重展 |
| `text.delta` + `text.done` / `block.kind = "text"` | `StreamingText` + `StreamText` | 逐词/逐字符流入，末尾带 6 字符柔焦尾迹与实心光标；`citationRef` 即时插入内联来源芯片；`text.done` 后淡入操作栏、来源列表与 Follow-ups |
| `tool.upsert` / `block.kind = "tool-run"` | `ToolChips` | 汇总工具调用计数，每条工具行可展开查看输出日志；若含 `diffs`，底部渲染文件增删芯片与悬浮 Diff 预览 |
| `approval.requested` / `block.kind = "approval"` | `ApprovalCard` | 阻塞式内嵌多题表单，单选自动推进、多选手动确认；提交后收敛为绿色确认 Pill 并将 `ApprovalResponse` 回传后端 |
| `block.kind = "recommendation"` | `RecommendationCard` | 展示 3 格置信度条、主推荐文案（可嵌 `EntityChip` / `ValuePill`）、可展开备选抽屉与主 CTA |
| `task.upsert` / `block.kind = "tasks"` | `TaskRows` | 动态更新任务状态：`pending`（静环序号）→ `running`（旋转环）→ `failed`（红叉 + 重试旋钮）→ `completed`（绿勾 + 完成 Pill） |
| `block.kind = "context-chunks"` | `ContextCards` | 展示 RAG/记忆检索片段总数与卡片流，附带格式微标（PDF/CSV/MD）与来源外链芯片 |
| `block.kind = "diff-table"` | `DiffTable` | 表格级新增/删除提议，支持按行勾选包含或排除，底部实时汇总增删数量并触发批量应用 |
| `block.kind = "code"` | `CodeBlock` | 渲染带行号源码视图（可复制）或带旧/新行号、3px 边条、词级增删高亮的 Unified Diff 视图 |
| `block.kind = "agent-screen"` | `AgentScreen` | 远程浏览器/桌面画面缩略卡片（连接中/运行中/录制中），支持全屏展开与“示教录制”回传 |
| `pane.open` (`mode: "side-pane"`) | Harness 右侧 Artifact Pane | 立即占位右侧 `360px` 面板，未就绪前展示 `LoadingState`，就绪后淡入上下文/任务/浏览器视图 |
| `pane.open` (`mode: "workspace-main"`) | Harness Workspace Mode | 将主窗格切换为全屏活数据视图（如 `RecordsTable`），对话流自动停靠至右侧 `400px` 辅助栏 |

---

## 4. 双向人机协同动作（Upstream User Intents）

所有来自 UI 组件的用户决策通过统一的 `UserIntent` 信封回传给 Agent 后端：

| Intent Type | 触发源组件 | 核心载荷（Payload） |
| --- | --- | --- |
| `prompt.submit` | `PromptBar` / `ChatComposer` | `{ text, modelId, command?, mentions[], attachments[] }` |
| `prompt.followup` | `StreamingText` / `InsightCards` | `{ text, sourceTurnId, index }` |
| `approval.submit` | `ApprovalCard` | `{ requestId, answers: Record<questionId, { selectedOptionIds, customText? }> }` |
| `approval.dismiss` | `ApprovalCard` | `{ requestId }` |
| `recommendation.accept` | `RecommendationCard` | `{ recommendationId, selectedOptionKey }` |
| `diff.apply` | `DiffTable` | `{ proposalId, includedRowIds[], excludedRowIds[] }` |
| `selection.rewrite` | `SelectionActions` | `{ selectionRange, originalText, actionId, customInstruction? }` |
| `selection.resolve` | `SelectionActions` | `{ editId, decision: "keep" | "discard" | "retry" }` |
| `table.enrich_column` | `RecordsTable` | `{ columnKey, propertyType, toolKind, grounding, inputColumns[], prompt }` |
| `inspector.finetune` | `FineTuneCard` | `{ targetId, layoutMode, values: Record<string, number>, typeValue }` |
| `screen.teach_toggle` | `AgentScreen` | `{ sessionId, action: "start_recording" | "stop_recording" }` |
| `message.feedback` | `StreamingText` | `{ turnId, blockId, action: "copy" | "retry" | "thumbs_up" | "thumbs_down" }` |

---

## 5. 流式揭示与布局稳定规范（Streaming & Reflow Discipline）

1. **网络分片与视觉帧率解耦**：
   - LLM 的网络 Token 往往成批突发到达。UI 渲染层应内置轻量级缓冲队列（如 `StreamText` 约 `2 chars / 9ms` 或 `1 word / 34–55ms`），将抖动的网络包平滑为恒速字符流；当缓冲区积压超过阈值（如 > 80 字符）时动态加速追平，不人为拖慢长回复。
2. **先落字、后展卡片（Sequential Artifact Reveal）**：
   - 同一轮次中，引导说明文本与后续结构化 Artifact 之间保持自然阅读顺序：引导文本流式结束后再以 `fade-up` 揭示 Artifact，避免卡片在文字还在顶部生成时过早弹出抢夺视线。
3. **无闪烁高度测量**：
   - 多步切换容器（如 `ApprovalCard`）在首次挂载前仅渲染当前激活步骤并完成高度测量，避免首帧闪现全栈高度再突然收缩。
4. **多语言数据结构对齐示例**：
   - **TypeScript / Vue**：直接由 `agent-protocol.schema.json` 生成 discriminated union 类型。
   - **Go (MyGo)**：采用 `EventType string` + 强类型子结构指针（或 interface）通过 `chan StreamEvent` 推送到 UI 状态树。
   - **Rust (GPUI / NSH)**：使用 `#[derive(Serialize, Deserialize)] #[serde(tag = "type")] pub enum StreamEvent { ... }` 配合 GPUI `Entity<ThreadState>` 触发 `cx.notify()`。
