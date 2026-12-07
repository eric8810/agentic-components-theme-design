# 02 · 主题与设计令牌标准（Theme & Design Tokens）

本规范定义 AUI 的**三层令牌架构**、完整基准主题（Cool Slate Light / Dark）、动态色推导算法、阴影/边框降级模型、图标契约与多主题扩展规范。

所有数值的机器可读权威来源位于 [`tokens/`](../tokens/core.tokens.json)，并受 [`schemas/theme.schema.json`](../schemas/theme.schema.json) 约束。

---

## 1. 三层令牌架构（Three-Tier Token Architecture）

```mermaid
flowchart LR
  T1["Tier 1: Core Geometry & Physics<br/>(core.tokens.json)<br/>间距 / 圆角 / 排版 / 动效 / Z-Index / 图标尺寸"] --> T3
  T2["Tier 2: Semantic Theme Pack<br/>(theme.*.tokens.json + shadows.tokens.json)<br/>表面 / 墨色 / 边框 / 强调色 / 语义色 / 阴影"] --> T3
  T2B["Tier 2b: Dynamic Palette<br/>(palette.tags.tokens.json)<br/>10色标签基色 + 3色工作流状态 + 混色公式"] --> T3
  T3["Tier 3: Component Slots & Platform Adapters<br/>Web CSS / Vue · Go MyGo · Rust GPUI / NSH"]
```

- **Tier 1（平台无关几何与物理层）**：与明暗主题无关，全主题共享（[`core.tokens.json`](../tokens/core.tokens.json)）。
- **Tier 2（主题语义层）**：随主题切换整体替换，每个颜色同时提供 **OKLCH 字符串 + 数值数组、sRGB Hex + Alpha、归一化 HSLA `[0..1]`** 三种等价表示，保证 Web CSS、MyGo `ui.Oklch()`、GPUI `Hsla` 零偏差消费。
- **Tier 3（派生与组件消费层）**：组件只能消费 Tier 1 + Tier 2 的语义键名，**严禁在组件源码中硬编码原始十六进制颜色或任意像素魔数**。

---

## 2. 色彩系统规范（Color System）

### 2.1 默认基准主题对照表（Cool Slate Light & Dark）

数据来源：[`theme.light.tokens.json`](../tokens/theme.light.tokens.json) 与 [`theme.dark.tokens.json`](../tokens/theme.dark.tokens.json)。

