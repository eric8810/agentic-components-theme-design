# 组件规范 06 · Agent 应用壳层标准（Agent Harness Shell）

本文件将 `beautiful-ui` 的 `IceCreamHarness` 抽象为通用的 **AUI 多窗格 Agent 应用壳层标准（`AgentHarness`）**，适用于 Web SPA（Vue）、桌面原生应用（MyGo / GPUI）与跨端框架（NSH）。

---

## 1. 整体空间拓扑（Window Shell Topology）

最外层窗口铺设 **`surface.canvas`**，边距 `10px`（桌面左侧衔接 `SidebarNav` 时 `pl: 0`），各独立功能面板以 `gap: 10px` 并排呈现为独立的**圆角窗口容器**（`radius.window = 14px`，`1px border.default`，`bg: surface.page`）：

```mermaid
flowchart LR
  subgraph Shell["Root Window (bg: surface.canvas, p: 10px)"]
    SB["SidebarNav<br/>224px ↔ 52px<br/>(透明轨直接坐落 canvas)"]
    subgraph Main["Primary Pane (flex: 1, radius: 14px, bg: surface.page, border: line)"]
      TB["TabBar (h: 44px, fixed 144px tabs + New button)"]
      Body["Home EmptyState / Active Thread / Live Workspace"]
      FC["Floating PromptBar + Bottom Fade Mask"]
    end
    SP["Side Pane (可选)<br/>Artifact Pane: 360px<br/>或 Workspace Docked Chat / Property Inspector: 400px<br/>(radius: 14px, bg: surface.page, border: line)"]
  end
```

---

## 2. 四种核心工作态布局（Four Canonical Shell Modes）

### 模式 A：首页空状态（Home Empty State）
当当前会话 `messages.length === 0` 时，主窗格居中展示最大宽 `720px` 的单列启动区，按**四拍入场分镜（Home Entrance Storyboard）**依次揭示（每拍位移 `+23px → 0`，`blur: 17px → 0`，`opacity: 0 → 1`，耗时 `800ms link`）：

| 时间点 | 揭示元素 | 视觉规范 |
| --- | --- | --- |
| `170ms` | 问候首行（`Hello {User}`） | `typography.display (26px, weight 400, -0.02em)`，`ink.tertiary` |
| `330ms` | 引导问句（`What can I help you with?`） | 同上，`ink.primary` |
| `400ms` | Hero 输入栏（`PromptBar tall`） | `mt: 28px`，`radius.composerTall (22px)` |
| `550ms` | 3 条推荐提示行 + 底部辅助链接（连接应用 / 换一批） | `mt: 24px`，单行 `radius.control`，`hover: surface.hover`，`14px` |

> **原生与无障碍降级**：开启 `reduced-motion` 或在不支持实时高斯模糊的 GPU/TUI 端时，**移除 `blur(17px)`**，仅保留轻微淡入或直接静态渲染。

### 模式 B：标准对话线程 + 悬浮输入栏（Active Thread Mode）
- **顶部标签栏（`TabBar`，高 `44px`）**：支持多会话标签并行切换。每个 Tab **固定宽度 `144px`**（`h: 28px`，`radius: 7px`，激活 `bg: surface.hoverStrong`）——**固定宽度保证连续关闭多个标签时，下一个关闭钮 `×` 恰好落在鼠标原位，无需追赶指针**。
- **消息流容器**：
  - 居中阅读列最大宽 **`720px`**（全宽图表/表格块可声明 `fullBleed: true` 撑满窗格），轮次间距 `32px`。
  - 用户气泡：右对齐，左留白 `40px`（宽屏 `96px`），`radius: 12px`，`bg: surface.field`，`elevation.hairline`，`px: 14px py: 8px`。
  - 助手回复：左对齐无外框气泡（遵循“去气泡化”现代 Agent 排版），直接按时间顺序编排 `LoadingState` → `ThinkingState` → `StreamingText` → 结构化 Artifact 原语。
