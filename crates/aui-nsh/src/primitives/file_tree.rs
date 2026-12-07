//! Track B Primitive: `AuiFileTree` (`#[cfg(feature = "workspace")]`) — Workspace explorer
//! with `28px` rows, `12px/level` indent guides (`1px line_soft`), vector file/folder icons,
//! Git/Agent editing status indicators, and active selection callback.

use std::{collections::HashSet, rc::Rc};

use nsh_core::prelude::*;

use crate::{
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::{
        DUR_INSTANT_MS, PRESS_SCALE_ROW, aui_collapsible, aui_press, aui_pulse_dot,
    },
    theme::{RADIUS_CHIP, RADIUS_PILL, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiFileStatus {
    Clean,
    Added,
    Modified,
    Deleted,
    AgentEditing,
}

#[derive(Clone, Debug)]
pub struct AuiFileNode {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub status: AuiFileStatus,
    pub children: Vec<AuiFileNode>,
}

impl AuiFileNode {
    pub fn file(path: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            is_dir: false,
            status: AuiFileStatus::Clean,
            children: Vec::new(),
        }
    }

    pub fn dir(
        path: impl Into<String>,
        name: impl Into<String>,
        children: Vec<AuiFileNode>,
    ) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            is_dir: true,
            status: AuiFileStatus::Clean,
            children,
        }
    }

    pub fn status(mut self, status: AuiFileStatus) -> Self {
        self.status = status;
        self
    }
}

pub struct AuiFileTree {
    title: Option<String>,
    nodes: Vec<AuiFileNode>,
    selected: Signal<Option<String>>,
    default_expanded: Vec<String>,
    on_select: Option<Rc<dyn Fn(String)>>,
}