| Token Path | CSS Var 别名 | Light (OKLCH / Hex) | Dark (OKLCH / Hex) | 语义用途 |
| --- | --- | --- | --- | --- |
| `color.surface.page` | `--page` | `oklch(0.985 0.001 286.376)` · `#fafafb` | `oklch(0.209 0.004 264.477)` · `#17181a` | 主应用窗格、阅读列、侧边面板背景 |
| `color.surface.canvas` | `--canvas` | `oklch(0.961 0.002 247.84)` · `#f1f2f3` | `oklch(0.231 0.004 264.487)` · `#1c1d1f` | 外层壳底色、侧边导航轨道背景 |
| `color.surface.surface` | `--surface` | `oklch(1 0 0)` · `#ffffff` | `oklch(0.26 0.006 271.191)` · `#232427` | 卡片、弹层、菜单、表格主体、PromptBar |
| `color.surface.inset` | `--inset` | `oklch(0.979 0.002 247.839)` · `#f7f8f9` | `oklch(0.243 0.004 264.492)` · `#1f2022` | 卡片内凹区域、图表舞台、引用源列表、表尾 |
| `color.surface.field` | `--field` | `oklch(0.961 0.001 286.375)` · `#f2f2f3` | `oklch(0.293 0.006 271.223)` · `#2b2c2f` | 输入框填充、用户气泡、Chip/Pill 底色、分段轨道 |
| `color.surface.hover` | `--hover` | `oklch(0.97 0.002 247.839)` · `#f4f5f6` | `oklch(0.289 0.006 271.22)` · `#2a2b2e` | 卡片/表格内行悬停态、GlideMenu 指示器 |
| `color.surface.hoverStrong` | `--hover-2` | `oklch(0.933 0.003 247.86)` · `#e7e9eb` | `oklch(0.318 0.007 274.747)` · `#313236` | 侧栏选中、Tab 激活、Ghost 按钮、强悬停态 |
| `color.ink.primary` | `--ink` | `oklch(0.247 0.006 258.361)` · `#1f2124` | `oklch(0.964 0.002 247.839)` · `#f2f3f4` | 主文本、主图标、Primary 按钮填充色 |
| `color.ink.secondary` | `--ink-2` | `oklch(0.506 0.01 264.477)` · `#62656b` | `oklch(0.731 0.008 260.731)` · `#a5a8ad` | 次级说明文本、未选导航文字、元数据 |
| `color.ink.tertiary` | `--ink-3` | `oklch(0.695 0.009 264.505)` · `#9a9da3` | `oklch(0.541 0.01 264.484)` · `#6c6f75` | 占位符、静音图标、时间戳、次要标注 |
| `color.ink.onPrimary` | `--canvas` | `#f1f2f3` | `#1c1d1f` | 实心 `ink.primary` 按钮上的反色文字 |
| `color.ink.onAccent` | `#fff` | `#ffffff` | `#ffffff` | 实心 `accent` / `success` / `danger` 按钮上的文字 |
| `color.border.default` | `--line` | `oklch(0.946 0.003 264.542)` · `#ecedef` | `oklch(0.308 0.006 258.354)` · `#2e3033` | 实色 1px 卡片外框、窗格边线、分隔线 |
| `color.border.strong` | `--line-strong` | `oklch(0.912 0.005 258.326)` · `#e0e2e5` | `oklch(0.356 0.007 264.474)` · `#3a3c40` | 控件边框、按钮外环、聚焦输入框边框、开关关闭轨道 |
| `color.border.soft` | `--line-soft` | `oklch(0.966 0.002 264.542)` · `#f3f4f5` | `oklch(0.278 0.006 258.354)` · `#27282b` | 极细弱内部网格/分隔线 |
| `color.border.grid` | `--grid-line` | `#ecedef` @ 78% | `#2e3033` @ 78% | 表格/电子表格单元格网格线 |
| `color.accent.default` | `--accent` | `oklch(0.626 0.205 254.947)` · `#0285ff` | `oklch(0.68 0.173 253.301)` · `#3d9aff` | 主强调蓝：主按钮、焦点环、脉冲点、选中列顶条 |
| `color.accent.ink` | `--accent-ink` | `oklch(0.556 0.187 255.617)` · `#0070dd` | `oklch(0.788 0.113 248.33)` · `#7ec0ff` | 强调色文本/链接/代码关键字（保证可读对比度） |
| `color.accent.tint` | `--accent-tint` | `oklch(0.96 0.019 252.878)` · `#e9f3ff` | `#3d9aff` @ 16% | 选中文本底色、激活态标签背景、听写态高亮 |
| `color.semantic.success` | `--green` | `oklch(0.603 0.155 150.883)` · `#199a4d` | `oklch(0.705 0.154 153.814)` · `#3cbb72` | 已完成、Diff 新增、高置信度 |
| `color.semantic.successTint` | `--green-tint` | `oklch(0.958 0.017 159.118)` · `#e8f5ed` | `#3cbb72` @ 14% | 新增行底色、成功 Pill 背景 |
| `color.semantic.warning` | `--orange` | `oklch(0.689 0.179 49.902)` · `#ef720d` | `oklch(0.746 0.156 55.642)` · `#f68f3c` | 待审核、中置信度、代码字符串/数字高亮 |
| `color.semantic.warningTint` | `--orange-tint` | `oklch(0.964 0.021 67.581)` · `#fdf1e5` | `#f68f3c` @ 14% | 警告 Pill 背景 |
| `color.semantic.danger` | `--red` | `oklch(0.621 0.192 23.042)` · `#e3474c` | `oklch(0.666 0.18 21.433)` · `#ee5c61` | 失败、Diff 删除、危险操作、录制 REC 点 |
| `color.semantic.dangerTint` | `--red-tint` | `oklch(0.956 0.017 17.462)` · `#fcecec` | `#ee5c61` @ 14% | 删除行底色、错误 Pill、危险按钮背景 |
| `color.overlay.tooltipBg` | `--tooltip-bg` | `#25272b` | `#111214` | 图表与悬浮 Tooltip 深色底 |
| `color.overlay.tooltipFg` | `--tooltip-fg` | `#f6f7f8` | `#f2f3f4` | Tooltip 主文本 |
| `color.overlay.tooltipMuted` | `--tooltip-muted` | `#a5a8ad` | `#a5a8ad` | Tooltip 次要文本 |
| `color.overlay.tooltipBorder` | `--tooltip-border` | `#3a3c40` | `#2e3033` | Tooltip 外框 |

