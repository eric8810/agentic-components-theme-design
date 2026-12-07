//! `RecordsTable` — Full 60-supplier interactive data grid with view filtering
//! (`Main`, `Gelato`, `Wholesale`, `Dairy-free`), sorting, multi-row checkboxes with
//! indeterminate select-all, single-hue derived tag pills + `+N` overflow, native
//! `aui_popover` column config menus, and `+ New property` AI `Competitors` column
//! with `110ms` staggered `Calculating…` shimmer resolution!

use std::collections::HashSet;

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_button, aui_tag_pill},
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionStrength {
    Strong,
    Weak,
    VeryWeak,
    None,
}

impl ConnectionStrength {
    pub fn label(self) -> &'static str {
        match self {
            Self::Strong => "Very strong",
            Self::Weak => "Weak",
            Self::VeryWeak => "Very weak",
            Self::None => "No communication",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::Strong => 3,
            Self::Weak => 2,
            Self::VeryWeak => 1,
            Self::None => 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SupplierRecord {
    pub id: &'static str,
    pub name: &'static str,
    pub tags: &'static [&'static str],
    pub last: &'static str,
    pub strength: ConnectionStrength,
    pub website: Option<&'static str>,
}

const COMPETITORS: &[&str] = &[
    "Frost & Ladle",
    "Polar Pint Co.",
    "Meltwater Creamery",
    "Cirrus Scoops",
    "Golden Churn",
    "Velvet Freeze",
    "North Cone Collective",
    "Sundae Syndicate",
];

pub fn competitors_for(index: usize) -> String {
    format!(
        "{}, {}",
        COMPETITORS[index % COMPETITORS.len()],
        COMPETITORS[(index + 3) % COMPETITORS.len()]
    )
}

pub const SUPPLIER_RECORDS: &[SupplierRecord] = &[
    SupplierRecord { id: "aurora", name: "Aurora Scoops — Reykjavík", tags: &["Gelato", "Seasonal"], last: "9 days ago", strength: ConnectionStrength::Strong, website: Some("aurora-scoops.example.com") },
    SupplierRecord { id: "kumo", name: "Kumo Creamery — Tokyo", tags: &["B2C", "Cafe", "Vegan"], last: "3 weeks ago", strength: ConnectionStrength::Strong, website: Some("kumo-creamery.example.com") },
    SupplierRecord { id: "sol-nieve", name: "Sol y Nieve — Buenos Aires", tags: &["Gelato", "Local"], last: "2 months ago", strength: ConnectionStrength::Weak, website: Some("sol-y-nieve.example.com") },
    SupplierRecord { id: "maple-orbit", name: "Maple Orbit — Montréal", tags: &["B2B", "Wholesale", "Seasonal"], last: "15 days ago", strength: ConnectionStrength::Weak, website: Some("maple-orbit.example.com") },
    SupplierRecord { id: "blue-fig", name: "Blue Fig Gelato — Florence", tags: &["Gelato", "Cafe"], last: "over 1 year ago", strength: ConnectionStrength::VeryWeak, website: Some("blue-fig.example.com") },
    SupplierRecord { id: "sahara-swirl", name: "Sahara Swirl — Marrakech", tags: &["Sorbet", "Local"], last: "5 months ago", strength: ConnectionStrength::VeryWeak, website: None },
    SupplierRecord { id: "cloudberry", name: "Cloudberry Cone — Helsinki", tags: &["Dairy-free", "Seasonal"], last: "No contact", strength: ConnectionStrength::None, website: Some("cloudberry-cone.example.com") },
    SupplierRecord { id: "palm-sugar", name: "Palm Sugar Creamery — Bangkok", tags: &["B2C", "Vegan"], last: "3 months ago", strength: ConnectionStrength::VeryWeak, website: Some("palm-sugar.example.com") },
    SupplierRecord { id: "cape-vanilla", name: "Cape Vanilla Co. — Cape Town", tags: &["Wholesale", "Imports"], last: "over 1 year ago", strength: ConnectionStrength::VeryWeak, website: Some("cape-vanilla.example.com") },
    SupplierRecord { id: "andes-snow", name: "Andes Snow Creamery — Quito", tags: &["Gelato", "Catering"], last: "almost 2 years ago", strength: ConnectionStrength::VeryWeak, website: None },
    SupplierRecord { id: "tasman-sea", name: "Tasman Sea Gelato — Hobart", tags: &["Gelato", "Local"], last: "2 months ago", strength: ConnectionStrength::Weak, website: Some("tasman-sea.example.com") },
    SupplierRecord { id: "silk-road", name: "Silk Road Sorbet — Tbilisi", tags: &["Sorbet", "Imports"], last: "about 1 month ago", strength: ConnectionStrength::Weak, website: Some("silk-road.example.com") },
    SupplierRecord { id: "rosewater", name: "Rosewater Kulfi — Jaipur", tags: &["B2C", "Seasonal"], last: "2 months ago", strength: ConnectionStrength::VeryWeak, website: None },
    SupplierRecord { id: "lumen", name: "Lumen Soft Serve — Copenhagen", tags: &["Dairy-free", "Cafe"], last: "8 months ago", strength: ConnectionStrength::Weak, website: Some("lumen-soft-serve.example.com") },
    SupplierRecord { id: "cacao-norte", name: "Cacao Norte — Oaxaca", tags: &["B2B", "Local", "Wholesale"], last: "about 2 years ago", strength: ConnectionStrength::None, website: Some("cacao-norte.example.com") },
    SupplierRecord { id: "pine-pistachio", name: "Pine & Pistachio — Istanbul", tags: &["Gelato", "Catering"], last: "about 1 month ago", strength: ConnectionStrength::VeryWeak, website: None },
    SupplierRecord { id: "ember-cone", name: "Ember Cone Company — Seoul", tags: &["B2C", "Vegan"], last: "15 days ago", strength: ConnectionStrength::Weak, website: Some("ember-cone.example.com") },
    SupplierRecord { id: "coral-coast", name: "Coral Coast Sorbet — Honolulu", tags: &["Sorbet", "Local"], last: "9 days ago", strength: ConnectionStrength::Strong, website: Some("coral-coast.example.com") },
    SupplierRecord { id: "sunbird", name: "Sunbird Gelateria — Lisbon", tags: &["Gelato", "Cafe"], last: "over 2 years ago", strength: ConnectionStrength::None, website: Some("sunbird.example.com") },
    SupplierRecord { id: "mooncake", name: "Mooncake Ice Cream — Singapore", tags: &["B2B", "Wholesale"], last: "about 1 month ago", strength: ConnectionStrength::VeryWeak, website: Some("mooncake-ice-cream.example.com") },
    SupplierRecord { id: "juniper", name: "Juniper & Cream — Vancouver", tags: &["Dairy-free", "Catering"], last: "No contact", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "mango-moon", name: "Mango Moon Gelato — Nairobi", tags: &["Sorbet", "Vegan"], last: "almost 2 years ago", strength: ConnectionStrength::VeryWeak, website: Some("mango-moon.example.com") },
    SupplierRecord { id: "fjord-fizz", name: "Fjord Fizz Ice — Oslo", tags: &["Dairy-free", "Seasonal"], last: "No contact", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "pampa", name: "Pampa Creamery — Córdoba", tags: &["B2C", "Local"], last: "12 months ago", strength: ConnectionStrength::VeryWeak, website: Some("pampa-creamery.example.com") },
    SupplierRecord { id: "lotus-leaf", name: "Lotus Leaf Scoops — Hanoi", tags: &["Vegan", "Cafe"], last: "15 days ago", strength: ConnectionStrength::Weak, website: None },
    SupplierRecord { id: "saffron-sky", name: "Saffron Sky Kulfi — Dubai", tags: &["Imports", "Catering"], last: "almost 2 years ago", strength: ConnectionStrength::VeryWeak, website: Some("saffron-sky.example.com") },
    SupplierRecord { id: "alpine-churn", name: "Alpine Churn — Zürich", tags: &["B2B", "Gelato", "Wholesale"], last: "4 days ago", strength: ConnectionStrength::Strong, website: Some("alpine-churn.example.com") },
    SupplierRecord { id: "monsoon-mango", name: "Monsoon Mango — Mumbai", tags: &["Sorbet", "Vegan", "Catering"], last: "18 days ago", strength: ConnectionStrength::Weak, website: Some("monsoon-mango.example.com") },
    SupplierRecord { id: "cedar-spoon", name: "Cedar Spoon — Beirut", tags: &["Cafe", "Local", "Seasonal"], last: "6 days ago", strength: ConnectionStrength::Strong, website: Some("cedar-spoon.example.com") },
    SupplierRecord { id: "baltic-berry", name: "Baltic Berry — Tallinn", tags: &["Dairy-free", "Seasonal", "B2C"], last: "5 weeks ago", strength: ConnectionStrength::Weak, website: Some("baltic-berry.example.com") },
    SupplierRecord { id: "delta-dairy", name: "Delta Dairy Works — New Orleans", tags: &["B2B", "Wholesale", "Local"], last: "2 days ago", strength: ConnectionStrength::Strong, website: Some("delta-dairy.example.com") },
    SupplierRecord { id: "yuzu-yard", name: "Yuzu Yard — Kyoto", tags: &["Sorbet", "Cafe", "Seasonal"], last: "11 days ago", strength: ConnectionStrength::Strong, website: Some("yuzu-yard.example.com") },
    SupplierRecord { id: "copper-cone", name: "Copper Cone — Melbourne", tags: &["Gelato", "Cafe", "B2C"], last: "about 1 month ago", strength: ConnectionStrength::Weak, website: Some("copper-cone.example.com") },
    SupplierRecord { id: "mint-medina", name: "Mint Medina — Tunis", tags: &["Dairy-free", "Vegan", "Local"], last: "No contact", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "glacier-grove", name: "Glacier Grove — Anchorage", tags: &["Seasonal", "Local", "Catering"], last: "7 weeks ago", strength: ConnectionStrength::Weak, website: Some("glacier-grove.example.com") },
    SupplierRecord { id: "orchard-cloud", name: "Orchard Cloud — Lyon", tags: &["Gelato", "Seasonal", "Cafe"], last: "5 days ago", strength: ConnectionStrength::Strong, website: Some("orchard-cloud.example.com") },
    SupplierRecord { id: "tamarind-tide", name: "Tamarind Tide — Chennai", tags: &["Vegan", "Sorbet", "B2C"], last: "9 months ago", strength: ConnectionStrength::VeryWeak, website: Some("tamarind-tide.example.com") },
    SupplierRecord { id: "amber-scoop", name: "Amber Scoop — Prague", tags: &["Gelato", "B2B"], last: "over 1 year ago", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "boreal-batch", name: "Boreal Batch — Yellowknife", tags: &["Dairy-free", "Local", "Seasonal"], last: "8 days ago", strength: ConnectionStrength::Strong, website: Some("boreal-batch.example.com") },
    SupplierRecord { id: "coconut-commons", name: "Coconut Commons — Manila", tags: &["Vegan", "B2C", "Cafe"], last: "24 days ago", strength: ConnectionStrength::Weak, website: Some("coconut-commons.example.com") },
    SupplierRecord { id: "dolomite-dairy", name: "Dolomite Dairy — Bolzano", tags: &["Gelato", "Wholesale"], last: "3 days ago", strength: ConnectionStrength::Strong, website: Some("dolomite-dairy.example.com") },
    SupplierRecord { id: "equator-cream", name: "Equator Cream — Kampala", tags: &["B2B", "Catering", "Local"], last: "10 months ago", strength: ConnectionStrength::VeryWeak, website: Some("equator-cream.example.com") },
    SupplierRecord { id: "hibiscus-house", name: "Hibiscus House — Accra", tags: &["Sorbet", "Cafe"], last: "6 weeks ago", strength: ConnectionStrength::Weak, website: Some("hibiscus-house.example.com") },
    SupplierRecord { id: "lagoon-ladle", name: "Lagoon Ladle — Venice", tags: &["Gelato", "Seasonal", "Catering"], last: "7 days ago", strength: ConnectionStrength::Strong, website: Some("lagoon-ladle.example.com") },
    SupplierRecord { id: "midnight-milk", name: "Midnight Milk — Tromsø", tags: &["Dairy-free", "Vegan", "Wholesale"], last: "No contact", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "nomad-nougat", name: "Nomad Nougat — Ulaanbaatar", tags: &["Imports", "B2B"], last: "almost 2 years ago", strength: ConnectionStrength::None, website: Some("nomad-nougat.example.com") },
    SupplierRecord { id: "olive-snow", name: "Olive Snow — Athens", tags: &["Gelato", "Cafe", "Local"], last: "4 days ago", strength: ConnectionStrength::Strong, website: Some("olive-snow.example.com") },
    SupplierRecord { id: "pacific-pear", name: "Pacific Pear — Valparaíso", tags: &["Sorbet", "Seasonal"], last: "2 months ago", strength: ConnectionStrength::Weak, website: Some("pacific-pear.example.com") },
    SupplierRecord { id: "quartz-cone", name: "Quartz Cone — Denver", tags: &["B2C", "Wholesale"], last: "10 days ago", strength: ConnectionStrength::Strong, website: Some("quartz-cone.example.com") },
    SupplierRecord { id: "red-lantern", name: "Red Lantern Creamery — Taipei", tags: &["Cafe", "Vegan"], last: "about 1 month ago", strength: ConnectionStrength::Weak, website: Some("red-lantern.example.com") },
    SupplierRecord { id: "salt-silk", name: "Salt & Silk — Muscat", tags: &["Imports", "Catering", "Gelato"], last: "8 months ago", strength: ConnectionStrength::VeryWeak, website: Some("salt-and-silk.example.com") },
    SupplierRecord { id: "tropic-churn", name: "Tropic Churn — San Juan", tags: &["Sorbet", "Local", "B2C"], last: "6 days ago", strength: ConnectionStrength::Strong, website: Some("tropic-churn.example.com") },
    SupplierRecord { id: "umber-cream", name: "Umber Cream — Warsaw", tags: &["B2B", "Wholesale", "Cafe"], last: "5 weeks ago", strength: ConnectionStrength::Weak, website: Some("umber-cream.example.com") },
    SupplierRecord { id: "vanilla-vale", name: "Vanilla Vale — Antananarivo", tags: &["Imports", "Local"], last: "No contact", strength: ConnectionStrength::None, website: None },
    SupplierRecord { id: "willow-whip", name: "Willow Whip — Portland", tags: &["Dairy-free", "Vegan", "Cafe"], last: "3 days ago", strength: ConnectionStrength::Strong, website: Some("willow-whip.example.com") },
    SupplierRecord { id: "zenith-gelato", name: "Zenith Gelato — Auckland", tags: &["Gelato", "Seasonal"], last: "3 weeks ago", strength: ConnectionStrength::Weak, website: Some("zenith-gelato.example.com") },
    SupplierRecord { id: "apricot-atlas", name: "Apricot Atlas — Algiers", tags: &["Sorbet", "Imports"], last: "11 months ago", strength: ConnectionStrength::VeryWeak, website: Some("apricot-atlas.example.com") },
    SupplierRecord { id: "black-sesame", name: "Black Sesame Social — Bandung", tags: &["Vegan", "Cafe", "B2C"], last: "9 days ago", strength: ConnectionStrength::Strong, website: Some("black-sesame.example.com") },
    SupplierRecord { id: "crimson-clover", name: "Crimson Clover — Brussels", tags: &["Gelato", "Wholesale", "Catering"], last: "2 months ago", strength: ConnectionStrength::Weak, website: Some("crimson-clover.example.com") },
    SupplierRecord { id: "dragonfruit-dock", name: "Dragonfruit Dock — Shenzhen", tags: &["Sorbet", "B2B", "Wholesale"], last: "No contact", strength: ConnectionStrength::None, website: None },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortCol {
    None,
    NameAsc,
    NameDesc,
    StrengthDesc,
    StrengthAsc,
}

/// Render full interactive `RecordsTable` with 60 suppliers, popovers, checkboxes,
/// view filter, and AI `Competitors` column with `110ms` staggered resolution!
pub fn records_table(
    view_filter: Signal<Option<String>>,
    dark: Signal<bool>,
    on_open_property: Option<Box<dyn Fn(String) + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let sort = signal(SortCol::None);
    let selected: Signal<HashSet<&'static str>> = signal(HashSet::new());
    let has_ai_col = signal(false);
    let ai_resolved_count = signal(0usize);
    let new_prop_open = signal(false);
    let col_menu_open = signal(false);
    let prop_cb = stored(on_open_property);

    let filtered_indices = move || -> Vec<usize> {
        let vf = view_filter.get();
        let mut out: Vec<usize> = SUPPLIER_RECORDS
            .iter()
            .enumerate()
            .filter(|(_, r)| match vf.as_deref() {
                None | Some("Main") => true,
                Some(tag) => r.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)),
            })
            .map(|(i, _)| i)
            .collect();
        match sort.get() {
            SortCol::None => {}
            SortCol::NameAsc => out.sort_by(|&a, &b| SUPPLIER_RECORDS[a].name.cmp(SUPPLIER_RECORDS[b].name)),
            SortCol::NameDesc => out.sort_by(|&a, &b| SUPPLIER_RECORDS[b].name.cmp(SUPPLIER_RECORDS[a].name)),
            SortCol::StrengthDesc => out.sort_by(|&a, &b| {
                SUPPLIER_RECORDS[b]
                    .strength
                    .rank()
                    .cmp(&SUPPLIER_RECORDS[a].strength.rank())
            }),
            SortCol::StrengthAsc => out.sort_by(|&a, &b| {
                SUPPLIER_RECORDS[a]
                    .strength
                    .rank()
                    .cmp(&SUPPLIER_RECORDS[b].strength.rank())
            }),
        }
        out
    };

