//! Track B Primitive: `AuiTerminalStream` — Collapsible real-time command execution console
//! with exit status pill, elapsed timer, copy action, semantic ANSI-mapped stdout/stderr
//! stream well (`surface.inset`), and spring height disclosure.
//!
//! Under `#[cfg(feature = "terminal")]`, `AuiTermLine::ansi(...)` and
//! `AuiTerminalStream::from_ansi_stream(...)` parse real ANSI / VT100 / 256-color / TrueColor
//! SGR escape sequences and `\r` carriage-return overwrites via `nsh_base::VtEmulator` (`vte`).

use std::rc::Rc;

#[cfg(feature = "terminal")]
use nsh_base::{TerminalColor, TerminalEmulator, TerminalSize, VtEmulator};
use nsh_core::prelude::*;

use crate::{
    atoms::aui_progress_ring,
    controls::basic::{AuiBadge, AuiIconButton},
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::{DUR_INSTANT_MS, aui_after, aui_collapsible, aui_fade_up, aui_pop_in, aui_shimmer_text},
    theme::{AuiPalette, AuiSize, AuiTagHue, AuiTone, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiTermStreamKind {
    Stdout,
    Stderr,
    Success,
    Warning,
    Dim,
    /// Raw ANSI/VT100 escaped line parsed via `nsh_base::VtEmulator` (when `terminal` feature is enabled).
    Ansi,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuiTermLine {
    pub text: String,
    pub kind: AuiTermStreamKind,
}

impl AuiTermLine {
    pub fn stdout(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Stdout,
        }
    }

    pub fn stderr(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Stderr,
        }
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Success,
        }
    }

    pub fn warning(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Warning,
        }
    }

    pub fn dim(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Dim,
        }
    }

    /// Raw ANSI/VT100 line containing SGR color/weight escapes (e.g. `"\x1b[1;32mOK\x1b[0m"`).
    pub fn ansi(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: AuiTermStreamKind::Ansi,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuiAnsiColor {
    Indexed(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuiAnsiSpan {
    pub text: String,
    pub fg: Option<AuiAnsiColor>,
    pub bold: bool,
    pub dim: bool,
}

/// Strip ANSI CSI escape sequences cleanly (used for clipboard plain-text copy and non-`terminal` fallback).
pub fn strip_ansi_escapes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                let _ = chars.next();
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
        } else if ch != '\r' {
            out.push(ch);
        }
    }
    out
}

/// Parse a single ANSI-escaped line into styled runs.
/// Uses `nsh_base::VtEmulator` (`vte`) when `feature = "terminal"` is enabled.
#[cfg(feature = "terminal")]
pub fn parse_ansi_line(raw: &str) -> Vec<AuiAnsiSpan> {
    let cols = (raw.len().max(80).min(1024)) as u16;
    let mut emu = VtEmulator::new(TerminalSize::new(cols, 4), 16);
    emu.feed(raw.as_bytes());
    let mut spans = Vec::new();
    let count = emu.line_count();
    for i in 0..count {
        let line = emu.line(i);
        let full = line.text();
        if full.trim_end().is_empty() {
            continue;
        }
        let mut line_spans: Vec<AuiAnsiSpan> = line
            .runs
            .into_iter()
            .filter(|r| !r.text.is_empty())
            .map(|r| AuiAnsiSpan {
                text: r.text,
                fg: r.style.fg.map(|c| match c {
                    TerminalColor::Indexed(idx) => AuiAnsiColor::Indexed(idx),
                    TerminalColor::Rgb(r, g, b) => AuiAnsiColor::Rgb(r, g, b),
                }),
                bold: r.style.bold,
                dim: r.style.dim,
            })
            .collect();
        if let Some(last) = line_spans.last_mut() {
            last.text = last.text.trim_end().to_string();
        }
        line_spans.retain(|s| !s.text.is_empty());
        spans.extend(line_spans);
    }
    if spans.is_empty() {
        spans.push(AuiAnsiSpan {
            text: strip_ansi_escapes(raw),
            fg: None,
            bold: false,
            dim: false,
        });
    }
    spans
}

