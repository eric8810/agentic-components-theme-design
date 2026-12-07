//! Track A Virtualization Control: `AuiVirtualList` — True `O(viewport)` cell-recycling
//! virtualized list & grid wrapping `nsh_core::element::virtual_list`.
//!
//! Designed for 1,000–100,000+ record tables, long Agent threads, and high-throughput log streams
//! with optional AUI hairline row dividers, native `follow_end` pin-to-bottom, sticky header/footer/
//! empty slots, and `ElementRef::scroll_to_index` support.

use std::rc::Rc;

use nsh_core::{
    ListAlignment,
    element::{IntoReactive, ListLayout, Position, Reactive, virtual_list},
    prelude::*,
};

use crate::{
    motion::use_aui_clock,
    theme::{aui_surface_card, use_aui_theme},
};

/// Re-exported reactive row position passed to `AuiVirtualList` row renderers (`pos.index()`, `pos.count()`).
pub type AuiListPosition = Position;

pub struct AuiVirtualList {
    count: Reactive<usize>,
    row: Rc<dyn Fn(Position) -> AnyElement>,
    estimated_item_size: f32,
    columns: u32,
    padding_x: f32,
    padding_y: f32,
    dividers: bool,
    framed: bool,
    follow_end_threshold: Option<f32>,
    bottom_aligned: bool,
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
            estimated_item_size: 44.0,
            columns: 1,
            padding_x: 0.0,
            padding_y: 0.0,
            dividers: false,
            framed: false,
            follow_end_threshold: None,
            bottom_aligned: false,
            header: None,
            footer: None,
            empty: None,
            list_ref: None,
        }
    }

    /// Estimated height (px) for unmeasured rows (improves scrollbar accuracy on 10k+ lists).
    pub fn estimated_item_size(mut self, px_height: f32) -> Self {
        self.estimated_item_size = px_height.max(16.0);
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

    /// Enable native virtualizer pin-to-bottom within `threshold_px` of the tail (ideal for chat/logs).
    pub fn follow_end(mut self, threshold_px: f32) -> Self {
        self.follow_end_threshold = Some(threshold_px.max(0.0));
        self
    }

    /// Anchor rows to the bottom (`ListAlignment::Bottom`) for chat-style feeds.
    pub fn bottom_aligned(mut self, align: bool) -> Self {
        self.bottom_aligned = align;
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

    /// Bind an `ElementRef` for programmatic `.scroll_to_index(...)` or `.scroll_to_end(...)`.
    pub fn element_ref(mut self, r: &ElementRef) -> Self {
        self.list_ref = Some(r.clone());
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
            .h_full()
            .estimated_item_size(px(self.estimated_item_size))
            .columns(self.columns);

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
        if let Some(thresh) = self.follow_end_threshold {
            let anim = !clock.is_instant() && !reduce_motion();
            list = list.follow_end(px(thresh)).follow_end_animated(anim);
        }
        if self.bottom_aligned {
            list = list.alignment(ListAlignment::Bottom);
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
