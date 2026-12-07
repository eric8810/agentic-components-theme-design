# Agentic UI Standard（AUI）— 跨平台 AI 原生主题与组件标准体系

> 基于 [Beautiful UI](https://www.beautifului.dev/)（[slev12397/beautiful-ui](https://github.com/slev12397/beautiful-ui)，MIT）的视觉与交互设计反向提炼并升维而成。  
> 目标：沉淀一套**机器可读、语言无关、渲染引擎无关、可持续扩展**的主题与 AI 原生组件标准，支持在 **Web（Vue / CSS / Tailwind）**、**Go（MyGo Native GPU）**、**Rust（GPUI / gpui-component）** 及 **Rust NSH（Desktop / Mobile / Web / TUI）** 等多端一致实现与持续演进。

---

## 架构总览

```mermaid
flowchart TB
  subgraph Machine["机器可读权威层（Single Source of Truth）"]
    T["tokens/*.tokens.json<br/>W3C DTCG 令牌 (OKLCH + sRGB Hex + HSLA + Native Fallbacks)"]
    S["schemas/*.schema.json<br/>主题校验 · 组件 Manifest · Agent UI 流式协议"]
  end
  subgraph Specs["人类与 AI 规范层（spec/）"]
    P["01 设计哲学 · 02 主题与令牌 · 03 Agent 协议 · 04 组件架构 · 05 可扩展元规范"]
    C["spec/components/01~07<br/>11 原子 + GlideMenu · 21 核心原语 · Harness 壳层 · 22 扩展组件蓝图"]
  end
  subgraph Adapters["跨语言 / 跨引擎映射层（adapters/）"]
    M["cross-platform-matrix.md<br/>能力分级与降级总表"]
    V["vue-web.md<br/>Vue 3 · CSS Vars / Tailwind v4"]
    G["go-mygo.md<br/>Go · MyGo Native GPU (ui.Oklch)"]
    R["rust-gpui-nsh.md<br/>Rust · GPUI (Hsla) & NSH (Desktop/Mobile/TUI)"]
  end
  Machine --> Specs --> Adapters
```

---

## 仓库目录索引

### 1. 机器可读设计令牌（`tokens/`，W3C DTCG 格式）
| 文件 | 说明 |
| --- | --- |
| [`tokens/core.tokens.json`](./tokens/core.tokens.json) | 平台无关几何与物理令牌：4px 间距、5 组光学内边距、紧凑圆角阶梯（`6/8/10/14/9999`）、Inter+JetBrains Mono 排版、缓动曲线与动效、Z-Index、图标度量、可选触感音效 |
| [`tokens/theme.light.tokens.json`](./tokens/theme.light.tokens.json) | 默认浅色主题 `Cool Slate Light`（完整 OKLCH + sRGB Hex + 归一化 HSLA `[0..1]`） |
| [`tokens/theme.dark.tokens.json`](./tokens/theme.dark.tokens.json) | 默认深色主题 `Cool Slate Dark`（完整 OKLCH + sRGB Hex + 归一化 HSLA `[0..1]`） |
| [`tokens/palette.tags.tokens.json`](./tokens/palette.tags.tokens.json) | 10 色标签基色 + 3 色工作流状态 + 节点色及浅/深色动态混色推导公式 |
| [`tokens/shadows.tokens.json`](./tokens/shadows.tokens.json) | 7 级海拔阴影栈（含 `shadow-plugin` 平滑叠层、深色白高光外环及原生 1–2 层 GPU 降级定义） |
| [`tokens/icons.tokens.json`](./tokens/icons.tokens.json) | **90 个统一 24×24 语义矢量图标资产**（归一化标准 SVG `d` 路径，Web/NSH/MyGo 共享零 Unicode 占位符） |
| [`tokens/motion.tokens.json`](./tokens/motion.tokens.json) | **原生合成器动效与分镜故事板令牌**（7 组物理弹簧、5 条贝塞尔曲线、波前延迟矩阵、首页 4 拍与 10 场景节拍） |

### 2. 机器可读契约（`schemas/`，JSON Schema Draft 2020-12）
| 文件 | 说明 |
| --- | --- |
| [`schemas/theme.schema.json`](./schemas/theme.schema.json) | 多主题校验契约（约束任何新建/衍生主题的语义色完备性与多色空间扩展字段） |
| [`schemas/icons.schema.json`](./schemas/icons.schema.json) | 矢量图标目录校验契约 |
| [`schemas/motion.schema.json`](./schemas/motion.schema.json) | 弹簧、缓动与分镜故事板校验契约 |
| [`schemas/component-manifest.schema.json`](./schemas/component-manifest.schema.json) | 组件宣言契约（约束新组件的层级、解剖、令牌消费、状态机、无障碍与跨端降级声明） |
| [`schemas/agent-protocol.schema.json`](./schemas/agent-protocol.schema.json) | 框架无关的 Agent 数据与流式事件协议（`StreamEvent`、`AgentTurn`、`ContentBlock`、HITL 审批与工具调用） |

### 3. 核心规范文档（`spec/`）
| 文件 | 内容覆盖 |
| --- | --- |
| [`spec/01-design-philosophy.md`](./spec/01-design-philosophy.md) | 八大美学不变量、冷灰蓝表面海拔阶梯（含浅/深反转规律）、触感物理与微反馈原则 |
| [`spec/02-theme-and-tokens.md`](./spec/02-theme-and-tokens.md) | 三层令牌架构、完整色表、动态混色算法、阴影/边框降级、排版、动效与原子切换、平台无关图标契约、多主题衍生规则 |
| [`spec/03-agent-protocol.md`](./spec/03-agent-protocol.md) | 轮次生命周期状态机、流式事件到原语映射、双向人机协同意图、流式揭示防抖规范 |
| [`spec/04-component-architecture.md`](./spec/04-component-architecture.md) | 四层组件依赖金字塔、标准规范模板、统一状态词汇表、四级跨端能力模型与无障碍底线 |
| [`spec/05-extensibility-meta-spec.md`](./spec/05-extensibility-meta-spec.md) | **可扩展元规范**：新组件分层决策树、12 条准入检查清单、Manifest 范例、新主题工作流、给 AI Coding Agent 的标准扩展指令 |
| [`spec/06-aui-nsh-production-design.md`](./spec/06-aui-nsh-production-design.md) | **`crates/aui-nsh` v1.0 生产化与组件体系扩展设计**：`nsh-base` Headless × AUI 皮肤架构、`AuiRoot` 多主题、Fluent Builder 规范、Cargo Feature 裁剪与全量 Track A/B 路线图 |

### 4. 分组组件标准（`spec/components/`）
| 文件 | 覆盖组件清单 |
| --- | --- |
| [`spec/components/01-atoms.md`](./spec/components/01-atoms.md) | **11 原子 + 行为原语**：`Button`、`Chip`、`Monogram`/`EntityChip`、`ValuePill`、`StatusPill`、`ProgressRing`、`SegmentedControl`（+ `ThemeToggle`）、`Switch`、`Shimmer`、`StreamText`、`TextRow`、`GlideMenu` |
| [`spec/components/02-agent-conversation.md`](./spec/components/02-agent-conversation.md) | **对话与 HITL 原语（6）**：`LoadingState`、`ThinkingState`、`StreamingText`、`ApprovalCard`、`RecommendationCard`、`SelectionActions` |
| [`spec/components/03-agent-execution.md`](./spec/components/03-agent-execution.md) | **执行与自动化原语（5）**：`ToolChips`、`TaskRows`、`CodeBlock`、`AgentScreen`、`Flowchart` |
| [`spec/components/04-composer-and-navigation.md`](./spec/components/04-composer-and-navigation.md) | **输入与导航原语（4）**：`PromptBar`、`ChatComposer`、`SidebarNav`、`SearchList` |
| [`spec/components/05-data-and-context.md`](./spec/components/05-data-and-context.md) | **数据、检索与检查器原语（6）**：`ContextCards`、`DiffTable`、`RecordsTable`、`FilterTable`、`InsightCards`、`FineTuneCard` |
| [`spec/components/06-harness-shell.md`](./spec/components/06-harness-shell.md) | **多窗格应用壳层**：`AgentHarness` 四工作态（首页分镜、对话+悬浮输入栏、右侧 Artifact 面板、工作区+属性检查器）与响应式适配 |
| [`spec/components/07-expansion-blueprint.md`](./spec/components/07-expansion-blueprint.md) | **扩展组件蓝图（22）**：Track A 通用基础控件（12 个）+ Track B 新一代 AI 原生原语（10 个：`RichMarkdown`、`TerminalStream`、`ArtifactViewer`、`SubagentTree`、`FileTree`、`CodeDiffEditor`、`MultimodalVoiceBar`、`CitationInspector`、`TokenBudgetMeter`、`PermissionPolicyCard`） |

### 5. 跨语言 / 跨渲染引擎实现指南（`adapters/`）
| 文件 | 目标生态 |
| --- | --- |
| [`adapters/cross-platform-matrix.md`](./adapters/cross-platform-matrix.md) | 全维度图形能力对照与全组件 5 端支持分级总表 |
| [`adapters/vue-web.md`](./adapters/vue-web.md) | Vue 3 + CSS Variables / Tailwind v4、4 大核心 Composable、`<Teleport>` 与 IME 安全规范 |
| [`adapters/go-mygo.md`](./adapters/go-mygo.md) | Go · MyGo Native GPU（`egoist/mygo`）：`ui.Oklch` 主题映射、立即模式动效、像素加载与原生降级 |
| [`adapters/rust-gpui-nsh.md`](./adapters/rust-gpui-nsh.md) | Rust · GPUI（`gpui-kit`/`gpui-component`）与 NSH（`longbridge/nsh`）：`Hsla`、`BoxShadow`、`AuiStyled` 与 Desktop/Mobile/Web/TUI 多后端降级 |

### 6. 单源令牌编译器、可复用资产库与多端示例（`scripts/`、`crates/` & `examples/`）
| 路径 | 说明 | 验证/运行命令 |
| --- | --- | --- |
| [`scripts/generate-tokens.py`](./scripts/generate-tokens.py) | 从 `tokens/*.tokens.json` 编译输出 Vue CSS/TS、MyGo `tokens_gen.go`、NSH `theme.json` 与 **`crates/aui-nsh` 主题/90 图标/动效 Rust 资产** | `python3 scripts/generate-tokens.py` |
| [`scripts/validate-manifests.py`](./scripts/validate-manifests.py) | 校验全量 **59 份** `manifests/*.manifest.json` 符合 `component-manifest.schema.json`、检查依赖引用完整性并审计 `crates/aui-nsh` 零禁止占位符与零遗留 `for_dark` | `python3 scripts/validate-manifests.py` |
| [`crates/aui-nsh/`](./crates/aui-nsh/src/lib.rs) | **生产级 Rust NSH 组件库（v0.2 / 根 Cargo Workspace 成员，按 Feature 裁剪）**：Layer 3 壳层（`AuiRoot` 4 套内置+自定义主题全件同步、`AuiWindow`、`AuiThreadViewport` 流式跟底视口、`AuiWorkspaceShell`）、90 矢量 SVG 图标、全套合成器微动效、**Track A 通用控件**（含 `AuiVirtualList` 万行真单元格回收、Form/Select/Tabs/Dialog/Sheet/Tooltip/ContextMenu/Toast/⌘K CommandPalette/SplitPane）与 **25 个 Agent 原语**（`AuiMarkdown` 增量块缓存 + `syntect`、`AuiCodeDiffEditor` 原生 `imara-diff`、`AuiTerminalStream` `vte` ANSI/VT100 解析） | `cargo test --workspace --all-features` |
| [`examples/vue/`](./examples/vue/src/App.vue) | Vue 3 精简示例（核心原子 + 对话/审批/Diff/任务原语） | `cd examples/vue && npm install && npm run build`（或 `npm run dev`） |
| [`examples/mygo/`](./examples/mygo/main.go) | Go MyGo 精简示例（`ui.Oklch`、滑块主题切换与 `ui.NewTester` 测试） | `cd examples/mygo && go test -v ./... && go run .` |
| [`examples/nsh/`](./examples/nsh/src/lib.rs) | **Rust NSH v1.0 全量控件交互展示台（27 视图 Component Gallery，消费 `crates/aui-nsh`）**：内置 4 套主题全件同步切换、全局 `⌘K` CommandPalette、10,000 行 `AuiVirtualList`、原生 `imara-diff` Diff、真实 ANSI 终端、90 矢量图标检视台与全部 25 个 Agent 原语 Playground | `cargo run -p aui-example-nsh` |
| [`examples/vue-harness/`](./examples/vue-harness/src/App.vue) | **Vue 3 完整版 `beautifului.dev/harness`（IceCreamHarness）**：首页 4 拍空态、可折叠可搜索侧栏、多标签、全 10 交互场景、60 行 AI Spreadsheet + Property Inspector 与全部 15 个原语 | `cd examples/vue-harness && npm install && npm run build`（或 `npm run dev`） |
| [`examples/mygo-harness/`](./examples/mygo-harness/main.go) | **Go MyGo 完整版 `IceCreamHarness`**：纯 Go GPU 渲染全部 10 场景、原生 Catmull-Rom 曲线图、60 行 AI Spreadsheet + Property Inspector、AgentScreen 录屏模态框与 10 组端到端测试 | `cd examples/mygo-harness && go test -v ./... && go run .` |
| [`examples/nsh-harness/`](./examples/nsh-harness/src/lib.rs) | **Rust NSH v1.0 旗舰版 `IceCreamHarness`（全量消费 `crates/aui-nsh`）**：`AuiWindow` + `AuiRoot` 4 主题全件统一换肤、`⌘K` 全局命令面板、`AuiTokenBudgetMeter`、`AuiThreadViewport` 流式自动跟底、侧栏弹簧折叠、原版 `ReplyBlock` & `PaneBody` 分拍动效、全 12 交互场景（含真实 ANSI 终端因果迁移与 Diff 审查）与端到端测试 | `cargo run -p aui-harness-nsh` |

---

## 快速使用方式

1. **在目标框架落地基准主题**：直接消费 `tokens/*.tokens.json`（Web 用 OKLCH / CSS Var，MyGo 用 `$extensions.aui.oklch`，GPUI 用 `$extensions.aui.hsla`，TUI 用 `srgbHex`），参考 `adapters/` 对应指南。
2. **新增一个符合标准的新组件**：先阅读 [`spec/05-extensibility-meta-spec.md`](./spec/05-extensibility-meta-spec.md) 完成决策树与 Manifest 校验，再按对应平台适配器实现。
3. **新增一个自定义品牌主题**：复制 `tokens/theme.light.tokens.json` 或 `tokens/theme.dark.tokens.json`，依据 [`schemas/theme.schema.json`](./schemas/theme.schema.json) 校验字段与对比度约束即可零代码换肤。
