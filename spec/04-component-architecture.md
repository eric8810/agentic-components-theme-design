# 04 · 四层组件架构与规范契约（Component Architecture）

为了既完整覆盖 `beautiful-ui` 现有资产，又能长期健康地扩展出通用基础控件与新一代 Agent 原语，AUI 将所有 UI 构件划分为**四层单向依赖金字塔**。

---

## 1. 四层组件拓扑（Four-Layer Taxonomy）

```mermaid
flowchart TB
  L0["Layer 0 · Foundations & Tokens<br/>tokens/*.tokens.json（色彩 / 表面 / 圆角 / 阴影 / 排版 / 动效 / 图标契约）"]
  L1["Layer 1 · Atoms（不可再分基础原子）<br/>Button · Chip · EntityChip/Monogram · ValuePill · StatusPill · ProgressRing · SegmentedControl · Switch · Shimmer · StreamText · TextRow<br/>+ 蓝图基础控件：Input · Select · Checkbox · Dialog · Tabs · Tooltip · Toast · ScrollArea · Divider"]
  L1B["Layer 1b · Interaction Behaviors（可复用交互行为原语）<br/>GlideMenu（滑动高亮指示器） · PopoverAnchor · PinToBottomScroll · ScrubGesture"]
  L2["Layer 2 · Agent Primitives（AI 原生领域原语）<br/>对话层 · 执行层 · 输入与导航层 · 数据与上下文层 · 多模态扩展层"]
  L3["Layer 3 · Harness Shells（多窗格应用壳层）<br/>Home Storyboard · Multi-Tab Thread · Artifact Side-Pane · Workspace + Property Inspector"]

  L0 --> L1
  L0 --> L1B
  L1 --> L2
  L1B --> L2
  L2 --> L3
```

### 依赖方向约束（Strict Dependency Rules）
1. **禁止逆向依赖**：`Atom` 不得依赖 `Primitive` 或 `Harness`；`Primitive` 之间原则上不互相强耦合（如必须组合，须通过插槽 Slot 或协议块组合）。
2. **所有样式必经 Token 层**：任何层的组件都不允许绕过 Tier 1 / Tier 2 令牌直接写裸颜色或硬编码阴影。
3. **行为与表现可分离**：参考 `gpui-base` / MyGo `ButtonBase` / Headless Vue Composable 思想，状态机与键盘/指针逻辑应独立于具体像素绘制，便于多端复用。

---

## 2. 标准组件规范书写模板（Canonical Spec Anatomy）

本标准库中每一个组件规范（以及未来新增的任何扩展组件）均统一按以下七大维度定义，对应 [`schemas/component-manifest.schema.json`](../schemas/component-manifest.schema.json)：

1. **定位与分层（Identity & Layer）**：唯一 `id`、层级（`atom | behavior | primitive | harness`）、分类与依赖清单。
2. **视觉解剖（Anatomy）**：命名每个子部件（Part/Slot）及其绑定的表面、圆角与海拔令牌。
3. **变体与尺寸矩阵（Variants & Sizing）**：明确视觉变体、尺寸档位与默认项。
4. **数据与回调契约（Data & Intent Contract）**：框架无关的输入属性与输出意图事件（若涉及 Agent 数据，关联 `agent-protocol.schema.json`）。
5. **交互与状态机（State Machine & Motion）**：明确定义标准状态、触发条件、视觉差分、时长与缓动曲线。
6. **无障碍与键盘模型（Accessibility & Keyboard）**：ARIA/AccessKit 角色、焦点管理、快捷键、Live Region 与 `reduced-motion` 降级。
7. **跨平台能力矩阵与降级规则（Cross-Platform Matrix）**：明确 Web (Vue)、原生 GPU (MyGo / GPUI)、移动端与终端 (NSH TUI) 四个渲染目标的实现级别与降级策略。

---

## 3. 统一状态词汇表（Unified State Vocabulary）

跨端组件共享同一套状态命名，防止 Web 叫 `hovered`、Go 叫 `Over`、Rust 叫 `Active` 造成语义漂移：

