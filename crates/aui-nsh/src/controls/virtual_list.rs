//! Track A Virtualization Control: `AuiVirtualList` — True `O(viewport)` cell-recycling
//! virtualized list & grid wrapping `nsh_core::element::virtual_list`.
//!
//! Designed for 1,000–100,000+ record tables, long Agent threads, and high-throughput log streams
//! with optional AUI hairline row dividers, splice-anchored row keys (`.keys(...)`), native
//! `initial_scroll_at_end` / `follow_end` pin-to-bottom, automatic start/end pagination hooks,
//! viewability & scroll callbacks, sticky header/footer/empty slots, and `ElementRef` scroll APIs.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    rc::Rc,
};

use nsh_core::{
    ListAlignment,
    element::{IntoReactive, ListLayout, Position, Reactive, ViewableItems, virtual_list},
    prelude::*,
};

use crate::{
    motion::use_aui_clock,
    theme::{aui_surface_card, use_aui_theme},
};

/// Re-exported reactive row position passed to `AuiVirtualList` row renderers (`pos.index()`, `pos.count()`).
pub type AuiListPosition = Position;

/// Re-exported viewability range reported by `AuiVirtualList::on_viewable_items_change`.
pub type AuiViewableItems = ViewableItems;

type ViewableCallback = Rc<dyn Fn(&ViewableItems)>;
type ScrollCallback = Rc<dyn Fn(&ScrollEvent)>;

pub struct AuiVirtualList {
    count: Reactive<usize>,
    row: Rc<dyn Fn(Position) -> AnyElement>,
    keys: Option<Rc<dyn Fn() -> Vec<u64>>>,
    estimated_item_size: f32,
    row_gap: Option<f32>,
    columns: u32,
    padding_x: f32,
    padding_y: f32,
    dividers: bool,
    framed: bool,
    initial_scroll_at_end: bool,
    follow_end_threshold: Option<f32>,
    follow_end_animated: Option<bool>,
    bottom_aligned: bool,
    load_more_at_start_threshold: Option<f32>,
    on_load_more_at_start: Option<Rc<dyn Fn()>>,
    load_more_threshold: Option<f32>,
    on_load_more: Option<Rc<dyn Fn()>>,
    on_viewable_items_change: Option<ViewableCallback>,
    on_scroll: Option<ScrollCallback>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    empty: Option<AnyElement>,
    list_ref: Option<ElementRef>,
}

impl AuiVirtualList {
    /// Create a virtualized list of `count` rows rendered lazily via `render_row(pos)`.
    pub fn new<E: IntoElement + 'static>(
        count: impl IntoReactive<usize>,
        render_row: impl Fn(AuiListPosition) -> E + 'static,
    ) -> Self {
        Self {
            count: count.into_reactive(),
            row: Rc::new(move |pos| render_row(pos).into_element()),
            keys: None,
            estimated_item_size: 44.0,
            row_gap: None,
            columns: 1,
            padding_x: 0.0,
            padding_y: 0.0,
            dividers: false,
            framed: false,
            initial_scroll_at_end: false,
            follow_end_threshold: None,
            follow_end_animated: None,
            bottom_aligned: false,
            load_more_at_start_threshold: None,
            on_load_more_at_start: None,
            load_more_threshold: None,
            on_load_more: None,
            on_viewable_items_change: None,
            on_scroll: None,
            header: None,
            footer: None,
            empty: None,
            list_ref: None,
        }
    }

    /// Stable row identities for splice diffing (prepending older history keeps
    /// currently visible rows pixel-locked with zero scroll jump and recycles cells cleanly).
    pub fn keys<K: Hash, I: IntoIterator<Item = K>>(
        mut self,
        keys: impl Fn() -> I + 'static,
    ) -> Self {
        self.keys = Some(Rc::new(move || {
            keys()
                .into_iter()
                .map(|k| {
                    let mut h = DefaultHasher::new();
                    k.hash(&mut h);
                    h.finish()
                })
                .collect()
        }));
        self
    }

    /// Estimated height (px) for unmeasured rows (improves scrollbar accuracy on 10k+ lists).
    pub fn estimated_item_size(mut self, px_height: f32) -> Self {
        self.estimated_item_size = px_height.max(16.0);
        self
    }

    /// Vertical gap (px) between adjacent rows.
    pub fn row_gap(mut self, gap_px: f32) -> Self {
        self.row_gap = Some(gap_px.max(0.0));
        self
    }

    /// Render rows in a virtualized multi-column grid.
    pub fn columns(mut self, columns: u32) -> Self {
        self.columns = columns.max(1);
        self
    }

    pub fn padding(mut self, pad: f32) -> Self {
        self.padding_x = pad;
        self.padding_y = pad;
        self
    }

    pub fn padding_xy(mut self, pad_x: f32, pad_y: f32) -> Self {
        self.padding_x = pad_x;
        self.padding_y = pad_y;
        self
    }

    /// Draw crisp `1px` AUI hairline dividers (`palette.line_soft`) between adjacent rows.
    pub fn dividers(mut self, show: bool) -> Self {
        self.dividers = show;
        self
    }

    /// Wrap the virtual list in canonical `aui_surface_card()` rounded card chrome.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Start scrolled to the newest row before the first paint while keeping
    /// short lists aligned at the top (ideal for chat conversations).
    pub fn initial_scroll_at_end(mut self) -> Self {
        self.initial_scroll_at_end = true;
        self
    }

    /// Enable native virtualizer pin-to-bottom within `threshold_px` of the tail (ideal for chat/logs).
    pub fn follow_end(mut self, threshold_px: f32) -> Self {
        self.follow_end_threshold = Some(threshold_px.max(0.0));
        self
    }

    /// Explicitly enable or disable animated follow-end scrolling (defaults to respecting `AuiClock` & reduced motion).
    pub fn follow_end_animated(mut self, animated: bool) -> Self {
        self.follow_end_animated = Some(animated);
        self
    }

    /// Anchor rows to the bottom (`ListAlignment::Bottom`) for chat-style feeds.
    pub fn bottom_aligned(mut self, align: bool) -> Self {
        self.bottom_aligned = align;
        self
    }

    /// Triggered when scrolling close to the start of the list (e.g. auto-loading older history).
    pub fn on_load_more_at_start(mut self, f: impl Fn() + 'static) -> Self {
        self.on_load_more_at_start = Some(Rc::new(f));
        self
    }

    /// Viewport distance fraction from start that triggers `on_load_more_at_start` (default `1.0`).
    pub fn load_more_at_start_threshold(mut self, viewports: f32) -> Self {
        self.load_more_at_start_threshold = Some(viewports.max(0.0));
        self
    }

    /// Triggered when scrolling close to the end of the list (infinite tail pagination).
    pub fn on_load_more(mut self, f: impl Fn() + 'static) -> Self {
        self.on_load_more = Some(Rc::new(f));
        self
    }

    /// Viewport distance fraction from end that triggers `on_load_more` (default `1.0`).
    pub fn load_more_threshold(mut self, viewports: f32) -> Self {
        self.load_more_threshold = Some(viewports.max(0.0));
        self
    }

    /// Reports the currently visible row index range as the user scrolls.
    pub fn on_viewable_items_change(mut self, f: impl Fn(&AuiViewableItems) + 'static) -> Self {
        self.on_viewable_items_change = Some(Rc::new(f));
        self
    }

    /// Scroll event callback carrying live offset, content size, and viewport size.
    pub fn on_scroll(mut self, f: impl Fn(&ScrollEvent) + 'static) -> Self {
        self.on_scroll = Some(Rc::new(f));
        self
    }

    pub fn header(mut self, el: impl IntoElement) -> Self {
        self.header = Some(el.into_element());
        self
    }

    pub fn footer(mut self, el: impl IntoElement) -> Self {
        self.footer = Some(el.into_element());
        self
    }

    pub fn empty(mut self, el: impl IntoElement) -> Self {
        self.empty = Some(el.into_element());
        self
    }

    /// Bind an `ElementRef` for programmatic `.scroll_to_index(...)`, `.scroll_to_offset(...)`, or `.scroll_to_end(...)`.
    pub fn element_ref(mut self, r: &ElementRef) -> Self {
        self.list_ref = Some(*r);
        self
    }
}

