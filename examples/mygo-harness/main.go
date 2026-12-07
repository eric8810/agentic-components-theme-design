// Ice Cream Harness ("beautifului.dev/harness") built in pure-Go GPU native UI (MyGo v0.11.2).
// Consumes single-source AUI tokens from theme/tokens_gen.go.
package main

import (
	"fmt"
	"log"
	"strings"
	"time"

	"aui-harness-mygo/theme"
	"github.com/egoist/mygo"
	"github.com/egoist/mygo/ui"
)

const (
	repoURL     = "https://github.com/slev12397/beautiful-ui"
	cloneCmd    = "git clone https://github.com/slev12397/beautiful-ui.git"
	agentPrompt = `Add the Beautiful UI agent harness to my app.

Source (MIT): https://github.com/slev12397/beautiful-ui

1. Wire the UI primitives (thinking state, streaming text, approvals,
   tool chips, records/diff tables, recommendation cards, prompt bar)
   into the Ice Cream Harness shell.
2. Connect the scenarios to your backend agent API while keeping the
   design tokens, radii (6 / 8 / 10 / 14), hairline borders, and
   restrained GPU shadows intact.

Before writing any code, ask me for my stack and how my agent's API works.`
)

type HarnessApp struct {
	dark              bool
	sidebarCollapsed  bool
	workspaceMenuOpen bool
	activeNav         string // "chats" | "home" | "invite"
	searchOpen        bool
	searchQuery       string
	hoveredPrimary    int
	hoveredRecent     int

	chats            []*Chat
	activeChatID     int
	suggestionOffset int

	forkModalOpen    bool
	forkPromptCopied bool
	forkCloneCopied  bool
	connectNotice    string

	homeComposer   PromptBarState
	threadComposer PromptBarState

	startedAt  time.Time
	liveClock  bool
	nextChatID int
	nextMsgID  int
}

func newHarnessApp() *HarnessApp {
	return &HarnessApp{
		dark:           false,
		activeNav:      "home",
		hoveredPrimary: -1,
		hoveredRecent:  -1,
		chats: []*Chat{
			{ID: 1, Title: "", Messages: nil},
		},
		activeChatID:   1,
		nextChatID:     1,
		nextMsgID:      0,
		homeComposer:   PromptBarState{ModelIdx: 1, HoveredMenu: -1, HoveredMod: -1},
		threadComposer: PromptBarState{ModelIdx: 1, HoveredMenu: -1, HoveredMod: -1},
		startedAt:      time.Now(),
		liveClock:      false,
	}
}

func (a *HarnessApp) palette() theme.Palette {
	if a.dark {
		return theme.CoolSlateDark()
	}
	return theme.CoolSlateLight()
}

func (a *HarnessApp) activeChat() *Chat {
	for _, ch := range a.chats {
		if ch.ID == a.activeChatID {
			return ch
		}
	}
	if len(a.chats) == 0 {
		a.nextChatID++
		ch := &Chat{ID: a.nextChatID}
		a.chats = []*Chat{ch}
		a.activeChatID = ch.ID
		return ch
	}
	a.activeChatID = a.chats[0].ID
	return a.chats[0]
}

func (a *HarnessApp) appendExchange(ch *Chat, text string, scen ScenarioID) {
	if ch.Title == "" {
		runes := []rune(text)
		if len(runes) > 30 {
			ch.Title = strings.TrimSpace(string(runes[:30])) + "…"
		} else {
			ch.Title = text
		}
	}
	a.nextMsgID++
	ch.Messages = append(ch.Messages, &Msg{
		ID:        a.nextMsgID,
		User:      true,
		Text:      text,
		CreatedAt: time.Now(),
	})
	a.nextMsgID++
	ch.Messages = append(ch.Messages, newAssistantMsg(a.nextMsgID, scen))
	ch.ClosedPaneID = 0
}

func (a *HarnessApp) sendInActiveChat(text string, scen ScenarioID) {
	clean := strings.TrimSpace(text)
	if clean == "" {
		return
	}
	a.activeNav = "chats"
	a.workspaceMenuOpen = false
	ch := a.activeChat()
	a.appendExchange(ch, clean, scen)
}

func (a *HarnessApp) pickRecent(item RecentItem) {
	a.activeNav = "chats"
	a.workspaceMenuOpen = false
	prompt := item.Prompt
	if prompt == "" {
		prompt = item.Label
	}
	for _, existing := range a.chats {
		if existing.Title == item.Label {
			a.activeChatID = existing.ID
			existing.ReplayCount++
			existing.ClosedPaneID = 0
			for _, m := range existing.Messages {
				if !m.User {
					initScenarioState(m)
				}
			}
			return
		}
	}
	cur := a.activeChat()
	if len(cur.Messages) == 0 {
		cur.Title = item.Label
		a.appendExchange(cur, prompt, item.ID)
		return
	}
	a.nextChatID++
	nc := &Chat{ID: a.nextChatID, Title: item.Label}
	a.appendExchange(nc, prompt, item.ID)
	a.chats = append(a.chats, nc)
	a.activeChatID = nc.ID
}

