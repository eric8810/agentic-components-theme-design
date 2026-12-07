# 组件规范 07 · 扩展组件蓝图（Foundational & Agentic Expansion Blueprint）

`beautiful-ui` 原仓库聚焦于展示 22 个标志性 Agent 原语，但要在真实产品（Vue、MyGo、GPUI、NSH）中落地完整应用，还需要补齐**通用基础控件（Track A）**与**新一代 Agent 高频原语（Track B）**。

本蓝图严格遵循 AUI 八大美学不变量与 Token 规则，预先定义这两大扩展簇的标准规格，供各端直接实现而无需各自拍脑袋设计。

---

## Track A · 通用基础控件补齐蓝图（Foundational Controls, Layer 1）

所有基础控件均消费与现有 11 个原子完全相同的表面、边框、圆角与动效令牌：

| 组件 ID | 解剖与默认样式令牌 | 高度 / 圆角 | 状态与无障碍契约 |
| --- | --- | --- | --- |
| `text-input` | `bg: surface.field`（或卡片内 `surface.surface`），`1px border.default`；前缀/后缀图标 `ink.tertiary`；文字 `13px ink.primary`，占位 `ink.tertiary` | `sm: 28px`, `md: 32px`, `lg: 36px` · `radius.control (8px)` | 聚焦时**无外置 outline**，改为 `border.strong` 或 `1px accent.default` 描边；错误态 `1px semantic.danger` + 下方 `11.5px danger` 提示 |
| `textarea` | 同 `text-input`，支持 `autoResize`（最小 2 行，超最大高度内部滚动），行高 `1.5` | `min-h: 68px` · `radius.control (8px)` | 同样遵守 IME `isComposing` 安全规则 |
| `select-menu` | 触发器：`bg: surface.surface` + `elevation.btn`（或紧凑检查器 `bg: surface.inset` + `elevation.hairline`）；弹层：`bg: surface.surface` + `elevation.raised` + `p: 4px` + 内部 **`GlideMenu`** | 触发器 `28/32px` (`radius.control`)；菜单 `radius.card (10px)`，行 `radius.chip (6px)` | `pop-in 180ms outStrong`；`↑/↓/Enter/Escape` 导航，选中项右侧显示 `13px check` |
| `checkbox` | 从 `RecordsTable` 抽离标准化：`18×18px`（紧凑 `16×16px`），未选 `bg: surface.surface` + `1px border.strong`；选中/半选 `bg: accent.default`（或审批卡深墨 `ink.primary`）+ 白勾/白横线 | `16px / 18px` · `radius.chip (6px)` | 按压 `scale(0.96)`，支持 `indeterminate` 半选态，`tick` 音效 |
| `radio-group` | 从 `ApprovalCard` 抽离：`16×16px` 圆形，未选 `inset 1.5px border.strong`；选中 `bg: ink.primary` + `6px` 中心 `ink.onPrimary` 圆点缩放弹入 | `16px` · `radius.pill` | `role="radiogroup"`，方向键移动并选中，`tick` 音效 |
| `dialog` | 遮罩 `overlay.scrim`（`fade-in 180ms`）；面板 `bg: surface.surface` + `elevation.overlay`；头部高 `44px`（下 `border.default`）+ 正文 `p: 16px` + 页脚 `opticalPadding.cardFooter`（最多 1 个实心按钮） | 最大宽 `440–640px` · `radius.window (14px)` / `modal (16px)` | `pop-in 220ms outStrong`；焦点陷阱（Focus Trap）、锁定背景滚动、`Escape` 关闭 |
| `sheet-drawer` | 边缘滑入面板（左/右/底），`bg: surface.page`，接触边 `1px border.default` + `elevation.overlay` | 侧栏 `320–420px`；底抽屉 `radius.modal` 顶圆角 | `280ms link` 滑入，用于移动端 `SidebarNav` 与 Artifact 检视 |
| `tabs` | 两种变体：`pill`（复用 `SegmentedControl` 或 `ChatComposer` 的 `surface.field` 胶囊）与 `underline`（底部 `2px accent` 或 `ink.primary` 滑动指示条） | 行高 `32px` · `radius.chip (6px)` | `role="tablist"`，键盘左右切换，平滑滑动指示器 |
| `tooltip` | 统一复用图表浮窗令牌：`bg: overlay.tooltipBg`，`ink: overlay.tooltipFg`，`1px overlay.tooltipBorder`，`elevation.overlay`，`11.5px` | `px: 8px py: 5px` · `radius.control (8px)` | 悬停延迟 `350ms` 淡入（同组连续悬停零延迟），支持快捷键微标（`⌘K`） |
| `toast-banner` | 悬浮轻提示：`bg: surface.surface`，`elevation.overlay`，前置 `6px` 或 `16px` 语义图标 + `13px` 单行文案 + 可选 `quiet` 撤销按钮 | 最小高 `36px` · `radius.card (10px)` | `fade-up 240ms outStrong`；`role="status"`（错误用 `alert`）；可自动消失且悬停暂停计时 |
| `scroll-area` | 细滚动条（滑块 `border.strong`，轨道透明），保留 `scrollbar-gutter: stable` 防抖动；支持边缘渐变遮罩（如侧栏底部渐隐） | 槽宽 `6px` · `radius.pill` | 原生 GPU 端仅在滚动或悬停时淡入细滑块 |
| `divider-skeleton` | `Divider`：`1px border.default`（弱分隔 `border.soft`）；`Skeleton`：`bg: surface.field` 叠低对比微光扫过（`1800ms linear`） | `1px` / 跟随目标圆角 | `reduced-motion` 下 Skeleton 退回静态 `surface.field` |