### 2.2 动态标签与状态色推导算法（Single Base Hue Derivation）

多标签（CRM 分类、工作流状态、节点徽标）**不手工维护浅/深 6 组独立颜色**，而是只定义一个中亮度基色 `base`（见 [`palette.tags.tokens.json`](../tokens/palette.tags.tokens.json)），按主题外观实时混色：

| 派生槽位 | 浅色模式公式（Light） | 深色模式公式（Dark） |
| --- | --- | --- |
| 标签填充 `fill` | `mix(base, 0.18, surface)` | `mix(base, 0.34, surface)` |
| 标签边框 `border` | `mix(base, 0.32, surface)` | `mix(base, 0.34, surface)`（与填充同色，隐去硬边） |
| 标签文字 `ink` | `mix(base, 0.92, ink.primary)` | `mix(base, 0.86, #ffffff)` |
| 状态胶囊填充 | `mix(base, 0.20, surface)` | `mix(base, 0.34, surface)` |
| 状态胶囊边框 | `mix(base, 0.34, surface)` | `mix(base, 0.34, surface)` |

> **跨引擎实现公式**：对于没有 CSS `color-mix()` 的原生引擎（Go MyGo / Rust GPUI），统一使用线性插值函数：
> $$\text{mix}(c_1, w, c_2) = w \cdot c_1 + (1 - w) \cdot c_2$$
> 在 sRGB 通道（匹配 `color-mix(in srgb, ...)`）或 OKLCH 空间计算均可，推荐 sRGB 线性插值以与 Web 端像素级对齐。

---

## 3. 阴影与海拔体系（Elevation & Shadows）

数据来源：[`shadows.tokens.json`](../tokens/shadows.tokens.json)。

AUI 的阴影由 **1px 外环（Ring）+ 柔和多层环境阴影（Ambient Stack）** 组合而成。所有使用 `elevation.*` 的元素**不得再额外叠加同名 `border`**，以免出现双重灰边。

| 海拔等级 | 适用组件 | 浅色模式构成 | 深色模式构成 | 原生 GPU 引擎降级（1–2 层） |
| --- | --- | --- | --- | --- |
| `hairline` | 芯片、内联 Pill、分段滑块、点阵画布 | 1px `border.default` | 1px `border.default` | 1px 描边，无阴影 |
| `btn` | Secondary 按钮、Diff 芯片、激活筛选胶囊 | 1px `border.strong` + 1 层柔影 (`0 0 4px 4%`) | 1px `white/10%` + 1 层 (`0 1 2px 30%`) | 1px 描边 + 1 层近阴影 |
| `card` | 静态卡片、ApprovalCard、CodeBlock、DiffTable、PromptBar | 1px `border.default` + 6 层平滑阴影（最高 `0 18 47px 3%`） | 1px `white/11%` + 2 层 (`0 1 2px 20%`, `0 2 6px 20%`) | 1px 描边 + 2 层柔影（近 `0 1 3px 4%` + 远 `0 6 18px 5%`） |
| `raised` | 悬停抬升卡片、Command/Model 菜单、SearchList、FineTuneCard | 1px `border.default` + 5 层平滑阴影（最高 `0 17.5 23.4px 4%`） | 1px `white/13%` + 1 层 (`0 2 10px 22%`) | 1px 描边 + 2 层柔影（近 `0 2 6px 5%` + 远 `0 10 20px 7%`） |
| `overlay` | 悬浮操作条、Diff 浮窗、WorkspaceMenu、Modal、Tooltip | 1px `border.default` + 5 层大范围阴影（最高 `0 25 50px 5%`） | 1px `white/15%` + 1 层 (`0 8 28px 34%`) | 1px 描边 + 2 层大柔影（近 `0 4 10px 6%` + 远 `0 16 36px 10%`） |
| `insetField` | 凹陷输入框（可选） | 内阴影 `inset 0 1 2px 12%` | 内阴影 `inset 0 1 2px 40%` | 若无内阴影能力，降级为 `border.strong` 描边 |
| `filledButtonHighlight` | 实心按钮顶部微高光 | `inset 0 1 0 white/14%` | `inset 0 1 0 white/14%` | 可省略或绘制顶部 1px `white/14%` 内线 |

