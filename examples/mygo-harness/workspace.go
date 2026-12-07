package main

import (
	"fmt"
	"math"
	"sort"
	"strings"

	"aui-harness-mygo/theme"
	"github.com/egoist/mygo/ui"
)

type Strength string

const (
	StrengthStrong   Strength = "strong"
	StrengthWeak     Strength = "weak"
	StrengthVeryWeak Strength = "veryweak"
	StrengthNone     Strength = "none"
)

type RecordRow struct {
	ID       string
	Name     string
	Tags     []string
	Last     string
	Strength Strength
	Website  string
}

type SpreadsheetView struct {
	Name  string
	Color ui.Color
	Count int
}

var spreadsheetViews = []SpreadsheetView{
	{Name: "Main", Color: ui.Oklch(0.55, 0.01, 264), Count: 60},
	{Name: "Gelato", Color: ui.Oklch(0.627, 0.23, 296.668), Count: 17},
	{Name: "Wholesale", Color: ui.Oklch(0.611, 0.21, 263.944), Count: 12},
	{Name: "Dairy-free", Color: ui.Oklch(0.671, 0.118, 219.351), Count: 9},
}

var competitorPool = []string{
	"Frost & Ladle",
	"Polar Pint Co.",
	"Meltwater Creamery",
	"Cirrus Scoops",
	"Golden Churn",
	"Velvet Freeze",
	"North Cone Collective",
	"Sundae Syndicate",
}

func competitorsFor(index int) string {
	return competitorPool[index%len(competitorPool)] + ", " + competitorPool[(index+3)%len(competitorPool)]
}