func (a *HarnessApp) newChat() {
	a.activeNav = "home"
	a.workspaceMenuOpen = false
	a.nextChatID++
	nc := &Chat{ID: a.nextChatID}
	a.chats = append(a.chats, nc)
	a.activeChatID = nc.ID
}

func (a *HarnessApp) closeChat(id int) {
	rem := make([]*Chat, 0, len(a.chats))
	for _, ch := range a.chats {
		if ch.ID != id {
			rem = append(rem, ch)
		}
	}
	if len(rem) == 0 {
		a.nextChatID++
		nc := &Chat{ID: a.nextChatID}
		a.chats = []*Chat{nc}
		a.activeChatID = nc.ID
		a.activeNav = "home"
		return
	}
	a.chats = rem
	if a.activeChatID == id {
		a.activeChatID = rem[len(rem)-1].ID
	}
}

func (a *HarnessApp) latestPaneMsg(ch *Chat) *Msg {
	for i := len(ch.Messages) - 1; i >= 0; i-- {
		m := ch.Messages[i]
		if !m.User && scenarioHasPane(m.ScenarioID) {
			if m.ID == ch.ClosedPaneID {
				return nil
			}
			return m
		}
	}
	return nil
}

func (a *HarnessApp) latestWorkspaceMsg(ch *Chat) *Msg {
	for i := len(ch.Messages) - 1; i >= 0; i-- {
		m := ch.Messages[i]
		if !m.User && scenarioIsWorkspace(m.ScenarioID) && m.Workspace != nil {
			return m
		}
	}
	return nil
}

func (a *HarnessApp) activeAgentModal(ch *Chat) *AgentScreenState {
	for i := len(ch.Messages) - 1; i >= 0; i-- {
		m := ch.Messages[i]
		if !m.User && m.AgentScreen != nil && m.AgentScreen.ModalOpen {
			return m.AgentScreen
		}
	}
	return nil
}

// ── Root View ─────────────────────────────────────────────────────────────────

func (a *HarnessApp) view(c *ui.Context) {
	pal := a.palette()
	uiTheme := pal.ToUITheme()
	c.SetTheme(&uiTheme)

	ch := a.activeChat()
	wsMsg := a.latestWorkspaceMsg(ch)
	paneMsg := a.latestPaneMsg(ch)

	ui.Row(c).Fill().Background(pal.Canvas).Padding(10, 10, 10, 0).Gap(10).Children(func() {
		a.sidebar(c, pal, ch)

		if wsMsg != nil {
			// Spreadsheet Workspace Mode: RecordsTable main pane + 400px docked Chat / PropertyConfig
			ui.Column(c).Grow(1).FillHeight().Radius(theme.RadiusWindow).
				Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
				a.tabBar(c, pal)
				RecordsTable(c, pal, fmt.Sprintf("ws-%d", wsMsg.ID), wsMsg.Workspace)
				SpreadsheetViewBar(c, pal, fmt.Sprintf("wsbar-%d", wsMsg.ID), wsMsg.Workspace)
			})

			ui.Column(c).Width(400).FillHeight().Radius(theme.RadiusWindow).
				Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
				if wsMsg.Workspace.PropView != "" {
					PropertyConfigInspector(c, pal, fmt.Sprintf("prop-%d", wsMsg.ID), wsMsg.Workspace)
				} else {
					ui.Row(c).FillWidth().Height(44).Padding(0, 16).AlignItems(ui.Center).
						BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, "Chat").FontSize(13).FontWeight(600).TextColor(pal.Ink)
					})
					a.renderThread(c, pal, ch, true)
				}
			})
		} else {
			// Standard Chat / Home Empty State Mode
			ui.Column(c).Grow(1).FillHeight().Radius(theme.RadiusWindow).
				Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
				a.tabBar(c, pal)
				if len(ch.Messages) == 0 {
					a.emptyState(c, pal)
				} else {
					a.renderThread(c, pal, ch, false)
				}
			})

			// Optional 360px Right Artifact Pane
			if len(ch.Messages) > 0 && paneMsg != nil {
				ui.Column(c).Width(360).FillHeight().Radius(theme.RadiusWindow).
					Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
					ui.Row(c).FillWidth().Height(44).Padding(0, 12, 0, 16).AlignItems(ui.Center).
						BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, scenarioPaneTitle(paneMsg.ScenarioID)).FontSize(13).FontWeight(600).TextColor(pal.Ink)
						ui.Spacer(c)
						ui.Row(c).Gap(2).Shrink(0).Children(func() {
							AuiIconButton(c, pal, "pane-prev", "Previous pane", "‹", 24, false)
							AuiIconButton(c, pal, "pane-next", "Next pane", "›", 24, false)
							AuiIconButton(c, pal, "pane-more", "Pane options", "⋯", 24, false)
							if AuiIconButton(c, pal, "pane-close", "Close pane", "×", 24, false) {
								ch.ClosedPaneID = paneMsg.ID
							}
						})
					})
					ui.Scroll(c).Grow(1).FillWidth().Children(func() {
						ui.Column(c).FillWidth().Padding(16).Children(func() {
							a.renderPaneBody(c, pal, paneMsg)
						})
					})
				})
			}
		}
	})

	// Modals rendered cleanly above the workspace
	a.useThisModal(c, pal)
	AgentScreenModal(c, pal, a.activeAgentModal(ch), a.liveClock)
}

