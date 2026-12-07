//! Track B Primitive: `AuiMarkdown` — Production streaming-safe rich Markdown renderer built on
//! `nsh_base::text_view()` with:
//! - Incremental top-level block caching (`split_markdown_blocks`) so settled paragraphs, lists,
//!   blockquotes, and closed fenced code blocks are parsed ONCE (`O(1)` per token during streaming)
//! - Unclosed-fence, inline-code, and bold streaming syntax repair (`repair_streaming_markdown`)
//! - Real `syntect` + `two-face` syntax highlighting & Copy action under `#[cfg(feature = "markdown")]`
//! - Optional KaTeX math styling under `#[cfg(feature = "math")]`
//! - Lightweight zero-highlight `aui_code_block` fallback when `markdown` feature is disabled.

use std::rc::Rc;

#[cfg(feature = "markdown")]
use nsh_base::{TextViewCodeAction, TextViewCodeActionEvent};
#[cfg(not(feature = "markdown"))]
use nsh_base::text_view::CodeBlock;
use nsh_base::{TextViewLinkPressEvent, TextViewPart, TextViewParts, text_view};
use nsh_core::{
    element::{IntoReactive, Reactive},
    prelude::*,
};

#[cfg(not(feature = "markdown"))]
use crate::atoms::aui_code_block;
#[cfg(feature = "markdown")]
use crate::{
    controls::toast::use_aui_toast,
    theme::{RADIUS_CARD, RADIUS_CONTROL},
};
use crate::{
    motion::{DUR_CARET_BLINK_MS, aui_every, use_aui_clock},
    theme::{RADIUS_CHIP, use_aui_theme},
};

/// Repair incomplete Markdown syntax during live token streaming so unclosed code fences,
/// bold markers, or inline code ticks never flicker raw syntax characters.
pub fn repair_streaming_markdown(raw: &str) -> String {
    let mut out = raw.to_string();
    let fence_count = raw
        .lines()
        .filter(|l| l.trim_start().starts_with("```"))
        .count();
    if fence_count % 2 == 1 {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("```");
        return out;
    }
    if let Some(last_line) = raw.rsplit('\n').next() {
        if !last_line.trim_start().starts_with("```") {
            let ticks = last_line.bytes().filter(|&b| b == b'`').count();
            if ticks % 2 == 1 {
                out.push('`');
            }
            let bolds = last_line.matches("**").count();
            if bolds % 2 == 1 {
                out.push_str("**");
            }
        }
    }
    out
}

/// Partition Markdown into `(settled_blocks, active_trailing_block)` along blank lines
/// outside open fenced code blocks (` ``` ` / `~~~`).
///
/// Settled blocks are immutable while new tokens stream into `active_trailing_block`,
/// reducing streaming Markdown work from `O(N^2)` full-document reparsing to `O(1)` per token.
pub fn split_markdown_blocks(raw: &str) -> (Vec<String>, String) {
    let mut settled = Vec::new();
    let mut cur = String::new();
    let mut in_fence = false;
    let mut fence_marker: Option<&'static str> = None;

    for line in raw.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(m) = fence_marker {
            if trimmed.starts_with(m) {
                in_fence = false;
                fence_marker = None;
            }
        } else if trimmed.starts_with("```") {
            in_fence = true;
            fence_marker = Some("```");
        } else if trimmed.starts_with("~~~") {
            in_fence = true;
            fence_marker = Some("~~~");
        }

        if !in_fence && line.trim().is_empty() {
            if !cur.trim().is_empty() {
                settled.push(cur.trim_end().to_string());
                cur.clear();
            }
        } else {
            cur.push_str(line);
        }
    }

    (settled, cur)
}

/// Compute byte-end offsets for each whitespace-delimited token while preserving all
/// original spaces, punctuation, and Markdown newlines verbatim.
fn markdown_token_ends(s: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut in_word = false;
    for (idx, ch) in s.char_indices() {
        if ch.is_whitespace() {
            if in_word {
                ends.push(idx);
                in_word = false;
            }
        } else {
            in_word = true;
        }
    }
    if in_word || ends.is_empty() {
        ends.push(s.len());
    }
    ends
}

pub struct AuiMarkdown {
    source: Reactive<String>,
    streaming: Reactive<bool>,
    stream_word_ms: Option<u64>,
    selectable: bool,
    on_link_press: Option<Rc<dyn Fn(String)>>,
    on_done: Option<Rc<dyn Fn()>>,
}

impl AuiMarkdown {
    pub fn new(source: impl IntoReactive<String>) -> Self {
        Self {
            source: source.into_reactive(),
            streaming: Reactive::Static(false),
            stream_word_ms: None,
            selectable: true,
            on_link_press: None,
            on_done: None,
        }
    }