var initialSupplierRows = []RecordRow{
	{ID: "aurora", Name: "Aurora Scoops — Reykjavík", Tags: []string{"Gelato", "Seasonal"}, Last: "9 days ago", Strength: StrengthStrong, Website: "aurora-scoops.example.com"},
	{ID: "kumo", Name: "Kumo Creamery — Tokyo", Tags: []string{"B2C", "Cafe", "Vegan"}, Last: "3 weeks ago", Strength: StrengthStrong, Website: "kumo-creamery.example.com"},
	{ID: "sol-nieve", Name: "Sol y Nieve — Buenos Aires", Tags: []string{"Gelato", "Local"}, Last: "2 months ago", Strength: StrengthWeak, Website: "sol-y-nieve.example.com"},
	{ID: "maple-orbit", Name: "Maple Orbit — Montréal", Tags: []string{"B2B", "Wholesale", "Seasonal"}, Last: "15 days ago", Strength: StrengthWeak, Website: "maple-orbit.example.com"},
	{ID: "blue-fig", Name: "Blue Fig Gelato — Florence", Tags: []string{"Gelato", "Cafe"}, Last: "over 1 year ago", Strength: StrengthVeryWeak, Website: "blue-fig.example.com"},
	{ID: "sahara-swirl", Name: "Sahara Swirl — Marrakech", Tags: []string{"Sorbet", "Local"}, Last: "5 months ago", Strength: StrengthVeryWeak},
	{ID: "cloudberry", Name: "Cloudberry Cone — Helsinki", Tags: []string{"Dairy-free", "Seasonal"}, Last: "No contact", Strength: StrengthNone, Website: "cloudberry-cone.example.com"},
	{ID: "palm-sugar", Name: "Palm Sugar Creamery — Bangkok", Tags: []string{"B2C", "Vegan"}, Last: "3 months ago", Strength: StrengthVeryWeak, Website: "palm-sugar.example.com"},
	{ID: "cape-vanilla", Name: "Cape Vanilla Co. — Cape Town", Tags: []string{"Wholesale", "Imports"}, Last: "over 1 year ago", Strength: StrengthVeryWeak, Website: "cape-vanilla.example.com"},
	{ID: "andes-snow", Name: "Andes Snow Creamery — Quito", Tags: []string{"Gelato", "Catering"}, Last: "almost 2 years ago", Strength: StrengthVeryWeak},
	{ID: "tasman-sea", Name: "Tasman Sea Gelato — Hobart", Tags: []string{"Gelato", "Local"}, Last: "2 months ago", Strength: StrengthWeak, Website: "tasman-sea.example.com"},
	{ID: "silk-road", Name: "Silk Road Sorbet — Tbilisi", Tags: []string{"Sorbet", "Imports"}, Last: "about 1 month ago", Strength: StrengthWeak, Website: "silk-road.example.com"},
	{ID: "rosewater", Name: "Rosewater Kulfi — Jaipur", Tags: []string{"B2C", "Seasonal"}, Last: "2 months ago", Strength: StrengthVeryWeak},
	{ID: "lumen", Name: "Lumen Soft Serve — Copenhagen", Tags: []string{"Dairy-free", "Cafe"}, Last: "8 months ago", Strength: StrengthWeak, Website: "lumen-soft-serve.example.com"},
	{ID: "cacao-norte", Name: "Cacao Norte — Oaxaca", Tags: []string{"B2B", "Local", "Wholesale"}, Last: "about 2 years ago", Strength: StrengthNone, Website: "cacao-norte.example.com"},
	{ID: "pine-pistachio", Name: "Pine & Pistachio — Istanbul", Tags: []string{"Gelato", "Catering"}, Last: "about 1 month ago", Strength: StrengthVeryWeak},
	{ID: "ember-cone", Name: "Ember Cone Company — Seoul", Tags: []string{"B2C", "Vegan"}, Last: "15 days ago", Strength: StrengthWeak, Website: "ember-cone.example.com"},
	{ID: "coral-coast", Name: "Coral Coast Sorbet — Honolulu", Tags: []string{"Sorbet", "Local"}, Last: "9 days ago", Strength: StrengthStrong, Website: "coral-coast.example.com"},
	{ID: "sunbird", Name: "Sunbird Gelateria — Lisbon", Tags: []string{"Gelato", "Cafe"}, Last: "over 2 years ago", Strength: StrengthNone, Website: "sunbird.example.com"},
	{ID: "mooncake", Name: "Mooncake Ice Cream — Singapore", Tags: []string{"B2B", "Wholesale"}, Last: "about 1 month ago", Strength: StrengthVeryWeak, Website: "mooncake-ice-cream.example.com"},
	{ID: "juniper", Name: "Juniper & Cream — Vancouver", Tags: []string{"Dairy-free", "Catering"}, Last: "No contact", Strength: StrengthNone},
	{ID: "mango-moon", Name: "Mango Moon Gelato — Nairobi", Tags: []string{"Sorbet", "Vegan"}, Last: "almost 2 years ago", Strength: StrengthVeryWeak, Website: "mango-moon.example.com"},
	{ID: "fjord-fizz", Name: "Fjord Fizz Ice — Oslo", Tags: []string{"Dairy-free", "Seasonal"}, Last: "No contact", Strength: StrengthNone},
	{ID: "pampa", Name: "Pampa Creamery — Córdoba", Tags: []string{"B2C", "Local"}, Last: "12 months ago", Strength: StrengthVeryWeak, Website: "pampa-creamery.example.com"},
	{ID: "lotus-leaf", Name: "Lotus Leaf Scoops — Hanoi", Tags: []string{"Vegan", "Cafe"}, Last: "15 days ago", Strength: StrengthWeak},
	{ID: "saffron-sky", Name: "Saffron Sky Kulfi — Dubai", Tags: []string{"Imports", "Catering"}, Last: "almost 2 years ago", Strength: StrengthVeryWeak, Website: "saffron-sky.example.com"},
	{ID: "alpine-churn", Name: "Alpine Churn — Zürich", Tags: []string{"B2B", "Gelato", "Wholesale"}, Last: "4 days ago", Strength: StrengthStrong, Website: "alpine-churn.example.com"},
	{ID: "monsoon-mango", Name: "Monsoon Mango — Mumbai", Tags: []string{"Sorbet", "Vegan", "Catering"}, Last: "18 days ago", Strength: StrengthWeak, Website: "monsoon-mango.example.com"},
	{ID: "cedar-spoon", Name: "Cedar Spoon — Beirut", Tags: []string{"Cafe", "Local", "Seasonal"}, Last: "6 days ago", Strength: StrengthStrong, Website: "cedar-spoon.example.com"},
	{ID: "baltic-berry", Name: "Baltic Berry — Tallinn", Tags: []string{"Dairy-free", "Seasonal", "B2C"}, Last: "5 weeks ago", Strength: StrengthWeak, Website: "baltic-berry.example.com"},
	{ID: "delta-dairy", Name: "Delta Dairy Works — New Orleans", Tags: []string{"B2B", "Wholesale", "Local"}, Last: "2 days ago", Strength: StrengthStrong, Website: "delta-dairy.example.com"},
	{ID: "yuzu-yard", Name: "Yuzu Yard — Kyoto", Tags: []string{"Sorbet", "Cafe", "Seasonal"}, Last: "11 days ago", Strength: StrengthStrong, Website: "yuzu-yard.example.com"},
	{ID: "copper-cone", Name: "Copper Cone — Melbourne", Tags: []string{"Gelato", "Cafe", "B2C"}, Last: "about 1 month ago", Strength: StrengthWeak, Website: "copper-cone.example.com"},
	{ID: "mint-medina", Name: "Mint Medina — Tunis", Tags: []string{"Dairy-free", "Vegan", "Local"}, Last: "No contact", Strength: StrengthNone},
	{ID: "glacier-grove", Name: "Glacier Grove — Anchorage", Tags: []string{"Seasonal", "Local", "Catering"}, Last: "7 weeks ago", Strength: StrengthWeak, Website: "glacier-grove.example.com"},
	{ID: "orchard-cloud", Name: "Orchard Cloud — Lyon", Tags: []string{"Gelato", "Seasonal", "Cafe"}, Last: "5 days ago", Strength: StrengthStrong, Website: "orchard-cloud.example.com"},
	{ID: "tamarind-tide", Name: "Tamarind Tide — Chennai", Tags: []string{"Vegan", "Sorbet", "B2C"}, Last: "9 months ago", Strength: StrengthVeryWeak, Website: "tamarind-tide.example.com"},
	{ID: "amber-scoop", Name: "Amber Scoop — Prague", Tags: []string{"Gelato", "B2B"}, Last: "over 1 year ago", Strength: StrengthNone},
	{ID: "boreal-batch", Name: "Boreal Batch — Yellowknife", Tags: []string{"Dairy-free", "Local", "Seasonal"}, Last: "8 days ago", Strength: StrengthStrong, Website: "boreal-batch.example.com"},
	{ID: "coconut-commons", Name: "Coconut Commons — Manila", Tags: []string{"Vegan", "B2C", "Cafe"}, Last: "24 days ago", Strength: StrengthWeak, Website: "coconut-commons.example.com"},
	{ID: "dolomite-dairy", Name: "Dolomite Dairy — Bolzano", Tags: []string{"Gelato", "Wholesale"}, Last: "3 days ago", Strength: StrengthStrong, Website: "dolomite-dairy.example.com"},
	{ID: "equator-cream", Name: "Equator Cream — Kampala", Tags: []string{"B2B", "Catering", "Local"}, Last: "10 months ago", Strength: StrengthVeryWeak, Website: "equator-cream.example.com"},
	{ID: "hibiscus-house", Name: "Hibiscus House — Accra", Tags: []string{"Sorbet", "Cafe"}, Last: "6 weeks ago", Strength: StrengthWeak, Website: "hibiscus-house.example.com"},
	{ID: "lagoon-ladle", Name: "Lagoon Ladle — Venice", Tags: []string{"Gelato", "Seasonal", "Catering"}, Last: "7 days ago", Strength: StrengthStrong, Website: "lagoon-ladle.example.com"},
	{ID: "midnight-milk", Name: "Midnight Milk — Tromsø", Tags: []string{"Dairy-free", "Vegan", "Wholesale"}, Last: "No contact", Strength: StrengthNone},
	{ID: "nomad-nougat", Name: "Nomad Nougat — Ulaanbaatar", Tags: []string{"Imports", "B2B"}, Last: "almost 2 years ago", Strength: StrengthNone, Website: "nomad-nougat.example.com"},
	{ID: "olive-snow", Name: "Olive Snow — Athens", Tags: []string{"Gelato", "Cafe", "Local"}, Last: "4 days ago", Strength: StrengthStrong, Website: "olive-snow.example.com"},
	{ID: "pacific-pear", Name: "Pacific Pear — Valparaíso", Tags: []string{"Sorbet", "Seasonal"}, Last: "2 months ago", Strength: StrengthWeak, Website: "pacific-pear.example.com"},
	{ID: "quartz-cone", Name: "Quartz Cone — Denver", Tags: []string{"B2C", "Wholesale"}, Last: "10 days ago", Strength: StrengthStrong, Website: "quartz-cone.example.com"},
	{ID: "red-lantern", Name: "Red Lantern Creamery — Taipei", Tags: []string{"Cafe", "Vegan"}, Last: "about 1 month ago", Strength: StrengthWeak, Website: "red-lantern.example.com"},
	{ID: "salt-silk", Name: "Salt & Silk — Muscat", Tags: []string{"Imports", "Catering", "Gelato"}, Last: "8 months ago", Strength: StrengthVeryWeak, Website: "salt-and-silk.example.com"},
	{ID: "tropic-churn", Name: "Tropic Churn — San Juan", Tags: []string{"Sorbet", "Local", "B2C"}, Last: "6 days ago", Strength: StrengthStrong, Website: "tropic-churn.example.com"},
	{ID: "umber-cream", Name: "Umber Cream — Warsaw", Tags: []string{"B2B", "Wholesale", "Cafe"}, Last: "5 weeks ago", Strength: StrengthWeak, Website: "umber-cream.example.com"},
	{ID: "vanilla-vale", Name: "Vanilla Vale — Antananarivo", Tags: []string{"Imports", "Local"}, Last: "No contact", Strength: StrengthNone},
	{ID: "willow-whip", Name: "Willow Whip — Portland", Tags: []string{"Dairy-free", "Vegan", "Cafe"}, Last: "3 days ago", Strength: StrengthStrong, Website: "willow-whip.example.com"},
	{ID: "zenith-gelato", Name: "Zenith Gelato — Auckland", Tags: []string{"Gelato", "Seasonal"}, Last: "3 weeks ago", Strength: StrengthWeak, Website: "zenith-gelato.example.com"},
	{ID: "apricot-atlas", Name: "Apricot Atlas — Algiers", Tags: []string{"Sorbet", "Imports"}, Last: "11 months ago", Strength: StrengthVeryWeak, Website: "apricot-atlas.example.com"},
	{ID: "black-sesame", Name: "Black Sesame Social — Bandung", Tags: []string{"Vegan", "Cafe", "B2C"}, Last: "9 days ago", Strength: StrengthStrong, Website: "black-sesame.example.com"},
	{ID: "crimson-clover", Name: "Crimson Clover — Brussels", Tags: []string{"Gelato", "Wholesale", "Catering"}, Last: "2 months ago", Strength: StrengthWeak, Website: "crimson-clover.example.com"},
	{ID: "dragonfruit-dock", Name: "Dragonfruit Dock — Shenzhen", Tags: []string{"Sorbet", "B2B", "Wholesale"}, Last: "No contact", Strength: StrengthNone},
}