// ── SidebarNav ────────────────────────────────────────────────────────────────

func (a *HarnessApp) sidebar(c *ui.Context, pal theme.Palette, ch *Chat) {
	targetW := float32(224)
	if a.sidebarCollapsed {
		targetW = 52
	}
	sb := ui.Column(c.Key("sidebar-rail")).FillHeight().Clip().Padding(2, 8, 8, 8).Gap(6)
	w := sb.AnimateWith("sidebar-w", targetW, 280*time.Millisecond, easeOutExpo)

	rowW := float32(208)
	if a.sidebarCollapsed {
		rowW = 36
	}

	var wsTrigger ui.Element
	var hasWsTrigger bool
	sb.Width(w).Children(func() {
		// Workspace switcher + collapse button
		ui.Row(c).Height(40).Width(rowW).AlignItems(ui.Center).Gap(4).Children(func() {
			if !a.sidebarCollapsed {
				wsBtn := ui.ButtonBase(c.Key("ws-trigger")).Label("Creamery Ops").
					Grow(1).Height(32).Justify(ui.Start).Padding(0, 6).Gap(7).Radius(theme.RadiusControl)
				if wsBtn.Hovered() || a.workspaceMenuOpen {
					wsBtn.Background(pal.HoverStrong)
				}
				if wsBtn.Pressed() {
					wsBtn.Scale(0.98, 0.98)
				}
				wsBtn.Children(func() {
					ui.Row(c).Size(20, 20).Center().Radius(6).Background(pal.Ink).Shrink(0).Children(func() {
						ui.Text(c, "C").FontSize(11).FontWeight(700).TextColor(pal.OnPrimary)
					})
					ui.Text(c, "Creamery Ops").FontSize(13.5).FontWeight(600).TextColor(pal.Ink).SingleLine()
					ui.Spacer(c)
					ui.Text(c, "⌄").FontSize(12).TextColor(pal.Ink3).Shrink(0)
				})
				if wsBtn.Clicked() {
					a.workspaceMenuOpen = !a.workspaceMenuOpen
				}
				wsTrigger = wsBtn
				hasWsTrigger = true
			}

			toggleIcon := "←"
			toggleLabel := "Collapse sidebar"
			if a.sidebarCollapsed {
				toggleIcon = "→"
				toggleLabel = "Expand sidebar"
			}
			tBtn := ui.ButtonBase(c.Key("toggle-sidebar")).Label(toggleLabel).
				Size(32, 32).Center().Radius(theme.RadiusControl).Shrink(0)
			if tBtn.Hovered() {
				tBtn.Background(pal.HoverStrong)
			}
			if tBtn.Pressed() {
				tBtn.Scale(0.94, 0.94)
			}
			tBtn.Children(func() {
				ui.Text(c, toggleIcon).FontSize(13).TextColor(pal.Ink3)
			})
			if tBtn.Clicked() {
				a.sidebarCollapsed = !a.sidebarCollapsed
				if a.sidebarCollapsed {
					a.workspaceMenuOpen = false
					a.searchOpen = false
					a.searchQuery = ""
				}
			}
		})

		// Primary nav items (New chat, Home, Invite users 3/10) with gliding highlight
		type navEntry struct {
			key, label, icon, count string
		}
		primaryItems := []navEntry{
			{key: "new", label: "New chat", icon: "✎"},
			{key: "home", label: "Home", icon: "⌂"},
			{key: "invite", label: "Invite users", icon: "+", count: "3/10"},
		}
		activePrimary := -1
		for i, it := range primaryItems {
			if a.activeNav == it.key {
				activePrimary = i
			}
		}
		highlightPrimary := activePrimary
		if a.hoveredPrimary >= 0 && a.hoveredPrimary < len(primaryItems) {
			highlightPrimary = a.hoveredPrimary
		}

		navGroup := ui.Column(c.Key("sidebar-primary")).Width(rowW).Gap(2)
		navGroup.Children(func() {
			if highlightPrimary >= 0 {
				targetY := float32(highlightPrimary) * 34.0
				glideY := targetY
				if a.liveClock {
					glideY = navGroup.AnimateWith("prim-glide-y", targetY, 200*time.Millisecond, easeOutStrong)
				}
				ui.Box(c).Absolute().Top(glideY).Left(0).Size(rowW, 32).
					Radius(theme.RadiusControl).Background(pal.HoverStrong).PassThrough().ZIndex(0)
			}
			nextH := -1
			for i, it := range primaryItems {
				active := a.activeNav == it.key
				padX := float32(8)
				if a.sidebarCollapsed {
					padX = 8
				}
				row := ui.ButtonBase(c.Key("snav-"+it.key)).Label(it.label).
					Width(rowW).Height(32).Justify(ui.Start).Padding(0, padX).Gap(7).
					Radius(theme.RadiusControl).Clip().ZIndex(1)
				if row.Hovered() {
					nextH = i
				}
				if row.Pressed() {
					row.Scale(0.98, 0.98)
				}
				row.Children(func() {
					ink := pal.Ink2
					if active {
						ink = pal.Ink
					}
					ui.Row(c).Size(18, 18).Center().Shrink(0).Children(func() {
						ui.Text(c, it.icon).FontSize(13).TextColor(ink)
					})
					if !a.sidebarCollapsed {
						ui.Text(c, it.label).FontSize(13.5).FontWeight(500).TextColor(ink).SingleLine()
						ui.Spacer(c)
						if it.count != "" {
							ui.Text(c, it.count).FontSize(12).FontWeight(500).TextColor(pal.Ink3).FontFeatures("tnum").Shrink(0)
						}
					}
				})
				if row.Clicked() {
					switch it.key {
					case "new":
						a.newChat()
					case "home":
						a.activeNav = "home"
						if len(ch.Messages) > 0 {
							a.newChat()
						}
					default:
						a.activeNav = it.key
					}
				}
			}
			a.hoveredPrimary = nextH
		})

		// Searchable Chats section (hidden when collapsed)
		if !a.sidebarCollapsed {
			ui.Column(c).Grow(1).Width(rowW).Margin(8, 0, 0, 0).Gap(4).Clip().Children(func() {
				// Header / Search bar row
				ui.Row(c).Width(rowW).Height(32).AlignItems(ui.Center).Children(func() {
					if !a.searchOpen {
						ui.Row(c).Gap(6).Padding(0, 8).AlignItems(ui.Center).Children(func() {
							ui.Text(c, "⌄").FontSize(12).TextColor(pal.Ink3)
							ui.Text(c, "Chats").FontSize(12.5).FontWeight(500).TextColor(pal.Ink3)
						})
						ui.Spacer(c)
						if AuiIconButton(c, pal, "open-chat-search", "Search chats", "⌕", 28, false) {
							a.searchOpen = true
						}
					} else {
						ApplyElevation(
							ui.Row(c).FillWidth().Height(32).Padding(0, 4, 0, 8).Gap(6).AlignItems(ui.Center).
								Radius(theme.RadiusControl).Background(pal.Field),
							pal.ElevHairline,
						).Children(func() {
							ui.Text(c, "⌕").FontSize(12.5).TextColor(pal.Ink3).Shrink(0)
							ui.TextInputBase(c.Key("chat-search-input"), &a.searchQuery).
								Placeholder("Search chats").FontSize(12.5).TextColor(pal.Ink).Grow(1)
							if AuiIconButton(c, pal, "close-chat-search", "Close chat search", "×", 24, false) {
								a.searchOpen = false
								a.searchQuery = ""
							}
						})
					}
				})

				// Filtered Recents list with gliding highlight
				q := strings.ToLower(strings.TrimSpace(a.searchQuery))
				visible := make([]RecentItem, 0, len(recentChats))
				for _, item := range recentChats {
					if q == "" || strings.Contains(strings.ToLower(item.Label), q) {
						visible = append(visible, item)
					}
				}

				ui.Scroll(c).Grow(1).FillWidth().Children(func() {
					if len(visible) == 0 {
						ui.Text(c, "No chats found").FontSize(12.5).TextColor(pal.Ink3).Padding(8, 8)
						return
					}
					activeIdx := -1
					for i, it := range visible {
						if ch.Title == it.Label {
							activeIdx = i
							break
						}
					}
					hlIdx := activeIdx
					if a.hoveredRecent >= 0 && a.hoveredRecent < len(visible) {
						hlIdx = a.hoveredRecent
					}

					rGroup := ui.Column(c.Key("sidebar-recents")).FillWidth().Gap(2)
					rGroup.Children(func() {
						if hlIdx >= 0 {
							targetY := float32(hlIdx) * 34.0
							rGlideY := targetY
							if a.liveClock {
								rGlideY = rGroup.AnimateWith("rec-glide-y", targetY, 200*time.Millisecond, easeOutStrong)
							}
							ui.Box(c).Absolute().Top(rGlideY).Left(0).Right(0).Height(32).
								Radius(theme.RadiusControl).Background(pal.HoverStrong).PassThrough().ZIndex(0)
						}
						nextH := -1
						for i, item := range visible {
							active := ch.Title == item.Label
							btn := ui.ButtonBase(c.Key("recent-"+string(item.ID))).Label(item.Label).
								FillWidth().Height(32).Justify(ui.Start).Padding(0, 8).
								Radius(theme.RadiusControl).Clip().ZIndex(1)
							if btn.Hovered() {
								nextH = i
							}
							if btn.Pressed() {
								btn.Scale(0.98, 0.98)
							}
							btn.Children(func() {
								ink := pal.Ink2
								if active {
									ink = pal.Ink
								}
								ui.Text(c, item.Label).FontSize(13).FontWeight(500).TextColor(ink).SingleLine()
								ui.Spacer(c)
							})
							if btn.Clicked() {
								a.pickRecent(item)
							}
						}
						a.hoveredRecent = nextH
					})
				})
			})
		} else {
			ui.Spacer(c)
		}

		// Footer: Fork this button + ThemeToggle
		ui.Column(c).Width(rowW).Padding(10, 0, 0, 0).Gap(8).AlignItems(ui.Center).
			BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
			if !a.sidebarCollapsed {
				forkBtn := ui.ButtonBase(c.Key("fork-this-btn")).Label("Fork this").
					FillWidth().Height(32).Center().Gap(6).Radius(theme.RadiusControl).Background(pal.HoverStrong)
				if forkBtn.Hovered() {
					forkBtn.Background(pal.LineStrong)
				}
				if forkBtn.Pressed() {
					forkBtn.Scale(0.98, 0.98)
				}
				forkBtn.Children(func() {
					ui.Text(c, "⎇").FontSize(12.5).TextColor(pal.Ink2)
					ui.Text(c, "Fork this").FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
				})
				if forkBtn.Clicked() {
					a.forkModalOpen = true
					a.forkPromptCopied = false
					a.forkCloneCopied = false
				}
			}
			AuiThemeToggle(c, pal, &a.dark, a.sidebarCollapsed)
		})
	})

	// Workspace switcher dropdown menu overlay
	if a.workspaceMenuOpen && !a.sidebarCollapsed && hasWsTrigger {
		ui.Overlay(c, func() {
			menu := ApplyElevation(
				ui.Column(c.Key("ws-menu")).Width(240).Padding(6).Gap(2).Radius(theme.RadiusWindow).Background(pal.Surface).
					AttachTo(wsTrigger, ui.AnchorBottomLeft, ui.AnchorTopLeft).Margin(6, 0, 0, 0),
				pal.ElevOverlay,
			)
			menu.Children(func() {
				wsRow := ui.ButtonBase(c.Key("ws-current")).Label("Creamery Ops workspace").
					FillWidth().Height(38).Justify(ui.Start).Padding(0, 8).Gap(8).Radius(theme.RadiusControl)
				if wsRow.Hovered() {
					wsRow.Background(pal.HoverStrong)
				}
				wsRow.Children(func() {
					ui.Row(c).Size(22, 22).Center().Radius(7).Background(pal.Ink).Shrink(0).Children(func() {
						ui.Text(c, "C").FontSize(11).FontWeight(700).TextColor(pal.OnPrimary)
					})
					ui.Text(c, "Creamery Ops").FontSize(13).FontWeight(500).TextColor(pal.Ink).SingleLine()
					ui.Spacer(c)
					ui.Text(c, "✓").FontSize(13).TextColor(pal.Ink)
				})
				if wsRow.Clicked() {
					a.workspaceMenuOpen = false
				}

				ui.Box(c).FillWidth().Height(1).Background(pal.Line).Margin(4, 0)

				for _, it := range []struct{ icon, label string }{
					{"+", "New workspace"},
					{"⚙", "Workspace settings"},
					{"+", "Invite team members"},
				} {
					r := ui.ButtonBase(c.Key("wsm-"+it.label)).Label(it.label).
						FillWidth().Height(34).Justify(ui.Start).Padding(0, 8).Gap(8).Radius(theme.RadiusControl)
					if r.Hovered() {
						r.Background(pal.HoverStrong)
					}
					r.Children(func() {
						ui.Text(c, it.icon).FontSize(12.5).TextColor(pal.Ink2).Width(16)
						ui.Text(c, it.label).FontSize(13).TextColor(pal.Ink).SingleLine()
						ui.Spacer(c)
					})
					if r.Clicked() {
						a.workspaceMenuOpen = false
					}
				}

				ui.Box(c).FillWidth().Height(1).Background(pal.Line).Margin(4, 0)

				so := ui.ButtonBase(c.Key("wsm-signout")).Label("Sign out").
					FillWidth().Height(34).Justify(ui.Start).Padding(0, 8).Gap(8).Radius(theme.RadiusControl)
				if so.Hovered() {
					so.Background(pal.HoverStrong)
				}
				so.Children(func() {
					ui.Text(c, "↩").FontSize(12.5).TextColor(pal.Ink2).Width(16)
					ui.Text(c, "Sign out").FontSize(13).TextColor(pal.Ink).SingleLine()
					ui.Spacer(c)
				})
				if so.Clicked() {
					a.workspaceMenuOpen = false
				}
			})
			if menu.PressedOutside() {
				a.workspaceMenuOpen = false
			}
		})
	}
}