---

## 4. 圆角、间距与光学内边距（Geometry）

### 4.1 圆角阶梯（Radii）
- `radius.micro = 4px`：来源站点 favicon、小型计数徽章、焦点外框
- `radius.chip = 6px`：代码芯片、工具行悬停、菜单行、复选框
- `radius.control = 8px`：按钮、输入框、侧栏行、Tab、图标按钮、工具行
- `radius.card = 10px`：卡片、弹层菜单、表格外壳、代码块、审批卡片
- `radius.window = 14px`：应用窗格、聊天面板、侧边面板、工作区菜单、展开态任务胶囊
- `radius.modal = 16px`：全屏查看器（如展开态 AgentScreen）
- `radius.node = 18px`：流程图节点卡片
- `radius.composerTall = 22px`：多行 Hero PromptBar 容器
- `radius.pill = 9999px`：按钮 Pill、状态 Pill、开关、分段控制器、圆形头像

### 4.2 光学内边距预设（Optical Padding Presets）
为防止不同组件开发者随意手调 `10px / 12px / 14px` 导致节奏失调，所有卡片类原语统一引用 5 个光学预设：
- `opticalPadding.cardPad` = `12px`（卡片正文内边距）
- `opticalPadding.cardBar` = `10px 12px`（卡片标题栏）
- `opticalPadding.cardFooter` = `10px`（卡片底部操作栏）
- `opticalPadding.tableCell` = `10px 12px`（紧凑数据/Diff 表格单元格）
- `opticalPadding.spreadsheetRowHeight` = `35px`（CRM/电子表格高密度行高）

---

## 5. 排版体系（Typography）

- **无衬线字体栈（`fontFamily.sans`）**：`Inter` → 系统无衬线 → 中文系统字体回退（`PingFang SC`, `Hiragino Sans GB`, `Microsoft YaHei`）。在支持 OpenType 特性的引擎上开启 `cv11` 与 `ss01`。
- **等宽字体栈（`fontFamily.mono`）**：`JetBrains Mono` → `SF Mono` / `Cascadia Mono` / `Menlo` / `Consolas`。
- **文本渲染细节**：
  - 启用子像素/灰度抗锯齿（Web `-webkit-font-smoothing: antialiased`；原生 GPU 采用系统推荐文本渲染）。
  - 标题启用平衡换行（`text-wrap: balance`），段落避免孤词（`text-wrap: pretty`）。
  - 链接下划线避让降部字母（`text-underline-position: from-font; text-decoration-skip-ink: auto`）。
  - 任何数值型指标、表格数字、计时器、版本号、Diff 行数必须强制 `tabular-nums`。