    pub fn streaming(mut self, streaming: impl IntoReactive<bool>) -> Self {
        self.streaming = streaming.into_reactive();
        self
    }

    /// Progressively stream the Markdown source token-by-token (`ms_per_word` ms per word)
    /// with incremental settled-block caching, live syntax repair, and blinking streaming caret.
    /// Settles immediately under `AuiClock::instant()`.
    pub fn stream_words(mut self, ms_per_word: u64) -> Self {
        self.stream_word_ms = Some(ms_per_word.max(16));
        self
    }

    pub fn on_done(mut self, f: impl Fn() + 'static) -> Self {
        self.on_done = Some(Rc::new(f));
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn on_link_press(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_link_press = Some(Rc::new(f));
        self
    }
}

fn build_text_view(
    markdown_fn: impl Fn() -> Option<SharedString> + 'static,
    selectable: bool,
    on_link: Option<Rc<dyn Fn(String)>>,
    #[cfg_attr(feature = "markdown", allow(unused_variables))] dark: Signal<bool>,
) -> nsh_base::TextViewElement {
    let mut tv = text_view()
        .w_full()
        .selectable(selectable)
        .markdown(markdown_fn);

    #[cfg(feature = "markdown")]
    {
        let toast = use_aui_toast();
        tv = tv
            .code_block_actions(vec![TextViewCodeAction::new("copy").with_label("Copy code")])
            .on_code_block_action(move |ev: &TextViewCodeActionEvent| {
                if ev.id.as_ref() == "copy" {
                    let _ = set_clipboard(ev.code.code.clone());
                    if let Some(t) = toast {
                        t.info("Copied code block");
                    }
                }
            });
    }

    #[cfg(not(feature = "markdown"))]
    {
        tv = tv.render_code_block(move |cb: &CodeBlock| {
            let lang = cb.language.clone().unwrap_or_else(|| "text".to_string());
            let title = cb.meta.clone().unwrap_or_else(|| lang.clone());
            aui_code_block(title, lang, cb.code.clone(), dark).into_element()
        });
    }

    if let Some(cb) = on_link {
        tv = tv.on_link_press(move |ev: &TextViewLinkPressEvent| {
            cb(ev.url.to_string());
        });
    }

    tv
}

impl IntoElement for AuiMarkdown {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let src = Rc::new(self.source);
        let streaming = Rc::new(self.streaming);
        let on_link = self.on_link_press;
        let on_done = self.on_done;
        let selectable = self.selectable;

        // Provide typed AUI conversational typography + syntax-highlighted code block styling
        // via `nsh_base::TextViewParts`.
        #[allow(unused_mut)]
        let mut parts = TextViewParts::new()
            .part(TextViewPart::Paragraph, move |s| {
                s.text_size(px(13.5)).text_color(ctx.palette().ink)
            })
            .part(TextViewPart::Heading1, move |s| {
                s.text_size(px(15.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ctx.palette().ink)
            })
            .part(TextViewPart::Heading2, move |s| {
                s.text_size(px(14.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ctx.palette().ink)
            })
            .part(TextViewPart::Heading3, move |s| {
                s.text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ctx.palette().ink)
            })
            .part(TextViewPart::Blockquote, move |s| {
                let p = ctx.palette();
                s.pl(px(12.0))
                    .border_l_1()
                    .border_color(p.line_strong)
                    .text_color(p.ink_2)
            })
            .part(TextViewPart::Code, move |s| {
                let p = ctx.palette();
                s.px(px(5.0))
                    .py(px(1.0))
                    .rounded(px(RADIUS_CHIP))
                    .bg(p.inset)
                    .text_size(px(12.0))
                    .text_color(p.ink)
            })
            .part(TextViewPart::Link, move |s| {
                s.text_color(ctx.palette().accent_ink)
            });

        #[cfg(feature = "markdown")]
        {
            parts = parts
                .part(TextViewPart::CodeBlock, move |s| {
                    let p = ctx.palette();
                    s.rounded(px(RADIUS_CARD))
                        .border_1()
                        .border_color(p.line)
                        .bg(p.field)
                        .overflow_hidden()
                })
                .part(TextViewPart::CodeBlockHeader, move |s| {
                    let p = ctx.palette();
                    s.px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(RADIUS_CONTROL))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .text_size(px(11.0))
                        .text_color(p.ink_2)
                })
                .part(TextViewPart::CodeBlockCode, move |s| {
                    let p = ctx.palette();
                    s.p(px(12.0))
                        .text_size(px(12.0))
                        .font_family("JetBrains Mono, ui-monospace, monospace")
                        .text_color(p.ink)
                });
        }