type columnMeta struct {
	Type   string
	Tool   string
	Inputs string
	Prompt string
}

var columnMetas = map[string]columnMeta{
	"Company":             {Type: "Text", Tool: "User input"},
	"Categories":          {Type: "Multi select", Tool: "Sprinkles 5", Inputs: "Company", Prompt: "Tag each Company with its market categories."},
	"Last interaction":    {Type: "Date", Tool: "User input"},
	"Connection strength": {Type: "Single select", Tool: "Sprinkles 5", Inputs: "Last interaction", Prompt: "Score the relationship from Last interaction."},
	"Links":               {Type: "URL", Tool: "Web search", Inputs: "Company", Prompt: "Find the website for Company."},
	"Competitors":         {Type: "Text", Tool: "Web search", Inputs: "Company", Prompt: "Find competitors for Company."},
}

var newPropTypes = []string{"Text", "Multi select", "Single select", "URL", "Collection", "JSON"}

type RecordsTableState struct {
	Selected     map[string]bool
	SortKey      string // "name" | "last" | "strength"
	SortDir      int    // 1 | -1
	ActiveCol    string // column header config bar open
	ColGrounding bool
	AddMenuOpen  bool
	AIAdded      bool
	PinnedCols   map[string]bool
	Recomputed   int
	PropView     string // "" = chat, else "Main" | "Gelato" | "Wholesale" | "Dairy-free"
	PropGround   bool
	PropRecomp   bool
	PropNotice   string
}

