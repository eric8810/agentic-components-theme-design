# 平台实现指南 · Go / MyGo Native UI（`egoist/mygo`）

**MyGo**（`github.com/egoist/mygo`）的 Native UI 模式使用纯 Go 在 GPU 上直接绘制界面（macOS Metal / Windows D3D11 / Linux OpenGL，无 WebView / 无 HTML+CSS），且**原生支持 OKLCH 色彩模型（`ui.Oklch`）、声明式状态到界面函数（State-to-UI）、`ui.Column`/`ui.Row` 链式布局与无样式基础原语（`ButtonBase` / `CheckboxBase`）**。

本指南说明如何将 AUI 标准无损映射到 MyGo Native UI。

---

## 1. 设计令牌映射：消费 OKLCH 与原生阴影降级

MyGo 原生支持 `ui.Oklch(l, c, h)`，因此可以直接从 `tokens/theme.{light,dark}.tokens.json` 的 `$extensions.aui.oklch` 自动生成 Go 主题结构体，无需经过近似色损换算：

```go
package auitheme

import "github.com/egoist/mygo/ui"

type Elevation struct {
    BorderWidth float32
    BorderColor ui.Color
    Shadows     []ShadowLayer // 严格取 shadows.tokens.json 的 nativeFallback (0..2 层)
}

type ShadowLayer struct {
    OffsetX, OffsetY, Blur, Spread float32
    Color                          ui.Color
}

type Theme struct {
    Appearance string // "light" | "dark"

    // Surfaces
    Page, Canvas, Surface, Inset, Field, Hover, HoverStrong ui.Color

    // Ink
    Ink, Ink2, Ink3, OnPrimary, OnAccent ui.Color

    // Borders
    Line, LineStrong, LineSoft, GridLine ui.Color

    // Accent & Semantics
    Accent, AccentInk, AccentTint       ui.Color
    Success, SuccessTint                ui.Color
    Warning, WarningTint                ui.Color
    Danger, DangerTint                  ui.Color

    // Elevation
    ElevHairline, ElevBtn, ElevCard, ElevRaised, ElevOverlay Elevation
}

func CoolSlateLight() Theme {
    line := ui.Oklch(0.946, 0.003, 264.542)
    lineStrong := ui.Oklch(0.912, 0.005, 258.326)
    return Theme{
        Appearance:  "light",
        Page:        ui.Oklch(0.985, 0.001, 286.376),
        Canvas:      ui.Oklch(0.961, 0.002, 247.84),
        Surface:     ui.Oklch(1.0, 0.0, 0.0),
        Inset:       ui.Oklch(0.979, 0.002, 247.839),
        Field:       ui.Oklch(0.961, 0.001, 286.375),
        Hover:       ui.Oklch(0.97, 0.002, 247.839),
        HoverStrong: ui.Oklch(0.933, 0.003, 247.86),
        Ink:         ui.Oklch(0.247, 0.006, 258.361),
        Ink2:        ui.Oklch(0.506, 0.01, 264.477),
        Ink3:        ui.Oklch(0.695, 0.009, 264.505),
        Line:        line,
        LineStrong:  lineStrong,
        Accent:      ui.Oklch(0.626, 0.205, 254.947),
        AccentInk:   ui.Oklch(0.556, 0.187, 255.617),
        AccentTint:  ui.Oklch(0.96, 0.019, 252.878),
        ElevCard: Elevation{
            BorderWidth: 1,
            BorderColor: line,
            Shadows: []ShadowLayer{
                {OffsetY: 1, Blur: 3, Color: ui.RGBA(0, 0, 0, 0.04)},
                {OffsetY: 6, Blur: 18, Color: ui.RGBA(0, 0, 0, 0.05)},
            },
        },
    }
}
```

### 动态标签混色函数（替代 CSS `color-mix`）
```go
// DeriveTagColors 实现 palette.tags.tokens.json 的单基色混色公式（直接复用 MyGo 原生 ui.Color.Mix）
func (p Palette) DeriveTagColors(base ui.Color) (fill, border, ink ui.Color) {
    if p.Dark {
        fill = p.Surface.Mix(base, 0.34)
        border = fill
        ink = ui.RGB(255, 255, 255).Mix(base, 0.86)
        return
    }
    fill = p.Surface.Mix(base, 0.18)
    border = p.Surface.Mix(base, 0.32)
    ink = p.Ink.Mix(base, 0.92)
    return
}
```