// ── Multi-Tab Bar ─────────────────────────────────────────────────────────────

func (a *HarnessApp) tabBar(c *ui.Context, pal theme.Palette) {
	ui.Row(c).FillWidth().Height(44).Padding(0, 8).Gap(4).AlignItems(ui.Center).
		BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
		for _, ch := range a.chats {
			isActive := ch.ID == a.activeChatID
			title := ch.Title
			if title == "" {
				title = "New chat"
			}
			tabBg := ui.Transparent
			fg := pal.Ink2
			if isActive {
				tabBg = pal.HoverStrong
				fg = pal.Ink
			}
			tabBox := ui.Row(c.Key(fmt.Sprintf("tab-wrap-%d", ch.ID))).Width(148).Height(28).
				Padding(0, 2, 0, 8).Gap(2).AlignItems(ui.Center).Radius(7).Background(tabBg).Shrink(0)
			if !isActive && tabBox.Hovered() {
				tabBox.Background(pal.Hover)
				fg = pal.Ink
			}
			tabBox.Children(func() {
				selBtn := ui.ButtonBase(c.Key(fmt.Sprintf("tab-sel-%d", ch.ID))).Label("Tab "+title).
					Grow(1).FillHeight().Justify(ui.Start).Clip()
				selBtn.Children(func() {
					ui.Text(c, title).FontSize(12.5).FontWeight(500).TextColor(fg).SingleLine()
				})
				if selBtn.Clicked() {
					a.activeChatID = ch.ID
				}

				closeLabel := "Close tab " + title
				if isActive {
					closeLabel = "Close tab"
				}
				closeBtn := ui.ButtonBase(c.Key(fmt.Sprintf("tab-close-%d", ch.ID))).Label(closeLabel).
					Size(22, 22).Center().Radius(5).Shrink(0)
				if closeBtn.Hovered() {
					closeBtn.Background(pal.HoverStrong)
				}
				if closeBtn.Pressed() {
					closeBtn.Scale(0.92, 0.92)
				}
				closeBtn.Children(func() {
					ui.Text(c, "×").FontSize(12).TextColor(pal.Ink3)
				})
				if closeBtn.Clicked() {
					a.closeChat(ch.ID)
				}
			})
		}

		// '+' New chat tab button
		if AuiIconButton(c, pal, "tab-new-btn", "New tab", "+", 28, false) {
			a.newChat()
		}
	})
}