| 级别 | 字号 | 字重 | 行高 | 字距 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `micro` | `11px` | `500` | `1.35` | `+0.01em` | 分组小标、表头操作提示、紧凑计数 |
| `caption` | `12px` | `400/500` | `1.45` | `0` | 元数据、时间戳、来源数量、次要标签 |
| `compact` | `12.5px` | `400/500` | `1.50` | `-0.005em` | 工具行、推理步骤、检索摘要、Tab 标签 |
| `ui` | `13px` | `400/500` | `1.50` | `-0.01em` | 标准组件正文、流式回答、表格单元格、输入框 |
| `body` | `14px` | `400/500/600` | `1.50` | `-0.01em` | 卡片主标题、侧栏导航项、高输入栏、基础正文 |
| `metric` | `17px` | `600` | `1.25` | `-0.01em` | 洞察卡片核心增幅/KPI 数字（等宽） |
| `heading` | `20px` | `600` | `1.25` | `-0.015em` | 大号数值标题（如配置占比总额） |
| `display` | `26px` | `400` | `1.20` | `-0.02em` | 首页空状态问候语（轻字重 + 双墨色） |
| `code` | `12.5px` | `400` | `1.65` | `0` | CodeBlock / Diff 代码区（Mono） |
| `codeChip` | `11.5px` | `400` | `1.35` | `0` | 内联代码芯片、文件路径、Diff 浮窗（Mono） |

---

## 6. 动效原语与原子切换协议（Motion & Theme Switching）

### 6.1 标准缓动曲线
- `motion.easing.outStrong`: `cubic-bezier(0.23, 1, 0.32, 1)` — 默认进场、展开、Glide 滑块、按钮反馈。
- `motion.easing.inOutStrong`: `cubic-bezier(0.77, 0, 0.175, 1)` — 悬浮条随选区重定位。
- `motion.easing.link`: `cubic-bezier(0.16, 1, 0.3, 1)` — 侧栏收折、首页入场、下划线展开、占比条填充。
- `motion.easing.slide`: `cubic-bezier(0.22, 1, 0.36, 1)` — 多题卡片垂直滚动视口。

### 6.2 七大标准动画原语（抽象定义，非 CSS 专属）
| 动画名 | 关键轨迹 | 时长 & 缓动 | 原生 GPU / TUI 映射 |
| --- | --- | --- | --- |
| `fade-in` | `opacity: 0 → 1` | `150–350ms ease-out` | 帧插值透明通道；TUI 直接渲染 |
| `fade-up` | `opacity: 0 → 1`, `translateY: +8px → 0` | `300–450ms outStrong` | Y 偏移 + 透明度插值；TUI 直接渲染 |
| `pop-in` | `opacity: 0 → 1`, `scale: 0.95 → 1` | `160–260ms outStrong` | 围绕锚点缩放 + 透明度；若引擎不支持缩放则仅 `fade-in` |
| `shimmer-text` | 亮斑梯度 `ink.tertiary → ink.primary → ink.tertiary` 水平扫过 | `1400ms / 1800ms linear ∞` | GPU Shader 渐变裁剪；无文字遮罩能力时降级为脉动亮度 `opacity 0.55↔1.0` |
| `pixel-on` | 3×3 像素格按波前延迟脉冲 `opacity: 0.15 → 1.0 → 0.15` | `650ms / 950ms ease-in-out ∞` | 极易跨端！所有 GPU 引擎直接画 9 个小矩形/圆并按相位设 alpha；TUI 用 Braille 字符 `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` |
| `records-pulse` | 8px 指示点 `opacity: 0.35↔1`, `scale: 0.8↔1` | `1100ms ease-in-out ∞` | 圆点缩放/透明度正弦插值 |
| `eq-bounce` | 3 根竖条 `scaleY: 0.35↔1` 错峰 `150ms` | `900ms ease-in-out ∞` | 3 个矩形动态高度，适用于听写/语音态 |

### 6.3 原子主题切换协议（Zero-Flicker Theme Swap）
切换主题时必须执行三步：
1. 注入冻结标记（Web 添加 `.theme-switching` 禁用所有 `transition`；原生 GPU 直接替换全局 `Theme` 引用并触发单次全窗口重绘，不启用颜色插值）。
2. 原子写入新主题集合并持久化偏好（如 `aui-theme`）。
3. 两个渲染帧后（`rAF → rAF`）解除冻结标记。