func newRecordsTableState() *RecordsTableState {
	return &RecordsTableState{
		Selected:   map[string]bool{},
		SortKey:    "name",
		SortDir:    1,
		PinnedCols: map[string]bool{},
	}
}

func strengthInfo(pal theme.Palette, s Strength) (label string, col ui.Color, rank int) {
	switch s {
	case StrengthStrong:
		return "Very strong", pal.Success, 3
	case StrengthWeak:
		return "Weak", pal.Warning, 2
	case StrengthVeryWeak:
		return "Very weak", pal.Danger, 1
	default:
		return "No communication", pal.Ink3, 0
	}
}

func (st *RecordsTableState) filteredAndSortedRows() []RecordRow {
	rows := make([]RecordRow, 0, len(initialSupplierRows))
	for _, r := range initialSupplierRows {
		if st.PropView != "" && st.PropView != "Main" {
			if !containsStr(r.Tags, st.PropView) {
				continue
			}
		}
		rows = append(rows, r)
	}
	sort.SliceStable(rows, func(i, j int) bool {
		var cmp int
		switch st.SortKey {
		case "last":
			cmp = strings.Compare(rows[i].Last, rows[j].Last)
		case "strength":
			_, _, ri := strengthInfo(theme.Palette{}, rows[i].Strength)
			_, _, rj := strengthInfo(theme.Palette{}, rows[j].Strength)
			cmp = ri - rj
		default:
			cmp = strings.Compare(rows[i].Name, rows[j].Name)
		}
		if st.SortDir < 0 {
			return cmp > 0
		}
		return cmp < 0
	})
	return rows
}

func (st *RecordsTableState) toggleSort(key string) {
	if st.SortKey == key {
		st.SortDir *= -1
	} else {
		st.SortKey = key
		st.SortDir = 1
	}
}

func tableCheckbox(c *ui.Context, pal theme.Palette, key, label string, checked, mixed bool, onToggle func()) {
	b := ui.ButtonBase(c.Key(key)).Label(label).Size(16, 16).Center().Radius(4).Shrink(0)
	if checked || mixed {
		b.Background(pal.Accent)
	} else {
		b.Background(pal.Surface).Border(1.5, pal.LineStrong)
		if b.Hovered() {
			b.Border(1.5, pal.Ink3)
		}
	}
	b.Children(func() {
		if mixed {
			ui.Box(c).Size(8, 2).Radius(1).Background(ui.RGB(255, 255, 255))
		} else if checked {
			ui.Text(c, "✓").FontSize(10).FontWeight(700).TextColor(ui.RGB(255, 255, 255))
		}
	})
	if b.Clicked() && onToggle != nil {
		onToggle()
	}
}