// ── Home Empty State ──────────────────────────────────────────────────────────

func (a *HarnessApp) emptyState(c *ui.Context, pal theme.Palette) {
	ui.Scroll(c).Grow(1).FillWidth().Children(func() {
		ui.Column(c).FillWidth().Padding(56, 32, 48, 32).AlignItems(ui.Center).Children(func() {
			ui.Column(c).FillWidth().MaxWidth(680).AlignItems(ui.Start).Children(func() {
				ui.Text(c, "Hello Shane").FontSize(26).FontWeight(400).TextColor(pal.Ink3)
				ui.Text(c, "What can I help you with?").FontSize(26).FontWeight(400).TextColor(pal.Ink).Margin(2, 0, 24, 0)

				PromptBar(c, pal, "home-prompt", &a.homeComposer, "Ask anything about your creamery ops…", func(text string) {
					a.sendInActiveChat(text, matchScenario(text))
				})

				// 3 suggestion rows from the 7-item SUGGESTION_POOL
				ui.Column(c).FillWidth().Margin(22, 0, 0, 0).Gap(2).Children(func() {
					for i := 0; i < 3; i++ {
						item := suggestionPool[(a.suggestionOffset+i)%len(suggestionPool)]
						sBtn := ui.ButtonBase(c.Key(fmt.Sprintf("sugg-%d-%s", i, item.ID))).Label(item.Label).
							FillWidth().Justify(ui.Start).Height(38).Padding(0, 10).Gap(12).Radius(theme.RadiusControl)
						if sBtn.Hovered() {
							sBtn.Background(pal.Hover)
						}
						if sBtn.Pressed() {
							sBtn.Scale(0.99, 0.99)
						}
						sBtn.Children(func() {
							ui.Text(c, item.Glyph).FontSize(13.5).TextColor(pal.Ink3).Width(16).Shrink(0)
							ui.Text(c, item.Label).FontSize(14).TextColor(pal.Ink).SingleLine()
							ui.Spacer(c)
						})
						if sBtn.Clicked() {
							a.sendInActiveChat(item.Label, item.ID)
						}
					}

					// Secondary links row: Connect apps + Shuffle suggestions
					ui.Row(c).FillWidth().Margin(6, 0, 0, 0).Padding(0, 8).Gap(20).AlignItems(ui.Center).Children(func() {
						connBtn := ui.ButtonBase(c.Key("connect-apps-btn")).Label("Connect your apps for a better experience").
							Height(28).Gap(6).Radius(theme.RadiusChip)
						connCol := pal.Ink3
						if connBtn.Hovered() {
							connCol = pal.Ink
						}
						connBtn.Children(func() {
							ui.Text(c, "⋯").FontSize(13).TextColor(connCol)
							ui.Text(c, "Connect your apps for a better experience").FontSize(13).TextColor(connCol).SingleLine()
							ui.Text(c, "→").FontSize(12).TextColor(connCol)
						})
						if connBtn.Clicked() {
							a.connectNotice = "Connected Scoop Data, Slack, and Figma."
						}

						shufBtn := ui.ButtonBase(c.Key("shuffle-sugg-btn")).Label("Shuffle suggestions").
							Height(28).Gap(6).Radius(theme.RadiusChip)
						shufCol := pal.Ink3
						if shufBtn.Hovered() {
							shufCol = pal.Ink
						}
						if shufBtn.Pressed() {
							shufBtn.Scale(0.96, 0.96)
						}
						shufBtn.Children(func() {
							ui.Text(c, "↻").FontSize(12.5).TextColor(shufCol)
							ui.Text(c, "Shuffle suggestions").FontSize(13).TextColor(shufCol).SingleLine()
						})
						if shufBtn.Clicked() {
							a.suggestionOffset = (a.suggestionOffset + 3) % len(suggestionPool)
						}
					})

					if a.connectNotice != "" {
						ui.Text(c, a.connectNotice).FontSize(12).TextColor(pal.Success).Padding(6, 10, 0, 10)
					}
				})
			})
		})
	})
}