impl IntoElement for AuiVirtualList {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let row_fn = self.row;

        let mut list = virtual_list(self.count, move |pos| row_fn(pos))
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .estimated_item_size(px(self.estimated_item_size))
            .columns(self.columns);

        if let Some(keys_fn) = self.keys {
            list = list.keys(move || keys_fn());
        }
        if let Some(gap) = self.row_gap {
            list = list.row_gap(px(gap));
        }
        if self.padding_x > 0.0 {
            list = list.content_padding_x(px(self.padding_x));
        }
        if self.padding_y > 0.0 {
            list = list.content_padding_y(px(self.padding_y));
        }
        if self.dividers {
            list = list.separator(move || {
                view()
                    .w_full()
                    .h(px(1.0))
                    .style_with(move |s| s.bg(ctx.palette().line_soft))
            });
        }
        if self.initial_scroll_at_end {
            list = list.initial_scroll_at_end();
        }
        if let Some(thresh) = self.follow_end_threshold {
            let anim = self
                .follow_end_animated
                .unwrap_or_else(|| !clock.is_instant() && !reduce_motion());
            list = list.follow_end(px(thresh)).follow_end_animated(anim);
        }
        if self.bottom_aligned {
            list = list.alignment(ListAlignment::Bottom);
        }
        if let Some(thresh) = self.load_more_at_start_threshold {
            list = list.load_more_at_start_threshold(thresh);
        }
        if let Some(cb) = self.on_load_more_at_start {
            list = list.on_load_more_at_start(move || cb());
        }
        if let Some(thresh) = self.load_more_threshold {
            list = list.load_more_threshold(thresh);
        }
        if let Some(cb) = self.on_load_more {
            list = list.on_load_more(move || cb());
        }
        if let Some(cb) = self.on_viewable_items_change {
            list = list.on_viewable_items_change(move |v: &ViewableItems| cb(v));
        }
        if let Some(cb) = self.on_scroll {
            list = list.on_scroll(move |ev: &ScrollEvent| cb(ev));
        }
        if let Some(h) = self.header {
            list = list.header(h);
        }
        if let Some(f) = self.footer {
            list = list.footer(f);
        }
        if let Some(e) = self.empty {
            list = list.empty(e);
        }
        if let Some(r) = self.list_ref {
            list = list.element_ref(&r);
        }

        if self.framed {
            aui_surface_card()
                .w_full()
                .h_full()
                .flex()
                .flex_col()
                .child(list)
                .into_element()
        } else {
            list.into_element()
        }
    }
}