// RecordsTable renders the interactive AI spreadsheet grid + inline column property config + Add AI Competitors column.
func RecordsTable(c *ui.Context, pal theme.Palette, key string, st *RecordsTableState) {
	rows := st.filteredAndSortedRows()
	selectedCount := 0
	for _, r := range rows {
		if st.Selected[r.ID] {
			selectedCount++
		}
	}
	allSelected := len(rows) > 0 && selectedCount == len(rows)
	partiallySelected := selectedCount > 0 && !allSelected

	// Compact column sizing so default columns + '+' fit cleanly in 626px,
	// and Competitors sits comfortably visible when added (with ScrollBoth for overflow).
	wCompany := float32(190)
	wCats := float32(152)
	wLast := float32(98)
	wStrength := float32(114)
	wLinks := float32(74)
	wAI := float32(148)
	wAction := float32(36)
	if st.AIAdded {
		wCompany = 150
		wCats = 110
		wLast = 80
		wStrength = 92
		wLinks = 54
		wAI = 144
		wAction = 34
	}
	totalW := wCompany + wCats + wLast + wStrength + wLinks + wAction
	if st.AIAdded {
		totalW += wAI
	}

	ui.Column(c).Grow(1).FillWidth().Clip().Children(func() {
		// Inline column property config bar when a column header is clicked
		if st.ActiveCol != "" {
			meta := columnMetas[st.ActiveCol]
			ui.Row(c).FillWidth().Padding(8, 12).Gap(10).AlignItems(ui.Center).
				Background(pal.Inset).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
				ui.Text(c, st.ActiveCol).FontSize(12.5).FontWeight(600).TextColor(pal.Ink).Shrink(0)
				AuiChip(c, pal, meta.Type, false)
				AuiChip(c, pal, meta.Tool, meta.Tool == "Sprinkles 5")
				if meta.Prompt != "" {
					ui.Text(c, meta.Prompt).FontSize(11.5).TextColor(pal.Ink2).Grow(1).SingleLine()
				} else {
					ui.Spacer(c)
				}
				AuiSwitch(c, pal, key+"-col-ground", "Column grounding", &st.ColGrounding)
				if st.ActiveCol == "Competitors" {
					if AuiButton(c, pal, key+"-hide-ai", "Hide from view", BtnQuiet, false) {
						st.AIAdded = false
						st.ActiveCol = ""
					}
				}
				if AuiButton(c, pal, key+"-gocalc", "Go calculate", BtnSecondary, false) {
					st.Recomputed++
					st.ActiveCol = ""
				}
				if AuiIconButton(c, pal, key+"-close-colcfg", "Close column config", "×", 22, false) {
					st.ActiveCol = ""
				}
			})
		}

		// Inline "+ New property" picker bar when '+' is clicked
		if st.AddMenuOpen {
			ui.Row(c).FillWidth().Padding(8, 12).Gap(6).AlignItems(ui.Center).Wrap().
				Background(pal.Surface).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
				ui.Text(c, "New property:").FontSize(12).FontWeight(600).TextColor(pal.Ink2).Shrink(0)
				for _, pt := range newPropTypes {
					if AuiButton(c, pal, key+"-addtype-"+pt, pt, BtnSecondary, false) {
						st.AIAdded = true
						st.AddMenuOpen = false
						st.ActiveCol = "Competitors"
					}
				}
				ui.Spacer(c)
				if AuiIconButton(c, pal, key+"-close-add", "Close new property menu", "×", 22, false) {
					st.AddMenuOpen = false
				}
			})
		}

		// Scrollable grid
		ui.ScrollBoth(c).Grow(1).FillWidth().Children(func() {
			ui.Column(c).Width(totalW).Children(func() {
				// Header row
				headerCell := func(label string, w float32, sortKey string, leading func()) {
					selected := st.ActiveCol == label
					cell := ui.Row(c).Width(w).Height(36).Padding(0, 8).Gap(6).AlignItems(ui.Center).
						BorderWidth(0, 1, 1, 0).BorderColor(pal.Line)
					if selected {
						cell.Background(pal.AccentTint)
					} else {
						cell.Background(pal.Page)
					}
					cell.Children(func() {
						if leading != nil {
							leading()
						}
						btn := ui.ButtonBase(c.Key(key+"-hdr-"+label)).Label("Configure "+label).
							Grow(1).FillHeight().Justify(ui.Start).Gap(4).Clip()
						btn.Children(func() {
							ui.Text(c, label).FontSize(12).FontWeight(500).TextColor(pal.Ink2).SingleLine()
						})
						if btn.Clicked() {
							st.AddMenuOpen = false
							if st.ActiveCol == label {
								st.ActiveCol = ""
							} else {
								st.ActiveCol = label
							}
						}
						if sortKey != "" {
							arrow := "↕"
							col := pal.Ink3
							if st.SortKey == sortKey {
								col = pal.Ink
								if st.SortDir > 0 {
									arrow = "↓"
								} else {
									arrow = "↑"
								}
							}
							sb := ui.ButtonBase(c.Key(key+"-sort-"+sortKey)).Label("Sort by "+label).
								Size(18, 18).Center().Radius(4).Shrink(0)
							if sb.Hovered() {
								sb.Background(pal.Hover)
							}
							sb.Children(func() {
								ui.Text(c, arrow).FontSize(10.5).TextColor(col)
							})
							if sb.Clicked() {
								st.toggleSort(sortKey)
							}
						}
					})
				}

				ui.Row(c).Width(totalW).Children(func() {
					headerCell("Company", wCompany, "name", func() {
						tableCheckbox(c, pal, key+"-sel-all", "Select all companies", allSelected, partiallySelected, func() {
							if allSelected {
								for _, r := range rows {
									delete(st.Selected, r.ID)
								}
							} else {
								for _, r := range rows {
									st.Selected[r.ID] = true
								}
							}
						})
					})
					headerCell("Categories", wCats, "", nil)
					headerCell("Last interaction", wLast, "last", nil)
					headerCell("Connection strength", wStrength, "strength", nil)
					headerCell("Links", wLinks, "", nil)
					if st.AIAdded {
						headerCell("Competitors", wAI, "", nil)
					}
					// '+' Add AI property header cell
					ui.Row(c).Width(wAction).Height(36).Center().
						Background(pal.Page).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						if AuiIconButton(c, pal, key+"-add-prop", "New property", "+", 24, false) {
							st.ActiveCol = ""
							st.AddMenuOpen = !st.AddMenuOpen
						}
					})
				})

				// Data rows
				for idx, r := range rows {
					isSel := st.Selected[r.ID]
					sLabel, sCol, _ := strengthInfo(pal, r.Strength)

					rowBg := pal.Page
					if isSel {
						rowBg = pal.AccentTint
					}

					ui.Row(c).Width(totalW).Height(35).Background(rowBg).Children(func() {
						// Company cell
						ui.Row(c).Width(wCompany).FillHeight().Padding(0, 8).Gap(6).AlignItems(ui.Center).
							BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
							ui.Textf(c, "%d", idx+1).Font("monospace").FontSize(10.5).TextColor(pal.Ink3).
								FontFeatures("tnum").Width(16).Shrink(0)
							tableCheckbox(c, pal, key+"-chk-"+r.ID, "Select "+r.Name, isSel, false, func() {
								if st.Selected[r.ID] {
									delete(st.Selected, r.ID)
								} else {
									st.Selected[r.ID] = true
								}
							})
							ui.Row(c).Size(17, 17).Center().Radius(4).Background(pal.Field).Border(1, pal.Line).Shrink(0).Children(func() {
								ui.Text(c, r.Name[:1]).FontSize(9.5).FontWeight(600).TextColor(pal.Ink2)
							})
							ui.Text(c, r.Name).FontSize(12).FontWeight(500).TextColor(pal.Ink).Grow(1).SingleLine()
						})

						// Categories cell
						ui.Row(c).Width(wCats).FillHeight().Padding(0, 6).Gap(4).AlignItems(ui.Center).
							BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
							maxShow := 2
							if st.AIAdded && len(r.Tags) > 1 {
								maxShow = 1
							} else if len(r.Tags) >= 3 && len(r.Tags[0])+len(r.Tags[1]) > 12 {
								maxShow = 1
							}
							for ti, tag := range r.Tags {
								if ti >= maxShow {
									ui.Textf(c, "+%d", len(r.Tags)-maxShow).FontSize(10.5).TextColor(pal.Ink3).Shrink(0)
									break
								}
								AuiTagChip(c, pal, tag)
							}
						})

						// Last interaction cell
						ui.Row(c).Width(wLast).FillHeight().Padding(0, 8).AlignItems(ui.Center).
							BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
							col := pal.Ink2
							if r.Last == "No contact" {
								col = pal.Ink3
							}
							ui.Text(c, r.Last).FontSize(12).TextColor(col).SingleLine()
						})

						// Connection strength cell
						ui.Row(c).Width(wStrength).FillHeight().Padding(0, 8).Gap(6).AlignItems(ui.Center).
							BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
							ui.Box(c).Size(7, 7).Radius(theme.RadiusPill).Background(sCol).Shrink(0)
							ui.Text(c, sLabel).FontSize(12).TextColor(pal.Ink2).SingleLine()
						})

						// Links cell
						ui.Row(c).Width(wLinks).FillHeight().Padding(0, 8).AlignItems(ui.Center).
							BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
							if r.Website != "" {
								ui.Text(c, r.Website).Font("monospace").FontSize(10.5).TextColor(pal.AccentInk).SingleLine()
							} else {
								ui.Text(c, "—").FontSize(12).TextColor(pal.Ink3)
							}
						})

						// Optional AI Competitors cell
						if st.AIAdded {
							ui.Row(c).Width(wAI).FillHeight().Padding(0, 8).AlignItems(ui.Center).
								BorderWidth(0, 1, 1, 0).BorderColor(pal.Line).Clip().Children(func() {
								ui.Text(c, competitorsFor(idx)).FontSize(11.5).TextColor(pal.Ink).SingleLine()
							})
						}

						// Trailing action column filler
						ui.Box(c).Width(wAction).FillHeight().BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
					})
				}

				// Footer calculation row
				sumRank := 0
				linkCount := 0
				for _, r := range rows {
					_, _, rk := strengthInfo(pal, r.Strength)
					sumRank += rk
					if r.Website != "" {
						linkCount++
					}
				}
				avgPct := 0
				if len(rows) > 0 {
					avgPct = int(math.Round(float64(sumRank) / float64(len(rows)*3) * 100))
				}

				ui.Row(c).Width(totalW).Height(34).Background(pal.Inset).Children(func() {
					ui.Row(c).Width(wCompany).FillHeight().Padding(0, 10).AlignItems(ui.Center).
						BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
						ui.Textf(c, "%d count", len(rows)).FontSize(11.5).FontWeight(500).TextColor(pal.Ink2).FontFeatures("tnum")
					})
					ui.Row(c).Width(wCats).FillHeight().Padding(0, 8).AlignItems(ui.Center).
						BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, "+ Add calculation").FontSize(11.5).TextColor(pal.Ink3).SingleLine()
					})
					ui.Row(c).Width(wLast).FillHeight().Padding(0, 8).AlignItems(ui.Center).
						BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, "—").FontSize(11.5).TextColor(pal.Ink3)
					})
					ui.Row(c).Width(wStrength).FillHeight().Padding(0, 8).Gap(5).AlignItems(ui.Center).
						BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
						ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(pal.Warning).Shrink(0)
						ui.Textf(c, "%d%% avg", avgPct).FontSize(11.5).TextColor(pal.Ink2).FontFeatures("tnum").SingleLine()
					})
					ui.Row(c).Width(wLinks).FillHeight().Padding(0, 8).AlignItems(ui.Center).
						BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
						ui.Textf(c, "%d links", linkCount).FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
					})
					if st.AIAdded {
						ui.Row(c).Width(wAI).FillHeight().Padding(0, 8).AlignItems(ui.Center).
							BorderWidth(0, 1, 0, 0).BorderColor(pal.Line).Children(func() {
							ui.Textf(c, "%d filled", len(rows)).FontSize(11.5).TextColor(pal.Success).FontFeatures("tnum").SingleLine()
						})
					}
					ui.Box(c).Width(wAction).FillHeight()
				})
			})
		})
	})
}