---

## Track B · 新一代 AI 原生扩展原语蓝图（Next-Gen Agent Primitives, Layer 2）

以下 10 个原语按真实 Coding / Research / Cowork / Multi-Agent 产品高频需求规划，全部遵循 AUI 架构：

### 1. `RichMarkdown`（流式富文本渲染器）
- **定位**：升级 `StreamingText` 正文能力，支持标题（H1–H3 仅用 `15/14/13.5px` + `500/600` 字重，拒绝超大博客式标题破坏对话节奏）、列表、引用块（左 `2px border.strong` + `ink.secondary`）、内联 `Chip` / `EntityChip` / `ValuePill` / `SourceChip`、紧凑表格与嵌套 `CodeBlock`。
- **流式防抖约束**：未闭合的代码围栏或 Markdown 表格须宽容解析，禁止半途闪烁原始 ` ``` ` 语法符号。

### 2. `TerminalStream`（实时命令执行与日志流）
- **定位**：扩展 `ToolChips` 中 `run` 类型的深度视图，展示实时 stdout/stderr。
- **解剖**：`radius.card`，头部高 `36px`（终端图标 + 等宽命令 + 运行中 `SpinnerRing` / 退出码 `StatusPill(green "0" | red "exit 1")` + 耗时 `tabular-nums` + 折叠/复制钮）；正文区 `bg: surface.inset`（高密度等宽 `12px leading-[1.55]`），ANSI 标准色映射至主题 `ink / accent / success / warning / danger`，默认限高 `240px` 并支持 Pin-to-Bottom 滚动。

### 3. `ArtifactViewer`（多版本产物检视窗格）
- **定位**：驻留 Harness 右侧 `360px` 或扩展工作区，承载 HTML/SVG 预览、文档草稿、图表或代码文件。
- **解剖**：顶部高 `44px` 工具栏（左标题 + `v1 / v2` 版本切换下拉；中 `SegmentedControl` 切换 `Preview / Source / Diff`；右复制、下载、全屏、关闭）；主体区依据模式分别渲染沙箱预览、`CodeBlock(Code)` 或 `CodeBlock(Diff)`。

### 4. `SubagentTree`（多 Agent 编排与子任务树）
- **定位**：用于 Swarm / 多子代理并行协作场景（如 Researcher + Coder + Reviewer）。
- **解剖**：延续 `ThinkingState` 的垂直 `1px border.default` 缩进树语法；每个子代理节点展示角色徽章（`Monogram` / 模型标签）+ 实时状态（`ProgressRing` / `LoadingState` 迷你波前 / 绿勾 / 红叉）+ 折叠摘要（步数、Token 消耗、耗时），点击展开该子代理独立的 `ToolChips` 或 `ThinkingState` 轨迹。

### 5. `FileTree`（工作区文件树）
- **定位**：代码/文档型 Agent 侧边导航或工作区左栏。
- **解剖**：基于 `GlideMenu`（`radius.chip` 滑块），缩进 `12px/层` + 极细 `1px border.soft` 缩进参考线，行高 `28px`；支持 Git / AI 修改状态圆点（新增 `success`、修改 `warning`、删除 `danger`）与受 Agent 正在编辑中的微弱扫光标记。

### 6. `CodeDiffEditor`（分栏 / 块级审阅 Diff 编辑器）
- **定位**：从 `CodeBlock(Diff)` 升级为面向代码修改审批的交互式 Hunk Diff 审阅器。
- **解剖**：支持 `Unified / Split` 切换；每个变更块（Hunk）顶部带 `Accept Hunk` / `Reject Hunk` 紧凑胶囊按钮（复用 `Button(xs)`），底部汇总已采纳文件数并触发批量写盘。

### 7. `MultimodalVoiceBar`（语音波形与多模态输入扩展）
- **定位**：增强 `PromptBar` 的语音对话、屏幕截图粘贴与图片/音频附件预览能力。
- **解剖**：附件条支持 `40×40px` 圆角 `6px` 图像缩略预览（悬停放大/删除）；实时语音对话态将输入区切换为声波振幅条（基于 `eq-bounce` 扩展为 12–24 根 `2px` 竖条）+ 实时转写字幕 `StreamText` + 红色 `End` 停止按钮。

### 8. `CitationInspector`（引用溯源检视器）
- **定位**：点击 `StreamingText` 中的内联 `SourceChip` 时，在右侧 Artifact 面板高亮定位原文段落。
- **解剖**：复用 `ContextCards` 卡片语言，增加匹配句高亮（`accent.tint`）、相关性得分 `Meter`（3 格柱）与“在原文档中打开”外链按钮。

### 9. `TokenBudgetMeter`（上下文窗口与成本仪表）
- **定位**：置于 `SidebarNav` 页脚或 `PromptBar` 折叠微标中，克制地传达上下文占用率。
- **解剖**：极细 `4px` 高胶囊进度条（`bg: surface.field`，填充色 `<70% ink.tertiary`、`70–90% semantic.warning`、`>90% semantic.danger`）+ 悬停 `Tooltip` 展示输入/输出/缓存 Token 与预估费用（全 `tabular-nums`）。

### 10. `PermissionPolicyCard`（工具权限与风险分级审批卡）
- **定位**：特化版 `ApprovalCard`，面向高危命令执行、文件删除或外部 API 写入。
- **解剖**：顶部风险分级胶囊（`Low: neutral`、`Medium: warning`、`High: danger`）+ 工具名与结构化参数预览（只读 `CodeBlock` 或 `TextRow`）+ 底部三态操作：`Deny`（`ghost`）、`Allow once`（`secondary`）、`Always allow for session`（`accent` 或 `primary`）。