- **悬浮输入栏与底部渐变遮罩（Floating Composer Discipline）**：
  - `PromptBar` 悬浮固定在线程底部（`pb: 24px`，窄栏 `p: 12px`），实时监测其高度 `composerH`。
  - 线程内容底部自动补偿 `paddingBottom = composerH + 16px`，使最后一条回复刚好齐平停在输入栏上方，旧内容滚动时从输入栏背后滑过。
  - 在输入栏下方铺设不可点击渐变遮罩（高 `composerH + 32px`，`linear-gradient(to top, surface.page 64%, transparent)`），使文字柔和溶解而非被生硬裁切。
- **贴底自动跟随滚动（Pin-to-Bottom Scroll）**：
  - 监听用户滚动位置：距底 `< 120px` 时保持 `stick = true`；一旦用户主动向上翻阅（`≥ 120px`），立即释放锁定。
  - 在 `stick === true` 期间，同时监听内容容器尺寸变化（流式增长）与子树插入/高度动画（Artifact 延迟展开），每帧平滑贴底，防止高大卡片的页脚被悬浮输入栏遮挡。

### 模式 C：双栏 Artifact 侧边面板（Thread + Side-Pane Mode）
- 当某个助手轮次产出侧边 Artifact（如 `TaskRows(List)` + `ContextCards`、`AgentScreen`、代码预览）时，右侧展开 **`360px`** 独立圆角窗格（`fade-in 300ms`）。
- **防抖动占位协议（Zero-Reflow Reservation）**：消息一旦触发侧栏模式，侧栏容器**即刻展开并显示居中 `LoadingState(Dots)`**，待内容就绪后仅原地替换面板正文（`fade-up 400ms`），主对话列宽度不会在中途突然二次重排。
- 侧栏头部高 `44px`，含面板标题 + 翻页微钮（上/下一个 Artifact）+ 更多菜单 + 关闭按钮（记录已关闭的 `messageId` 避免误重开）。

### 模式 D：工作区优先 + 右侧停靠对话 / 属性检查器（Workspace Mode）
- 当任务进入高密度活数据视图（如 `RecordsTable(fill)`、画布、代码编辑器）时，**主窗格（`flex: 1`）移交给工作区组件**，对话流自动切换为窄版（`narrow = true`，`px: 16px`）停靠在右侧 **`400px`** 窗格。
- 主窗格底部可附加高 `40px` 的视图切换条（筛选 + 彩色图标视图标签 + `New view`）。点击具体视图或属性时，右侧 `400px` 窗格原地切换为 **`PropertyConfig` 属性检查器**（头部带返回对话 `×` 按钮，含类型/模型/Grounding 开关/高亮规则卡片/重算按钮/集成入口/红色删除按钮）。

---

## 3. 响应式与跨平台壳层适配（Responsive & Native Shell）

| 视口 / 平台形态 | 侧边栏 `SidebarNav` | 主窗格与侧边 Artifact Pane | 底部输入栏 |
| --- | --- | --- | --- |
| **宽屏桌面（`≥ 1024px` / MyGo / GPUI）** | 常驻左侧，`224px ↔ 52px` 折叠 | 完整支持模式 A / B / C / D 并排显示 | 悬浮底部 + 渐隐遮罩 |
| **中等平板（`640px–1023px`）** | 抽屉滑出（Overlay Sheet） | 侧边 Artifact 以抽屉/Tab 切换覆盖，不挤压阅读列 | 悬浮底部，左右 `16px` 边距 |
| **窄屏移动（`< 640px` / NSH Mobile）** | 顶部汉堡钮唤起左侧 Sheet | 全屏单栏；Artifact 以底部 Bottom Sheet 拉起；TabBar 可横滑 | 贴底固定，兼容系统软键盘安全区（Safe Area） |
| **终端字符界面（NSH TUI）** | 快捷键（如 `Ctrl+B`）开关左侧 `24 col` 列表 | 分屏（`Split`）或单栏切换焦点窗格（`Tab` 切焦） | 底部 1–3 行单框输入栏（`Enter` 发送） |