// ── Active Chat Thread + Floating PromptBar ───────────────────────────────────

func (a *HarnessApp) renderThread(c *ui.Context, pal theme.Palette, ch *Chat, narrow bool) {
	padX := float32(32)
	if narrow {
		padX = 16
	}

	ui.Column(c).Grow(1).FillWidth().Clip().Children(func() {
		ui.Scroll(c).Grow(1).FillWidth().Children(func() {
			ui.Column(c).FillWidth().Padding(24, padX, 152, padX).Gap(22).AlignItems(ui.Center).Children(func() {
				for _, m := range ch.Messages {
					rowCol := ui.Column(c).FillWidth()
					if !narrow {
						rowCol.MaxWidth(720)
					}
					rowCol.Children(func() {
						if m.User {
							ui.Row(c).FillWidth().Children(func() {
								ui.Spacer(c)
								ApplyElevation(
									ui.Row(c).Padding(8, 14).Radius(12).Background(pal.Field).MaxWidth(520),
									pal.ElevHairline,
								).Children(func() {
									ui.Text(c, m.Text).FontSize(13).LineHeight(1.5).TextColor(pal.Ink).Selectable()
								})
							})
							return
						}
						a.renderAssistantMessage(c, pal, m)
					})
				}
			})
		})

		// Soft bottom gradient fade mask (PassThrough so scrolling & clicks below never block)
		ui.Box(c).Absolute().Left(0).Right(0).Bottom(0).Height(140).PassThrough().
			LinearGradient(ui.LinearGradient{
				Angle: 0,
				Stops: []ui.GradientStop{
					{Color: pal.Page, At: 0},
					{Color: pal.Page, At: 0.64},
					{Color: pal.Page.Alpha(0), At: 1},
				},
			})

		// Floating composer bar
		compPadX := float32(28)
		compPadB := float32(20)
		if narrow {
			compPadX = 12
			compPadB = 12
		}
		ui.Column(c).Absolute().Left(0).Right(0).Bottom(0).Padding(0, compPadX, compPadB, compPadX).AlignItems(ui.Center).Children(func() {
			wrap := ui.Column(c).FillWidth()
			if !narrow {
				wrap.MaxWidth(720)
			}
			wrap.Children(func() {
				PromptBar(c, pal, fmt.Sprintf("thread-prompt-%d", ch.ID), &a.threadComposer, "Reply", func(text string) {
					a.sendInActiveChat(text, matchScenario(text))
				})
			})
		})
	})
}