impl AuiFileTree {
    pub fn new(nodes: Vec<AuiFileNode>, selected: Signal<Option<String>>) -> Self {
        Self {
            title: None,
            nodes,
            selected,
            default_expanded: Vec::new(),
            on_select: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn default_expanded(mut self, paths: Vec<impl Into<String>>) -> Self {
        self.default_expanded = paths.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_select(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

fn render_file_node(
    node: AuiFileNode,
    depth: usize,
    default_expanded: &HashSet<String>,
    selected: Signal<Option<String>>,
    on_select: &Option<Rc<dyn Fn(String)>>,
) -> AnyElement {
    let ctx = use_aui_theme();
    let is_dir = node.is_dir;
    let open = signal(is_dir && default_expanded.contains(&node.path));
    let hov = signal(false);
    let status = node.status;
    let path_press = node.path.clone();
    let path_sel = node.path.clone();
    let path_fg = node.path.clone();
    let os = on_select.clone();
    let node_name = node.name.clone();
    let children = node.children.clone();
    let file_icon = icon_for_node(&node, false);

    let mut row = view()
        .w_full()
        .h(px(28.0))
        .pr(px(8.0))
        .pl(px(8.0 + (depth as f32) * 14.0))
        .rounded(px(RADIUS_CHIP))
        .cursor(Cursor::Pointer)
        .transition_colors()
        .duration(DUR_INSTANT_MS)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
        .on_press(move || {
            if is_dir {
                open.set(!open.get_untracked());
            } else {
                selected.set(Some(path_press.clone()));
                if let Some(cb) = &os {
                    cb(path_press.clone());
                }
            }
        })
        .style_with(move |s| {
            let p = ctx.palette();
            let is_sel = selected.get().as_deref() == Some(path_sel.as_str());
            s.bg(if is_sel {
                p.hover_strong
            } else if hov.get() {
                p.hover
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
        });

    let mut left = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0));

    if is_dir {
        left = left
            .child(aui_chevron_animated(
                AuiIcon::ChevronRight,
                11.0,
                move || open.get(),
                90.0,
                move || ctx.palette().ink_3,
            ))
            .child(dynamic(move || {
                let ic = if open.get() {
                    AuiIcon::FolderOpen
                } else {
                    AuiIcon::Folder
                };
                aui_icon_reactive(ic, 13.5, move || ctx.palette().ink_2)
            }));
    } else {
        left = left
            .child(view().w(px(11.0)))
            .child(aui_icon_reactive(file_icon, 13.5, move || {
                ctx.palette().ink_3
            }));
    }

    left = left.child(
        text(node_name)
            .text_size(px(12.5))
            .font_weight(if is_dir {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .style_with(move |s| {
                let p = ctx.palette();
                let is_sel = selected.get().as_deref() == Some(path_fg.as_str());
                let col = match status {
                    AuiFileStatus::Added => p.success,
                    AuiFileStatus::Modified => p.warning,
                    AuiFileStatus::Deleted => p.danger,
                    AuiFileStatus::AgentEditing => p.accent_ink,
                    AuiFileStatus::Clean if is_sel => p.ink,
                    AuiFileStatus::Clean => p.ink_2,
                };
                s.text_color(col)
            }),
    );

    row = row.child(left);

    if status != AuiFileStatus::Clean {
        let badge_txt = match status {
            AuiFileStatus::Added => "A",
            AuiFileStatus::Modified => "M",
            AuiFileStatus::Deleted => "D",
            AuiFileStatus::AgentEditing => "AI",
            AuiFileStatus::Clean => "",
        };
        let status_dot: AnyElement = if status == AuiFileStatus::AgentEditing {
            aui_pulse_dot(6.0, move || ctx.palette().accent).into_element()
        } else {
            view()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(px(RADIUS_PILL))
                .style_with(move |s| {
                    let p = ctx.palette();
                    let c = match status {
                        AuiFileStatus::Added => p.success,
                        AuiFileStatus::Modified => p.warning,
                        AuiFileStatus::Deleted => p.danger,
                        AuiFileStatus::AgentEditing => p.accent,
                        AuiFileStatus::Clean => p.ink_3,
                    };
                    s.bg(c)
                })
                .into_element()
        };
        row = row.child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .child(
                    text(badge_txt)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family("JetBrains Mono, ui-monospace, monospace")
                        .style_with(move |s| {
                            let p = ctx.palette();
                            let c = match status {
                                AuiFileStatus::Added => p.success,
                                AuiFileStatus::Modified => p.warning,
                                AuiFileStatus::Deleted => p.danger,
                                AuiFileStatus::AgentEditing => p.accent,
                                AuiFileStatus::Clean => p.ink_3,
                            };
                            s.text_color(c)
                        }),
                )
                .child(status_dot),
        );
    }

    let row_el = aui_press(PRESS_SCALE_ROW, row);

    if !is_dir || children.is_empty() {
        return row_el.into_element();
    }

    let exp_rc = Rc::new(default_expanded.clone());
    let os_children = on_select.clone();
    let kids = aui_collapsible(
        move || open.get(),
        move || {
            let mut sub = view().w_full().flex().flex_col().gap(px(1.0));
            for child in children.iter().cloned() {
                sub = sub.child(render_file_node(
                    child,
                    depth + 1,
                    &exp_rc,
                    selected,
                    &os_children,
                ));
            }
            sub.into_element()
        },
    );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(1.0))
        .child(row_el)
        .child(kids)
        .into_element()
}

fn icon_for_node(node: &AuiFileNode, is_open: bool) -> AuiIcon {
    if node.is_dir {
        if is_open {
            AuiIcon::FolderOpen
        } else {
            AuiIcon::Folder
        }
    } else if node.name.ends_with(".rs")
        || node.name.ends_with(".ts")
        || node.name.ends_with(".tsx")
        || node.name.ends_with(".vue")
        || node.name.ends_with(".go")
        || node.name.ends_with(".json")
    {
        AuiIcon::FileCode
    } else if node.name.ends_with(".md") || node.name.ends_with(".txt") {
        AuiIcon::FileText
    } else {
        AuiIcon::File
    }
}

impl IntoElement for AuiFileTree {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let default_exp: HashSet<String> = self.default_expanded.into_iter().collect();
        let selected = self.selected;
        let on_select = self.on_select;

        let mut list = view()
            .w_full()
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(1.0));

        for node in self.nodes {
            list = list.child(render_file_node(node, 0, &default_exp, selected, &on_select));
        }

        let mut card = aui_surface_card().w_full().flex().flex_col();
        if let Some(title) = self.title {
            card = card.child(
                view()
                    .w_full()
                    .h(px(34.0))
                    .px(px(12.0))
                    .border_b_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(7.0))
                    .style_with(move |s| s.border_color(ctx.palette().line))
                    .child(aui_icon_reactive(AuiIcon::Folder, 13.0, move || {
                        ctx.palette().ink_3
                    }))
                    .child(
                        text(title)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    ),
            );
        }

        card.child(scroll().max_h(px(340.0)).child(list))
            .into_element()
    }
}