/// Fallback when `feature = "terminal"` is disabled: strips ANSI CSI escapes with zero dependencies.
#[cfg(not(feature = "terminal"))]
pub fn parse_ansi_line(raw: &str) -> Vec<AuiAnsiSpan> {
    vec![AuiAnsiSpan {
        text: strip_ansi_escapes(raw),
        fg: None,
        bold: false,
        dim: false,
    }]
}

/// Parse a multi-line raw ANSI/VT100 byte stream (handling `\r` progress overwrites and SGR colors)
/// into lines of styled runs. Uses `nsh_base::VtEmulator` under `feature = "terminal"`.
#[cfg(feature = "terminal")]
pub fn parse_ansi_stream(raw: &str, cols: u16) -> Vec<Vec<AuiAnsiSpan>> {
    let rows = (raw.lines().count().clamp(8, 256)) as u16;
    let mut emu = VtEmulator::new(TerminalSize::new(cols.max(80), rows), 512);
    // Normalize bare LF to CRLF so standard Rust strings wrap cleanly to column 0 in VT100 mode.
    let normalized = raw.replace("\r\n", "\n").replace('\n', "\r\n");
    emu.feed(normalized.as_bytes());

    let mut out = Vec::new();
    for i in 0..emu.line_count() {
        let line = emu.line(i);
        if line.text().trim_end().is_empty() {
            continue;
        }
        let mut spans: Vec<AuiAnsiSpan> = line
            .runs
            .into_iter()
            .filter(|r| !r.text.is_empty())
            .map(|r| AuiAnsiSpan {
                text: r.text,
                fg: r.style.fg.map(|c| match c {
                    TerminalColor::Indexed(idx) => AuiAnsiColor::Indexed(idx),
                    TerminalColor::Rgb(r, g, b) => AuiAnsiColor::Rgb(r, g, b),
                }),
                bold: r.style.bold,
                dim: r.style.dim,
            })
            .collect();
        if let Some(last) = spans.last_mut() {
            last.text = last.text.trim_end().to_string();
        }
        spans.retain(|s| !s.text.is_empty());
        if !spans.is_empty() {
            out.push(spans);
        }
    }
    out
}

#[cfg(not(feature = "terminal"))]
pub fn parse_ansi_stream(raw: &str, _cols: u16) -> Vec<Vec<AuiAnsiSpan>> {
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_ansi_line)
        .collect()
}

fn rgb_to_hsla(r: u8, g: u8, b: u8) -> Hsla {
    let rf = (r as f32) / 255.0;
    let gf = (g as f32) / 255.0;
    let bf = (b as f32) / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d <= 1e-6 {
        return hsla(0.0, 0.0, l, 1.0);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }) / 6.0
    } else if (max - gf).abs() < 1e-6 {
        ((bf - rf) / d + 2.0) / 6.0
    } else {
        ((rf - gf) / d + 4.0) / 6.0
    };
    hsla(h, s, l, 1.0)
}