// ── UseThisModal ("Fork this") ────────────────────────────────────────────────

func (a *HarnessApp) useThisModal(c *ui.Context, pal theme.Palette) {
	if !a.forkModalOpen {
		return
	}
	ui.DialogBase(c.Key("fork-this-dialog"), &a.forkModalOpen, func(backdrop, panel ui.Element) {
		backdrop.Background(ui.RGBA(0, 0, 0, 0.45)).Padding(24)
		ApplyElevation(
			panel.Width(520).MaxWidth(540).Radius(theme.RadiusWindow).Background(pal.Surface).Clip(),
			pal.ElevOverlay,
		).Children(func() {
			// Header
			ui.Row(c).FillWidth().Padding(20, 20, 14, 20).Gap(12).AlignItems(ui.Start).Children(func() {
				ui.Column(c).Grow(1).Gap(6).Children(func() {
					ui.Text(c, "Fork this harness").FontSize(16).FontWeight(600).TextColor(pal.Ink)
					ui.Text(c, "This whole harness is open source. Hand these instructions to your coding agent to drop it into your product.").
						FontSize(13).LineHeight(1.5).TextColor(pal.Ink2)
				})
				if AuiIconButton(c, pal, "close-fork-modal", "Close modal", "×", 30, false) {
					a.forkModalOpen = false
				}
			})

			// Body
			ui.Column(c).FillWidth().Padding(0, 20, 20, 20).Gap(12).Children(func() {
				ui.Text(c, "Give this to your agent").FontSize(12.5).FontWeight(500).TextColor(pal.Ink2)

				ApplyElevation(
					ui.Scroll(c).FillWidth().Height(150).Radius(theme.RadiusCard).Background(pal.Inset),
					pal.ElevHairline,
				).Children(func() {
					ui.Text(c, agentPrompt).FontSize(12).LineHeight(1.55).TextColor(pal.Ink2).Padding(12)
				})

				copyLabel := "Copy instructions"
				copyIcon := "⧉"
				if a.forkPromptCopied {
					copyLabel = "Copied to clipboard"
					copyIcon = "✓"
				}
				if AuiFullButton(c, pal, "copy-instructions-btn", copyIcon, copyLabel, BtnPrimary, false) {
					c.WriteClipboard(agentPrompt)
					a.forkPromptCopied = true
				}

				ui.Text(c, "Or clone it yourself").FontSize(12.5).FontWeight(500).TextColor(pal.Ink2).Margin(6, 0, 0, 0)

				ApplyElevation(
					ui.Row(c).FillWidth().Padding(6, 8, 6, 12).Gap(8).AlignItems(ui.Center).
						Radius(theme.RadiusControl).Background(pal.Inset),
					pal.ElevHairline,
				).Children(func() {
					ui.Text(c, "›_").Font("monospace").FontSize(12).TextColor(pal.Ink3).Shrink(0)
					ui.Text(c, cloneCmd).Font("monospace").FontSize(11.5).TextColor(pal.Ink2).Grow(1).SingleLine()
					cGlyph := "⧉"
					if a.forkCloneCopied {
						cGlyph = "✓"
					}
					if AuiIconButton(c, pal, "copy-clone-btn", "Copy clone command", cGlyph, 28, false) {
						c.WriteClipboard(cloneCmd)
						a.forkCloneCopied = true
					}
				})

				ui.Row(c).FillWidth().Padding(12, 0, 0, 0).AlignItems(ui.Center).
					BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
					ui.Text(c, "MIT licensed").FontSize(12).TextColor(pal.Ink3)
					ui.Spacer(c)
					if AuiButtonWithIcon(c, pal, "github-link-btn", "↗", "GitHub", BtnSecondary, false) {
						c.OpenURL(repoURL)
					}
				})
			})
		})
	})
}

func main() {
	app := newHarnessApp()
	app.liveClock = true
	mygo.App.WhenReady(func() {
		mygo.NewWindow(mygo.WindowOptions{
			Title:   "Ice Cream Harness · AUI MyGo Native GPU",
			Width:   1320,
			Height:  840,
			Content: ui.View(app.view),
		})
	})
	if err := mygo.App.Run(); err != nil {
		log.Fatal(err)
	}
}