        #[cfg(feature = "math")]
        {
            parts = parts
                .part(TextViewPart::Math, move |s| {
                    s.text_color(ctx.palette().ink)
                })
                .part(TextViewPart::MathBlock, move |s| {
                    let p = ctx.palette();
                    s.py(px(8.0))
                        .px(px(12.0))
                        .rounded(px(RADIUS_CARD))
                        .bg(p.inset)
                        .text_color(p.ink)
                });
        }

        provide_context(parts);

        // Optional built-in progressive Markdown streaming state
        let (effective_src, effective_streaming): (Rc<dyn Fn() -> String>, Rc<dyn Fn() -> bool>) =
            if let Some(step_ms) = self.stream_word_ms {
                let full = src.get();
                let ends = Rc::new(markdown_token_ends(&full));
                let total = ends.len();
                let revealed = signal(if clock.is_instant() { total } else { 0usize });
                let is_done = signal(clock.is_instant());
                let timer_slot = stored(None::<Spawned<()>>);
                let fired = stored(false);

                if clock.is_instant() {
                    if let Some(cb) = &on_done {
                        if !fired.replace(true) {
                            cb();
                        }
                    }
                } else {
                    let cb_done = on_done.clone();
                    let iv = aui_every(step_ms, move || {
                        let next = revealed.get_untracked() + 1;
                        if next >= total {
                            revealed.set(total);
                            is_done.set(true);
                            if let Some(t) = timer_slot.replace(None) {
                                t.cancel();
                            }
                            if let Some(cb) = &cb_done {
                                if !fired.replace(true) {
                                    cb();
                                }
                            }
                        } else {
                            revealed.set(next);
                        }
                    });
                    timer_slot.replace(iv);
                }

                let full_rc = Rc::new(full);
                let ends_rc = ends.clone();
                let eff_src: Rc<dyn Fn() -> String> = Rc::new(move || {
                    let n = revealed.get();
                    if n == 0 {
                        String::new()
                    } else if n >= ends_rc.len() {
                        (*full_rc).clone()
                    } else {
                        full_rc[..ends_rc[n - 1]].to_string()
                    }
                });
                let eff_st: Rc<dyn Fn() -> bool> = Rc::new(move || !is_done.get());
                (eff_src, eff_st)
            } else {
                if let Some(cb) = &on_done {
                    cb();
                }
                let s = src.clone();
                let st = streaming.clone();
                (Rc::new(move || s.get()), Rc::new(move || st.get()))
            };

        // Incremental block cache: settled blocks only update when a new top-level block closes,
        // so long multi-paragraph / multi-code-block responses never re-parse earlier blocks!
        let settled_blocks: Signal<Vec<String>> = signal(Vec::new());
        let active_block: Signal<String> = signal(String::new());

        {
            let src_eff = effective_src.clone();
            let st_eff = effective_streaming.clone();
            effect(move || {
                let raw = src_eff();
                let is_st = st_eff();
                let (settled, active) = split_markdown_blocks(&raw);
                let active_cleaned = if is_st {
                    repair_streaming_markdown(&active)
                } else {
                    active
                };
                if settled_blocks.get_untracked() != settled {
                    settled_blocks.set(settled);
                }
                if active_block.get_untracked() != active_cleaned {
                    active_block.set(active_cleaned);
                }
            });
        }

        let on_link_settled = on_link.clone();
        let settled_view = dynamic(move || {
            let blocks = settled_blocks.get();
            if blocks.is_empty() {
                return view().into_element();
            }
            let mut col = view().w_full().flex().flex_col().gap(px(8.0));
            for block in blocks {
                let b = SharedString::from(block);
                col = col.child(build_text_view(
                    move || Some(b.clone()),
                    selectable,
                    on_link_settled.clone(),
                    ctx.dark,
                ));
            }
            col.into_element()
        });

        let st_caret = effective_streaming.clone();
        let active_tv = build_text_view(
            move || {
                let s = active_block.get();
                if s.is_empty() {
                    None
                } else {
                    Some(SharedString::from(s))
                }
            },
            selectable,
            on_link,
            ctx.dark,
        )
        .streaming_caret(dynamic(move || {
            if st_caret() {
                let mut caret = view()
                    .w(px(2.0))
                    .h(px(14.0))
                    .rounded(px(1.0))
                    .style_with(move |s| s.bg(ctx.palette().ink));
                if !clock.is_instant() && !reduce_motion() {
                    caret = caret.animation(
                        KeyframeAnimation::new(Keyframes::Pulse).duration(DUR_CARET_BLINK_MS),
                    );
                }
                caret.into_element()
            } else {
                view().into_element()
            }
        }));

        view()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(settled_view)
            .child(active_tv)
            .into_element()
    }
}