fn resolve_ansi_color(span: &AuiAnsiSpan, p: &AuiPalette) -> Hsla {
    if span.dim && span.fg.is_none() {
        return p.ink_3;
    }
    match span.fg {
        None => p.ink,
        Some(AuiAnsiColor::Rgb(r, g, b)) => rgb_to_hsla(r, g, b),
        Some(AuiAnsiColor::Indexed(idx)) => match idx {
            0 => p.ink_2,
            1 | 9 => p.danger,
            2 | 10 => p.success,
            3 | 11 => p.warning,
            4 | 12 => p.accent_ink,
            5 | 13 => AuiTagHue::Purple.base_color(),
            6 | 14 => AuiTagHue::Cyan.base_color(),
            7 | 15 => p.ink,
            8 => p.ink_3,
            16..=231 => {
                let c = idx - 16;
                let r = (c / 36) * 51;
                let g = ((c % 36) / 6) * 51;
                let b = (c % 6) * 51;
                rgb_to_hsla(r, g, b)
            }
            232..=255 => {
                let v = 8 + (idx - 232) * 10;
                rgb_to_hsla(v, v, v)
            }
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiTermStatus {
    Running,
    Exited(i32),
}

enum TermFeed {
    Lines(Signal<Vec<AuiTermLine>>),
    AnsiStream(Signal<String>),
}

pub struct AuiTerminalStream {
    command: String,
    feed: TermFeed,
    status: Signal<AuiTermStatus>,
    elapsed: String,
    default_open: bool,
    max_height: f32,
    on_copy: Option<Rc<dyn Fn(String)>>,
}

impl AuiTerminalStream {
    pub fn new(
        command: impl Into<String>,
        lines: Signal<Vec<AuiTermLine>>,
        status: Signal<AuiTermStatus>,
    ) -> Self {
        Self {
            command: command.into(),
            feed: TermFeed::Lines(lines),
            status,
            elapsed: "1.4s".to_string(),
            default_open: true,
            max_height: 240.0,
            on_copy: None,
        }
    }

    /// Stream raw ANSI/VT100 stdout/stderr output directly through `nsh_base::VtEmulator`
    /// (supports SGR colors, bold/dim styles, 256-color/TrueColor, and `\r` progress overwrites).
    pub fn from_ansi_stream(
        command: impl Into<String>,
        raw_stream: Signal<String>,
        status: Signal<AuiTermStatus>,
    ) -> Self {
        Self {
            command: command.into(),
            feed: TermFeed::AnsiStream(raw_stream),
            status,
            elapsed: "1.4s".to_string(),
            default_open: true,
            max_height: 240.0,
            on_copy: None,
        }
    }

    pub fn elapsed(mut self, elapsed: impl Into<String>) -> Self {
        self.elapsed = elapsed.into();
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = h;
        self
    }

    pub fn on_copy(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_copy = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiTerminalStream {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let open = signal(self.default_open);
        let copied = signal(false);
        let feed = Rc::new(self.feed);
        let status = self.status;
        let max_h = self.max_height;
        let on_copy = self.on_copy;

        let feed_copy = feed.clone();
        let hdr_hov = signal(false);
        let header = view()
            .w_full()
            .h(px(38.0))
            .px(px(12.0))
            .border_b_1()
            .transition_colors()
            .duration(DUR_INSTANT_MS)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .on_mouse_enter(move |_: &MouseEvent| hdr_hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hdr_hov.set(false))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(if hdr_hov.get() { p.hover } else { p.surface })
                    .border_color(if open.get() { p.line } else { hsla(0.0, 0.0, 0.0, 0.0) })
            })
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .cursor(Cursor::Pointer)
                    .on_press(move || open.set(!open.get_untracked()))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_chevron_animated(
                        AuiIcon::ChevronRight,
                        12.0,
                        move || open.get(),
                        90.0,
                        move || ctx.palette().ink_3,
                    ))
                    .child(aui_icon_reactive(AuiIcon::Terminal, 13.5, move || {
                        ctx.palette().ink_2
                    }))
                    .child(
                        text(self.command)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    ),
            )
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(dynamic(move || match status.get() {
                        AuiTermStatus::Running => {
                            let p = ctx.palette();
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(aui_progress_ring(13.0, 1.8, p.line_strong, p.accent, true, 0.30))
                                .child(aui_shimmer_text(
                                    || "Running".to_string(),
                                    || true,
                                    11.5,
                                    FontWeight::MEDIUM,
                                    ctx.dark,
                                ))
                                .into_element()
                        }
                        AuiTermStatus::Exited(0) => aui_pop_in(
                            0.0,
                            AuiBadge::new("exit 0").tone(AuiTone::Success).dot(),
                        )
                        .into_element(),
                        AuiTermStatus::Exited(code) => aui_pop_in(
                            0.0,
                            AuiBadge::new(format!("exit {code}")).tone(AuiTone::Danger).dot(),
                        )
                        .into_element(),
                    }))
                    .child(
                        text(self.elapsed)
                            .text_size(px(11.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                    )
                    .child(dynamic(move || {
                        let oc = on_copy.clone();
                        let fc = feed_copy.clone();
                        let is_copied = copied.get();
                        let btn = AuiIconButton::new(if is_copied {
                            AuiIcon::Check
                        } else {
                            AuiIcon::Copy
                        })
                        .size(AuiSize::Xs)
                        .on_press(move || {
                            let all = match &*fc {
                                TermFeed::Lines(lines) => lines
                                    .get_untracked()
                                    .iter()
                                    .map(|l| strip_ansi_escapes(&l.text))
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                                TermFeed::AnsiStream(raw) => strip_ansi_escapes(&raw.get_untracked()),
                            };
                            let _ = set_clipboard(all.clone());
                            copied.set(true);
                            let _ = aui_after(1500, move || copied.set(false));
                            if let Some(cb) = &oc {
                                cb(all);
                            }
                        });
                        if is_copied {
                            aui_pop_in(0.0, btn).into_element()
                        } else {
                            btn.into_element()
                        }
                    })),
            );

        let seen_lines = stored(0usize);
        let feed_body = feed.clone();
        let body = aui_collapsible(
            move || open.get(),
            move || {
                let fb = feed_body.clone();
                scroll()
                    .w_full()
                    .max_h(px(max_h))
                    .style_with(move |s| s.bg(ctx.palette().inset))
                    .child(dynamic(move || {
                        let mut col = view()
                            .w_full()
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .flex_col()
                            .gap(px(3.0));

                        match &*fb {
                            TermFeed::Lines(lines) => {
                                let list = lines.get();
                                let prev_seen = seen_lines.replace(list.len());
                                for (idx, line) in list.into_iter().enumerate() {
                                    let kind = line.kind;
                                    let content_el: AnyElement = if kind == AuiTermStreamKind::Ansi {
                                        render_ansi_spans(parse_ansi_line(&line.text)).into_element()
                                    } else {
                                        text(line.text)
                                            .text_size(px(12.0))
                                            .font_family("JetBrains Mono, ui-monospace, monospace")
                                            .style_with(move |s| {
                                                let p = ctx.palette();
                                                let col = match kind {
                                                    AuiTermStreamKind::Stdout => p.ink,
                                                    AuiTermStreamKind::Stderr => p.danger,
                                                    AuiTermStreamKind::Success => p.success,
                                                    AuiTermStreamKind::Warning => p.warning,
                                                    AuiTermStreamKind::Dim => p.ink_3,
                                                    AuiTermStreamKind::Ansi => p.ink,
                                                };
                                                s.text_color(col)
                                            })
                                            .into_element()
                                    };

                                    let row = terminal_row(idx, content_el);
                                    if idx >= prev_seen && prev_seen > 0 {
                                        col = col.child(aui_fade_up(0.0, row));
                                    } else {
                                        col = col.child(row);
                                    }
                                }
                            }
                            TermFeed::AnsiStream(raw_sig) => {
                                let parsed = parse_ansi_stream(&raw_sig.get(), 120);
                                let prev_seen = seen_lines.replace(parsed.len());
                                for (idx, spans) in parsed.into_iter().enumerate() {
                                    let row = terminal_row(idx, render_ansi_spans(spans).into_element());
                                    if idx >= prev_seen && prev_seen > 0 {
                                        col = col.child(aui_fade_up(0.0, row));
                                    } else {
                                        col = col.child(row);
                                    }
                                }
                            }
                        }

                        col
                    }))
                    .into_element()
            },
        );

        aui_surface_card()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .into_element()
    }
}

fn terminal_row(idx: usize, content: AnyElement) -> View {
    let ctx = use_aui_theme();
    view()
        .w_full()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(10.0))
        .child(
            text(format!("{:>3}", idx + 1))
                .text_size(px(11.0))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().ink_3)),
        )
        .child(content)
}

fn render_ansi_spans(spans: Vec<AuiAnsiSpan>) -> View {
    let ctx = use_aui_theme();
    let mut row = view()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center();

    for span in spans {
        let weight = if span.bold {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        };
        let sp = span.clone();
        row = row.child(
            text(span.text)
                .text_size(px(12.0))
                .font_weight(weight)
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| {
                    let p = ctx.palette();
                    let col = resolve_ansi_color(&sp, &p);
                    if sp.dim && sp.fg.is_some() {
                        s.text_color(col).opacity(0.65)
                    } else {
                        s.text_color(col)
                    }
                }),
        );
    }
    row
}