---

## 2. 立即模式声明式状态映射（Immediate-Mode State & Motion）

MyGo 每帧根据应用状态求值 `view(c *ui.Context)`，这使得 Go 原生控制流（`if` / `for`）与 Agent 协议天然契合，同时要求动画与微交互通过**显式状态结构体**管理：

1. **原子主题切换**：调用 `c.SetTheme(&uiTheme)`（指针入参）并替换当前 `theme.Palette`，下一帧即一次性全窗口原子重绘，**天然零过渡闪烁**；同时支持 `el.InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))`、`.FontFeatures("cv11", "ss01", "tnum")` 与 `ui.NewTester` 无界面 UI 测试（见完整可运行范例 [`examples/mygo/`](../examples/mygo/main.go)）。
2. **`GlideMenu` 滑动高亮实现**：
   - 在菜单状态结构体 `GlideState` 中保存 `targetTop, targetHeight, curTop, curHeight, alpha float32` 以及 `lastTick time.Time`。
   - 每帧按 `cubic-bezier(0.23, 1, 0.32, 1)` 或等效阻尼系数推进 `curTop/curHeight/alpha`；若未到达目标，请求下一帧重绘。
   - 绘制顺序：先绘制圆角矩形（`radius.chip` 或 `radius.control`，色值 `t.Hover`），再依次渲染各 `ButtonBase` 行前景。
3. **`LoadingState` 3×3 像素波前**：
   - 极为契合 GPU 绘制：用 `time.Since(startedAt)` 计算当前周期相位，直接绘制 9 个 `4×4px` 圆角矩形/圆点并设置各自 alpha（`0.15..1.0`），零图片资产依赖，CPU/GPU 占用近乎为零。
4. **`StreamText` 原生适配**：
   - 将字符流按 `stablePrefix` + `tail[0..6]` 拆分；`stablePrefix` 用 `t.Ink` 绘制，尾部最多 6 个字形分别设置递减 alpha `[0.95, 0.80, 0.65, 0.50, 0.35, 0.20]`，再拼接 `2px` 宽实心光标矩形。
5. **非阻塞 Agent 事件流接入**：
   - 使用 Go `chan StreamEvent` 接收 SSE / gRPC / 本地 Agent 协程推送，在主 UI 循环中合并更新 `ThreadState`（如 `trace.upsert`、`text.delta`、`approval.requested`）并触发 `c.Invalidate()`。

---

## 3. 推荐 MyGo 原语分层包结构

```text
aui/
├── theme/          # core_gen.go, light_gen.go, dark_gen.go, mix.go
├── protocol/       # event.go, turn.go, intent.go (对齐 agent-protocol.schema.json)
├── atoms/          # button.go (封装 ButtonBase), chip.go, pill.go, switch.go, ring.go, glide.go
├── primitives/     # loading.go, thinking.go, streaming.go, approval.go, toolchips.go,
│                   # taskrows.go, promptbar.go, codeblock.go, difftable.go, recordstable.go
└── harness/        # shell.go (Sidebar + TabBar + Thread + ArtifactPane + WorkspaceMode)
```

---

## 4. MyGo 特有工程注意事项

- **无双层描边**：在自定义卡片容器 helper `aui.Card(c, t)` 中统一注入 `Elevation` 的 `BorderWidth/BorderColor` 与 `Shadows`，业务组件不重复调用 `.Border(...)`。
- **大表格虚拟化**：`RecordsTable` 务必仅绘制视口可见行范围 `[firstRow..lastRow]`，并通过固定首列矩形叠加实现 Sticky Column。
- **高 DPI 细线对齐**：1px hairline 在 1x 屏幕对齐整数物理像素，在 2x/3x Retina 屏渲染为 `1.0 logical px`（避免亚像素发虚）。
- **无障碍与键盘焦点**：优先复用 MyGo 内置的 `ButtonBase`、`CheckboxBase` 与文本输入控件，确保 Tab 焦点遍历、键盘快捷键与原生 IME 组合输入正确工作。
