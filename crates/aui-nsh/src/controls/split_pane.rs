//! Track A Resizable Split Pane (`#[cfg(feature = "workspace")]`):
//! `AuiSplitPane` & `AuiSplitPanel` wrapping `nsh_base::{h_resizable, v_resizable, resizable_panel}`
//! with AUI 1px hairline dividers that illuminate to `accent` on hover/drag.

use std::rc::Rc;

use nsh_base::{h_resizable, resizable_panel, v_resizable};
use nsh_core::prelude::*;

use crate::{motion::DUR_INSTANT_MS, theme::use_aui_theme};

pub struct AuiSplitPanel {
    size: Option<f32>,
    min_size: f32,
    max_size: Option<f32>,
    fixed: bool,
    child: AnyElement,
}

impl AuiSplitPanel {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            size: None,
            min_size: 120.0,
            max_size: None,
            fixed: false,
            child: child.into_element(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn min_size(mut self, min: f32) -> Self {
        self.min_size = min;
        self
    }

    pub fn max_size(mut self, max: f32) -> Self {
        self.max_size = Some(max);
        self
    }

    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
}

pub struct AuiSplitPane {
    vertical: bool,
    panels: Vec<AuiSplitPanel>,
    on_resize: Option<Rc<dyn Fn(Vec<f32>)>>,
}

impl AuiSplitPane {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            panels: Vec::new(),
            on_resize: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            vertical: true,
            panels: Vec::new(),
            on_resize: None,
        }
    }

    pub fn panel(mut self, panel: AuiSplitPanel) -> Self {
        self.panels.push(panel);
        self
    }

    pub fn on_resize(mut self, f: impl Fn(Vec<f32>) + 'static) -> Self {
        self.on_resize = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiSplitPane {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let vertical = self.vertical;

        let mut group = if vertical { v_resizable() } else { h_resizable() }
            .w_full()
            .h_full()
            .render_handle(move |hctx: &nsh_base::ResizeHandleContext| {
                let active = hctx.state != nsh_base::ResizeHandleState::Idle;
                let mut bar = view()
                    .flex()
                    .items_center()
                    .justify_center()
                    .transition_all()
                    .duration(DUR_INSTANT_MS);
                bar = if vertical {
                    bar.w_full().h(px(if active { 2.0 } else { 1.0 }))
                } else {
                    bar.h_full().w(px(if active { 2.0 } else { 1.0 }))
                };
                bar.style_with(move |s| {
                    let p = ctx.palette();
                    s.bg(if active { p.accent } else { p.line })
                })
                .into_element()
            });

        if let Some(cb) = self.on_resize {
            group = group.on_resize(move |sizes: &Vec<Points>| {
                cb(sizes.iter().map(|p| p.0).collect());
            });
        }

        for p in self.panels {
            let mut rp = resizable_panel()
                .min_size(px(p.min_size))
                .fixed(p.fixed)
                .child(p.child);
            if let Some(sz) = p.size {
                rp = rp.size(px(sz));
            }
            if let Some(max) = p.max_size {
                rp = rp.max_size(px(max));
            }
            group = group.child(rp);
        }

        group.into_element()
    }
}