// SpreadsheetViewBar renders the bottom 40px views bar (Sort & filter, Main 60, Gelato 17, Wholesale 12, Dairy-free 9, + New view).
func SpreadsheetViewBar(c *ui.Context, pal theme.Palette, key string, st *RecordsTableState) {
	ui.Row(c).FillWidth().Height(40).Padding(0, 8).Gap(4).AlignItems(ui.Center).
		BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Background(pal.Page).Children(func() {
		sfBtn := ui.ButtonBase(c.Key(key+"-sortfilter")).Label("Sort & filter").
			Height(28).Padding(0, 8).Gap(5).Radius(7).Shrink(0)
		if sfBtn.Hovered() {
			sfBtn.Background(pal.Hover)
		}
		sfBtn.Children(func() {
			ui.Text(c, "☰").FontSize(11).TextColor(pal.Ink3)
			ui.Text(c, "Sort & filter").FontSize(12).FontWeight(500).TextColor(pal.Ink2).SingleLine()
		})
		if sfBtn.Clicked() {
			st.toggleSort("strength")
		}

		ui.Box(c).Size(1, 16).Background(pal.Line).Margin(0, 4).Shrink(0)

		for _, v := range spreadsheetViews {
			active := st.PropView == v.Name
			vb := ui.ButtonBase(c.Key(key+"-view-"+v.Name)).Label(fmt.Sprintf("%s %d", v.Name, v.Count)).
				Height(28).Padding(0, 8).Gap(6).Radius(7).Shrink(0)
			fg := pal.Ink2
			if active {
				vb.Background(pal.HoverStrong)
				fg = pal.Ink
			} else if vb.Hovered() {
				vb.Background(pal.Hover)
				fg = pal.Ink
			}
			vb.Children(func() {
				dotCol := v.Color
				if v.Name == "Main" {
					dotCol = pal.Ink3
				}
				ui.Box(c).Size(8, 8).Radius(2).Border(1.5, dotCol).Shrink(0)
				ui.Text(c, v.Name).FontSize(12).FontWeight(500).TextColor(fg).SingleLine()
				ui.Textf(c, "%d", v.Count).FontSize(11).TextColor(pal.Ink3).FontFeatures("tnum").Shrink(0)
			})
			if vb.Clicked() {
				if st.PropView == v.Name {
					st.PropView = ""
				} else {
					st.PropView = v.Name
					st.PropRecomp = false
					st.PropNotice = ""
				}
			}
		}

		nvBtn := ui.ButtonBase(c.Key(key+"-new-view")).Label("New view").
			Height(28).Padding(0, 8).Gap(4).Radius(7).Shrink(0)
		if nvBtn.Hovered() {
			nvBtn.Background(pal.Hover)
		}
		nvBtn.Children(func() {
			ui.Text(c, "+").FontSize(13).TextColor(pal.Ink3)
			ui.Text(c, "New view").FontSize(12).FontWeight(500).TextColor(pal.Ink3).SingleLine()
		})
		if nvBtn.Clicked() {
			st.PropView = "Main"
		}
	})
}