| 状态名 | 含义 | 默认视觉差分规范 |
| --- | --- | --- |
| `idle` | 静息态 | 默认表面 + 默认边框/阴影 |
| `hover` | 指针悬停（仅限精细指针设备，触控屏禁用粘滞 hover） | 背景切换至 `surface.hover` 或 `surface.hoverStrong`；文本从 `ink.secondary` 提亮至 `ink.primary` |
| `focus-visible` | 键盘焦点 | 统一 `2px solid color.accent.default`，`offset: 2px`，圆角跟随组件（或 `4px`）；文本输入框内部无外置 ring，改由容器边框升至 `border.strong` 或 `accent.default` |
| `pressed` | 指针按下或键盘激活瞬间 | 按压缩放（`0.96` / `0.94` / `0.98`）；原生无缩放能力时切换背景至 `hoverStrong` |
| `selected` | 选中 / 激活项 | 背景 `hoverStrong` 或 `accent.tint`，文字 `ink.primary` 或 `accent.ink` |
| `expanded` | 折叠面板 / 菜单展开 | 箭头图标旋转 `180°`（或 `-90° → 0°`），内容区 `300ms outStrong` 平滑展开 |
| `loading` | 等待数据 / 连接中 | `LoadingState` 像素网格或 `SpinnerRing` + `Shimmer` |
| `streaming` | 令牌流式生成中 | 末尾柔焦尾迹 + 实心不闪烁光标；流结束切回闪烁光标并揭示后续操作 |
| `settled` | 过程完成并沉淀 | 扫光停止，标题转为静默 `ink.secondary`，保留可复查展开能力 |
| `disabled` | 不可操作 | `opacity: 0.50`（或导航微箭 `0.30`），禁止指针与键盘激活，静默音效 |
| `error` | 校验失败或任务异常 | 语义红 `semantic.danger` / `semantic.dangerTint` + 明确重试/修复入口 |

---

## 4. 跨平台能力分级模型（Capability Tiers）

不同渲染后端具备不同的图形原语能力。每个组件在各目标端必须明确声明所处等级：

| 等级 | 标记 | 定义 | 典型示例 |
| --- | --- | --- | --- |
| **Full** | `full` | 100% 视觉与动效还原（含多层柔影、Glide 滑块、柔焦尾迹、动画展开） | Web/Vue；GPUI 与 MyGo 上的绝大多数卡片/列表/输入栏 |
| **Adapted** | `adapted` | 保持相同空间结构、色阶与交互心智，但对 Web 专属特效做等效原生替换（如 5 层阴影→2 层 GPU 阴影、CSS blur 尾迹→末尾字透明度渐变、WebGL 彩虹扫光→线性渐变高光或省略） | MyGo / GPUI 上的 `StreamText`、`PromptBar`、`SelectionActions`、`Flowchart` |
| **Simplified** | `simplified` | 受限于渲染介质（如 NSH 终端字符栅格 TUI 或移动端小屏），简化为结构等价表达（如侧边栏转抽屉、悬停预览转快捷键展开面板、像素加载转 Braille 动画） | NSH TUI 上的 `ThinkingState`、`ToolChips`、`ApprovalCard`、`CodeBlock` |
| **Unsupported** | `unsupported` | 渲染介质物理上无法承载（如纯文本 TUI 无法播放实时桌面视频流 `AgentScreen`），须提供降级占位文案或外链跳转 | TUI 上的 `AgentScreen`、`Flowchart` 自由拖拽画布 |

---

## 5. 无障碍与多模态输入底线（Accessibility Baseline）

1. **全键盘可达**：所有弹层支持 `Escape` 关闭，所有列表/菜单支持 `↑`/`↓` + `Enter`/`Tab` 选中，所有复选/可切换行支持 `Space`/`Enter` 触发。
2. **IME 组合输入安全**：任何消息发送框（`PromptBar`、`ChatComposer`）在 `Enter` 提交时**必须检测输入法组合态（`isComposing`）**，禁止中文/日文/韩文选词回车误发送消息。
3. **语义通知区（Live Regions）**：`LoadingState`、`ThinkingState` 状态标签使用 `role="status"`；`ApprovalCard` 切题视口使用 `aria-live="polite"`；全屏 `AgentScreen` / Dialog 使用模态对话框角色并锁定背景滚动与焦点。
4. **触控设备防粘滞（Coarse Pointer Hygiene）**：在无精确悬停能力的触屏端禁用行/表头悬停粘滞背景，且可操作可视化区禁止误触文本选中，仅保留输入框与代码块可选中。