---

## 7. 平台无关图标契约（Icon Contract）

原 `beautiful-ui` 仓库中 `SidebarNav` 依赖商用图标库 `@central-icons-react`，`SelectionActions` 依赖 `iconoir-react`，其余组件使用内联 SVG。**AUI 标准明确禁止组件契约耦合任何特定商用图标包**，改由语义 `IconKey` 映射：

- **标准网格**：`24×24` 逻辑画布，圆角端点（`lineCap: round`、`lineJoin: round`）。
- **标准描边**：默认 `1.8px`；强调/工具栏 `2.0px`；小型箭头 `2.2px`；微缩对勾 `2.5px–3.0px`。
- **标准尺寸**：`11px`（微箭头/复制）、`13–15px`（行内工具/操作按钮）、`18px`（侧栏导航主图标）。
- **推荐开源映射源**：Web/Vue 可选用 **Lucide** 或 **Iconoir**；MyGo / GPUI / NSH 可将对应 SVG 路径编译为矢量资产或图标字体，并实现统一的 `resolveIcon(key: IconKey, size: f32)` 接口。

核心语义键清单：`sparkle`、`search`、`edit`、`terminal`、`file`、`file-code`、`globe`、`check`、`x`、`retry`、`chevron-down`、`chevron-right`、`plus`、`minus`、`mic`、`arrow-up`、`copy`、`thumbs-up`、`thumbs-down`、`sidebar-collapse`、`sidebar-expand`、`home`、`user-add`、`settings`、`sign-out`、`maximize`、`minimize`、`record`、`sliders`、`filter`、`sort`、`more-horizontal`、`external-link`、`paperclip`、`layers`、`chart`。

---

## 8. 多主题扩展标准（Multi-Theme Authoring）

AUI 支持在不改动任何组件代码的前提下派生任意新主题，只需提供一份通过 [`schemas/theme.schema.json`](../schemas/theme.schema.json) 校验的主题包。

### 8.1 派生主题约束（Conformance Rules）
1. **完整覆盖**：必须提供 `surface`、`ink`、`border`、`accent`、`semantic`、`overlay` 六大分组的所有必选键（或声明 `meta.extends` 继承默认亮/暗主题后覆写差异键）。
2. **对比度底线**：
   - `ink.primary` 对 `surface.page` / `surface.surface` 对比度 ≥ **7:1**（AAA 目标，最低不低于 4.5:1）。
   - `ink.secondary` 对 `surface.surface` 对比度 ≥ **4.5:1**（AA）。
   - `accent.ink` 对 `accent.tint` 及 `surface.surface` 对比度 ≥ **4.5:1**。
3. **表面阶梯单调性**：
   - 浅色主题：`L(surface) ≥ L(page) > L(inset) ≥ L(canvas) > L(hoverStrong)`。
   - 深色主题：`L(page) < L(canvas) < L(inset) < L(surface) < L(hover) < L(hoverStrong)`。
4. **多色彩空间完备性**：通过离线脚本由 OKLCH 自动生成 `$extensions.aui.srgbHex` 与 `$extensions.aui.hsla`，确保所有非 Web 目标端零运行时色空间换算误差。

### 8.2 推荐预设主题扩展方向
- **`aui-warm-paper-light`**：中性色色相移至暖纸色 `H ≈ 75°–85°`（`C = 0.004–0.008`），保留同一圆角、边框与阴影物理体系。
- **`aui-oled-dark`**：`surface.page = #000000`，`surface.surface = #121316`，深色外环提升至 `white/18%` 以维持边缘清晰度。
- **`aui-high-contrast`**：边框全部切至 `border.strong`，移除柔和阴影改用 1.5px 高对比边线，文字对比度全面 ≥ 7:1。
- **品牌色主题（Brand Override）**：仅覆写 `color.accent.{default, ink, tint}`（保持 Light 模式 `tint` 高亮低饱和、Dark 模式 `tint` 14–16% alpha），其余冷灰蓝中性系统保持不动。