// PropertyConfigInspector renders the 400px right inspector pane for a selected spreadsheet view.
func PropertyConfigInspector(c *ui.Context, pal theme.Palette, key string, st *RecordsTableState) {
	viewIdx := 0
	for i, v := range spreadsheetViews {
		if v.Name == st.PropView {
			viewIdx = i
			break
		}
	}

	ui.Column(c).Fill().Children(func() {
		// Header bar
		ui.Row(c).FillWidth().Height(44).Padding(0, 12, 0, 16).AlignItems(ui.Center).
			BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Text(c, "Property configuration").FontSize(13).FontWeight(600).TextColor(pal.Ink).SingleLine()
			ui.Spacer(c)
			ui.Row(c).Gap(2).Shrink(0).Children(func() {
				if AuiIconButton(c, pal, key+"-pv-prev", "Previous view", "‹", 24, false) {
					next := (viewIdx + len(spreadsheetViews) - 1) % len(spreadsheetViews)
					st.PropView = spreadsheetViews[next].Name
				}
				if AuiIconButton(c, pal, key+"-pv-next", "Next view", "›", 24, false) {
					next := (viewIdx + 1) % len(spreadsheetViews)
					st.PropView = spreadsheetViews[next].Name
				}
				if AuiIconButton(c, pal, key+"-pv-close", "Back to chat", "×", 24, false) {
					st.PropView = ""
				}
			})
		})

		ui.Scroll(c).Grow(1).FillWidth().Children(func() {
			ui.Column(c).FillWidth().Padding(16).Gap(16).Children(func() {
				ui.Text(c, st.PropView+" suppliers").FontSize(14).FontWeight(600).TextColor(pal.Ink)

				// Metadata rows
				ui.Column(c).FillWidth().Gap(12).Children(func() {
					ui.Row(c).FillWidth().AlignItems(ui.Center).Children(func() {
						ui.Text(c, "Type").FontSize(13).TextColor(pal.Ink3)
						ui.Spacer(c)
						ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
							ui.Text(c, "≡").FontSize(13).TextColor(pal.Ink2)
							ui.Text(c, "View filter").FontSize(13).FontWeight(500).TextColor(pal.Ink)
						})
					})
					ui.Row(c).FillWidth().AlignItems(ui.Center).Children(func() {
						ui.Text(c, "Model").FontSize(13).TextColor(pal.Ink3)
						ui.Spacer(c)
						ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
							ui.Text(c, "✦").FontSize(13).TextColor(pal.Accent)
							ui.Text(c, "Sprinkles 5").FontSize(13).FontWeight(500).TextColor(pal.Ink)
						})
					})
					ui.Row(c).FillWidth().AlignItems(ui.Center).Children(func() {
						ui.Text(c, "Grounding").FontSize(13).TextColor(pal.Ink3)
						ui.Spacer(c)
						AuiSwitch(c, pal, key+"-prop-grounding", "Toggle Grounding", &st.PropGround)
					})
				})

				// Filter prompt card with inline accented chip
				ApplyElevation(
					ui.Column(c).FillWidth().Padding(12).Radius(theme.RadiusCard).Background(pal.Inset),
					pal.ElevHairline,
				).Children(func() {
					ui.RichText(c,
						ui.Span{Text: "Only surface "},
						ui.Span{
							Text:       st.PropView,
							Size:       12,
							Weight:     500,
							Color:      pal.AccentInk,
							Background: pal.AccentTint,
							Radius:     5,
							PaddingX:   6,
							PaddingY:   1,
						},
						ui.Span{Text: " suppliers with a strong, recent connection — nothing else."},
					).FontSize(13).LineHeight(1.55).TextColor(pal.Ink2)
				})

				// Recompute stale fields button
				recompLabel := "Recompute stale fields"
				if st.PropRecomp {
					recompLabel = "Stale fields recomputed ✓"
				}
				if AuiFullButton(c, pal, key+"-recompute", "↻", recompLabel, BtnSecondary, false) {
					st.PropRecomp = true
					st.Recomputed++
				}

				// Webhooks integration rows
				ui.Column(c).FillWidth().Gap(4).Padding(8, 0, 0, 0).Children(func() {
					for i, lbl := range []string{
						"Use webhooks to integrate with other tools",
						"Configure a Zapier integration",
					} {
						wb := ui.ButtonBase(c.Key(fmt.Sprintf("%s-hook-%d", key, i))).Label(lbl).
							FillWidth().Justify(ui.Start).Padding(8, 8).Gap(10).Radius(theme.RadiusControl)
						if wb.Hovered() {
							wb.Background(pal.Hover)
						}
						wb.Children(func() {
							ui.Text(c, "⚡").FontSize(13).TextColor(pal.Accent).Shrink(0)
							ui.Text(c, lbl).FontSize(13).TextColor(pal.Ink)
						})
						if wb.Clicked() {
							st.PropNotice = lbl + " ready."
						}
					}
					if st.PropNotice != "" {
						ui.Text(c, st.PropNotice).FontSize(11.5).TextColor(pal.Ink3).Padding(2, 8)
					}
				})

				// Delete property button
				if AuiFullButton(c, pal, key+"-delete-prop", "⌫", "Delete property", BtnDangerTint, false) {
					st.PropView = ""
				}
			})
		})
	})
}