    let trigger_ai_column = move || {
        new_prop_open.set(false);
        has_ai_col.set(true);
        if clock.is_instant() {
            ai_resolved_count.set(SUPPLIER_RECORDS.len());
            return;
        }
        ai_resolved_count.set(0);
        for i in 1..=SUPPLIER_RECORDS.len() {
            let delay = (i as u64) * RECORDS_AI_STAGGER_MS;
            let _ = aui_after(delay, move || {
                ai_resolved_count.set(i);
            });
        }
    };

    // '+ New property' Popover
    let add_prop_trigger = aui_press(
        PRESS_SCALE,
        view()
            .h(px(28.0))
            .px(px(9.0))
            .rounded(px(RADIUS_CHIP))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .cursor(Cursor::Pointer)
            .on_press(move || new_prop_open.set(!new_prop_open.get_untracked()))
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if new_prop_open.get() {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(aui_icon_reactive(AuiIcon::Plus, 13.0, move || {
                _aui_pal.get().ink_3
            }))
            .child(
                text("New property")
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
            ),
    );

    let add_prop_popover = aui_popover(
        new_prop_open,
        Placement::Bottom,
        Align::End,
        6.0,
        add_prop_trigger,
        move || {
            let hov = signal(false);
            aui_popover_box(dark)
                .w(px(268.0))
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(aui_icon_reactive(AuiIcon::SparkleSoft, 14.0, move || {
                            _aui_pal.get().accent
                        }))
                        .child(
                            text("AI Enrich Column")
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        ),
                )
                .child(
                    text("Add an AI-computed Competitors property that researches top local rivals per supplier.")
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                )
                .child(
                    view()
                        .p(px(8.0))
                        .rounded(px(RADIUS_CHIP))
                        .border_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor(Cursor::Pointer)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || trigger_ai_column())
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(if hov.get() { p.hover } else { p.field })
                                .border_color(p.line)
                        })
                        .child(
                            text("Competitors (AI Web)")
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        )
                        .child(aui_button(
                            "Run",
                            AuiButtonVariant::Accent,
                            AuiButtonSize::Xs,
                            dark,
                            move || trigger_ai_column(),
                        )),
                )
                .into_element()
        },
    );

    // Company column header popover
    let company_hdr = aui_popover(
        col_menu_open,
        Placement::Bottom,
        Align::Start,
        4.0,
        view()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .cursor(Cursor::Pointer)
            .on_press(move || col_menu_open.set(!col_menu_open.get_untracked()))
            .child(aui_icon_reactive(AuiIcon::TableGrid, 13.0, move || {
                _aui_pal.get().ink_3
            }))
            .child(
                text("Supplier")
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
            ),
        move || {
            let mut m = aui_popover_box(dark)
                .w(px(184.0))
                .p(px(5.0))
                .flex()
                .flex_col()
                .gap(px(2.0));
            for (ic, lbl, act) in [
                (AuiIcon::SortAsc, "Sort A -> Z", 0u8),
                (AuiIcon::SortDesc, "Sort Z -> A", 1u8),
                (AuiIcon::Sliders, "Configure property", 2u8),
            ] {
                let hov = signal(false);
                m = m.child(
                    view()
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .cursor(Cursor::Pointer)
                        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                        .on_press(move || {
                            col_menu_open.set(false);
                            match act {
                                0 => sort.set(SortCol::NameAsc),
                                1 => sort.set(SortCol::NameDesc),
                                _ => {
                                    prop_cb.with(|cb| {
                                        if let Some(f) = cb {
                                            f("Main".to_string());
                                        }
                                    });
                                }
                            }
                        })
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(if hov.get() {
                                p.hover
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(aui_icon_reactive(ic, 13.0, move || {
                            _aui_pal.get().ink_3
                        }))
                        .child(
                            text(lbl)
                                .text_size(px(12.0))
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink)
                                }),
                        ),
                );
            }
            m.into_element()
        },
    );

    // Table header row
    let header_row = view()
        .h(px(36.0))
        .px(px(12.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.inset).border_color(p.line)
        })
        // Master checkbox (supports checked + indeterminate minus!)
        .child(
            view()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(4.0))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .transition_colors()
                .duration(DUR_FAST_MS)
                .on_press(move || {
                    let indices = filtered_indices();
                    let cur = selected.get_untracked();
                    if cur.len() >= indices.len() && !indices.is_empty() {
                        selected.set(HashSet::new());
                    } else {
                        let all: HashSet<&'static str> =
                            indices.into_iter().map(|i| SUPPLIER_RECORDS[i].id).collect();
                        selected.set(all);
                    }
                })
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let count = selected.get().len();
                    if count > 0 {
                        s.bg(p.ink).border_color(p.ink)
                    } else {
                        s.bg(p.surface).border_color(p.line_strong)
                    }
                })
                .child(when(
                    move || {
                        let cnt = selected.get().len();
                        cnt > 0 && cnt >= filtered_indices().len()
                    },
                    move || {
                        aui_pop_in(
                            0.0,
                            aui_icon_reactive(AuiIcon::Check, 10.5, move || {
                                _aui_pal.get().on_primary
                            }),
                        )
                    },
                ))
                .child(when(
                    move || {
                        let cnt = selected.get().len();
                        cnt > 0 && cnt < filtered_indices().len()
                    },
                    move || {
                        aui_pop_in(
                            0.0,
                            aui_icon_reactive(AuiIcon::Minus, 10.5, move || {
                                _aui_pal.get().on_primary
                            }),
                        )
                    },
                )),
        )
        .child(view().w(px(178.0)).child(company_hdr))
        .child(
            view()
                .w(px(142.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .child(aui_icon_reactive(AuiIcon::Tag, 13.0, move || {
                    _aui_pal.get().ink_3
                }))
                .child(
                    text("Categories")
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                ),
        )
        .child(
            view()
                .w(px(110.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .cursor(Cursor::Pointer)
                .on_press(move || {
                    let next = match sort.get_untracked() {
                        SortCol::StrengthDesc => SortCol::StrengthAsc,
                        _ => SortCol::StrengthDesc,
                    };
                    sort.set(next);
                })
                .child(
                    text("Connection")
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
                .child(aui_icon_reactive(AuiIcon::SortDesc, 11.5, move || {
                    _aui_pal.get().ink_3
                })),
        )
        .child(
            view()
                .w(px(88.0))
                .child(
                    text("Last contact")
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                ),
        )
        .child(when(
            move || has_ai_col.get(),
            move || {
                aui_fade_up(
                    0.0,
                    view()
                        .flex_1()
                        .min_w(px(110.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(aui_icon_reactive(AuiIcon::SparkleSoft, 13.0, move || {
                            _aui_pal.get().accent
                        }))
                        .child(
                            text("Competitors")
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().accent_ink)
                                }),
                        ),
                )
            },
        ))
        .child(when(
            move || !has_ai_col.get(),
            move || view().flex_1().flex().justify_end().child(add_prop_popover.clone()),
        ));

    // Scrollable rows body
    let body = scroll()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .child(dynamic(move || {
            let indices = filtered_indices();
            let show_ai = has_ai_col.get();
            let mut list = view().flex().flex_col();

            for (pos, rec_idx) in indices.into_iter().enumerate() {
                let rec = &SUPPLIER_RECORDS[rec_idx];
                let id = rec.id;
                let hov = signal(false);
                let is_checked = move || selected.get().contains(id);

                // First 2 tags + `+N` overflow badge
                let mut tags_row = view()
                    .w(px(142.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .overflow_hidden();
                for &tg in rec.tags.iter().take(2) {
                    tags_row = tags_row.child(aui_tag_pill(tg, tag_hue_for_name(tg), dark));
                }
                if rec.tags.len() > 2 {
                    let extra = format!("+{}", rec.tags.len() - 2);
                    tags_row = tags_row.child(
                        view()
                            .h(px(21.0))
                            .px(px(6.0))
                            .rounded(px(RADIUS_CHIP))
                            .border_1()
                            .flex()
                            .items_center()
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(p.field).border_color(p.line)
                            })
                            .child(
                                text(extra)
                                    .text_size(px(11.0))
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink_3)
                                    }),
                            ),
                    );
                }

                let strength = rec.strength;
                let strength_cell = view()
                    .w(px(110.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(view().w(px(6.5)).h(px(6.5)).rounded(px(RADIUS_PILL)).style_with(
                        move |s| {
                            let p = _aui_pal.get();
                            s.bg(match strength {
                                ConnectionStrength::Strong => p.success,
                                ConnectionStrength::Weak => p.warning,
                                ConnectionStrength::VeryWeak => p.danger,
                                ConnectionStrength::None => p.ink_3,
                            })
                        },
                    ))
                    .child(
                        text(strength.label())
                            .text_size(px(12.0))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_2)
                            }),
                    );

                let mut row_v = view()
                    .h(px(35.0))
                    .px(px(12.0))
                    .border_b_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.border_color(p.line).bg(if is_checked() {
                            p.accent_tint
                        } else if hov.get() {
                            p.hover
                        } else {
                            hsla(0.0, 0.0, 0.0, 0.0)
                        })
                    })
                    .child(
                        view()
                            .w(px(16.0))
                            .h(px(16.0))
                            .rounded(px(4.0))
                            .border_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor(Cursor::Pointer)
                            .transition_colors()
                            .duration(DUR_FAST_MS)
                            .on_press(move || {
                                let mut set = selected.get_untracked();
                                if set.contains(id) {
                                    set.remove(id);
                                } else {
                                    set.insert(id);
                                }
                                selected.set(set);
                            })
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                if is_checked() {
                                    s.bg(p.ink).border_color(p.ink)
                                } else {
                                    s.bg(p.surface).border_color(p.line_strong)
                                }
                            })
                            .child(when(is_checked, move || {
                                aui_pop_in(
                                    0.0,
                                    aui_icon_reactive(AuiIcon::Check, 10.5, move || {
                                        _aui_pal.get().on_primary
                                    }),
                                )
                            })),
                    )
                    .child(
                        text(rec.name)
                            .w(px(178.0))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink)
                            }),
                    )
                    .child(tags_row)
                    .child(strength_cell)
                    .child(
                        text(rec.last)
                            .w(px(88.0))
                            .text_size(px(12.0))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_3)
                            }),
                    );

                if show_ai {
                    let row_order = pos + 1;
                    let comp_text = competitors_for(rec_idx);
                    row_v = row_v.child(
                        view()
                            .flex_1()
                            .min_w(px(110.0))
                            .flex()
                            .items_center()
                            .child(when(
                                move || ai_resolved_count.get() < row_order,
                                move || {
                                    aui_shimmer_text(
                                        || "Calculating…".to_string(),
                                        || true,
                                        12.0,
                                        FontWeight::NORMAL,
                                        dark,
                                    )
                                },
                            ))
                            .child(when(
                                move || ai_resolved_count.get() >= row_order,
                                move || {
                                    aui_fade_up(
                                        0.0,
                                        text(comp_text.clone())
                                            .text_size(px(12.0))
                                            .style_with(move |s| {
                                                s.text_color(
                                                    _aui_pal.get().ink_2,
                                                )
                                            }),
                                    )
                                },
                            )),
                    );
                }

                list = list.child(row_v);
            }
            list
        }));

    // Sticky footer counter
    let footer = view()
        .h(px(32.0))
        .px(px(14.0))
        .border_t_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(p.inset).border_color(p.line)
        })
        .child(
            text(move || {
                let total = filtered_indices().len();
                let sel = selected.get().len();
                if sel > 0 {
                    format!("{} of {} suppliers selected", sel, total)
                } else {
                    format!("{} suppliers", total)
                }
            })
            .text_size(px(11.5))
            .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
        )
        .child(when(
            move || has_ai_col.get(),
            move || {
                text(move || {
                    let done = ai_resolved_count.get().min(SUPPLIER_RECORDS.len());
                    format!("AI Competitors: {}/{}", done, SUPPLIER_RECORDS.len())
                })
                .text_size(px(11.5))
                .style_with(move |s| s.text_color(_aui_pal.get().accent_ink))
            },
        ));

    view()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .style_with(move |s| s.bg(_aui_pal.get().surface))
        .child(header_row)
        .child(body)
        .child(footer)
}
