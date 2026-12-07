//! `LoadingState` — 120fps native compositor pixel wavefront loaders (`Drive`, `Dots`, `Orbit`)
//! and animated Canvas `Surfer` mini-scene, plus shimmering label & optional elapsed timer.

use std::f32::consts::TAU;

use nsh_core::{
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{motion::*, theme::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadingVariant {
    Drive,
    Dots,
    Orbit,
    Surfer,
}

#[derive(Clone, Debug)]
pub struct LoadingStateProps {
    pub variant: LoadingVariant,
    pub label: String,
    pub show_elapsed: bool,
}

impl Default for LoadingStateProps {
    fn default() -> Self {
        Self {
            variant: LoadingVariant::Drive,
            label: "Thinking".to_string(),
            show_elapsed: false,
        }
    }
}

/// Render `LoadingState` with zero-rerender compositor animations.
pub fn loading_state(props: LoadingStateProps, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let elapsed_ds = signal(0u32);
    let _timer = stored(None::<Spawned<()>>);
    if props.show_elapsed {
        let t = aui_every(100, move || {
            elapsed_ds.set(elapsed_ds.get_untracked() + 1);
        });
        _timer.replace(t);
    }

    let label_str = props.label.clone();
    let show_elapsed = props.show_elapsed;

    let indicator = match props.variant {
        LoadingVariant::Drive => aui_pixel_wavefront(
            &PIXEL_DRIVE_DELAYS_MS,
            3,
            3.5,
            2.0,
            move || _aui_pal.get().ink_2,
        ),
        LoadingVariant::Dots => aui_pixel_wavefront(
            &PIXEL_DOTS_DELAYS_MS,
            3,
            4.0,
            3.0,
            move || _aui_pal.get().ink_2,
        ),
        LoadingVariant::Orbit => aui_pixel_wavefront(
            &PIXEL_ORBIT_DELAYS_MS,
            3,
            3.5,
            2.0,
            move || _aui_pal.get().ink_2,
        ),
        LoadingVariant::Surfer => aui_pixel_wavefront(
            &PIXEL_DRIVE_DELAYS_MS,
            3,
            3.5,
            2.0,
            move || _aui_pal.get().accent,
        ),
    };

    let header_row = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(9.0))
        .child(indicator)
        .child(aui_shimmer_text(
            move || label_str.clone(),
            || true,
            13.0,
            FontWeight::MEDIUM,
            dark,
        ))
        .child(when(
            move || show_elapsed,
            move || {
                text(move || {
                    let ds = elapsed_ds.get();
                    format!("{}.{}s", ds / 10, ds % 10)
                })
                .text_size(px(12.0))
                .style_with(move |s| s.text_color(_aui_pal.get().ink_3))
            },
        ));

    if props.variant != LoadingVariant::Surfer {
        return aui_fade_up(0.0, header_row);
    }

    // Subway Surfers live animated 2D Canvas scene with native AnimatedValue slots!
    let surfer_card = subway_surfer_canvas(dark);
    aui_fade_up(
        0.0,
        view()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(header_row)
            .child(surfer_card),
    )
}

fn subway_surfer_canvas(dark: Signal<bool>) -> View {
    let clock = use_aui_clock();
    let lane = signal(1i32); // 0 = left, 1 = center, 2 = right
    let score = signal(1240u32);

    // Compositor-driven scrolling road phase (0.0 -> 1.0 infinite loop)
    let phase = animated_value(0.0);
    let runner_x = animated_value(160.0);
    let bob_y = animated_value(0.0);

    if !clock.is_instant() && !reduce_motion() {
        let _ = Animation::timing(&phase, 1.0, Timing::new(650.0, Easing::Linear))
            .looped(None)
            .start();
        let _ = Animation::keyframes(
            &bob_y,
            [
                Keyframe::at(0.0, 0.0),
                Keyframe::at(0.5, -5.0).ease(Easing::EaseInOut),
                Keyframe::at(1.0, 0.0).ease(Easing::EaseInOut),
            ],
            KeyframeTiming::new(420.0).infinite(),
        )
        .start();
        let _ = aui_every(1600, move || {
            let next = (lane.get_untracked() + 1) % 3;
            lane.set(next);
            score.set(score.get_untracked() + 35);
        });
    }

    effect(move || {
        let target_x = match lane.get() {
            0 => 104.0,
            2 => 216.0,
            _ => 160.0,
        };
        if clock.is_instant() {
            runner_x.set(target_x);
        } else {
            let _ = runner_x.spring(target_x, spring_glide());
        }
    });

    // Animated derived coordinates directly fed to CGContext Painter slots!
    let train_y = phase.interpolate(&[0.0, 1.0], &[70.0, 152.0]);
    let coin1_y = phase.interpolate(&[0.0, 1.0], &[78.0, 162.0]);
    let coin2_y = phase.interpolate(&[0.0, 1.0], &[96.0, 174.0]);
    let sleeper1_y = phase.interpolate(&[0.0, 1.0], &[84.0, 118.0]);
    let sleeper2_y = phase.interpolate(&[0.0, 1.0], &[118.0, 156.0]);
    let runner_body_y = bob_y.add(130.0);
    let runner_head_y = bob_y.add(121.0);
    let runner_left_x = runner_x.sub(8.0);

    let painter = Painter::new()
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        // Dusk sky
        .fill_color(hsla(0.62, 0.42, 0.16, 1.0))
        .fill_rect(0.0, 0.0, 320.0, 82.0)
        // Horizon glow band
        .fill_color(hsla(0.08, 0.65, 0.48, 0.35))
        .fill_rect(0.0, 56.0, 320.0, 26.0)
        // City skyline silhouettes
        .fill_color(hsla(0.64, 0.32, 0.11, 1.0))
        .fill_rect(14.0, 36.0, 28.0, 46.0)
        .fill_rect(48.0, 24.0, 22.0, 58.0)
        .fill_rect(76.0, 42.0, 30.0, 40.0)
        .fill_rect(214.0, 30.0, 26.0, 52.0)
        .fill_rect(246.0, 18.0, 32.0, 64.0)
        .fill_rect(284.0, 38.0, 24.0, 44.0)
        // Track bed trapezoid
        .begin_path()
        .move_to(116.0, 82.0)
        .line_to(204.0, 82.0)
        .line_to(306.0, 180.0)
        .line_to(14.0, 180.0)
        .close_path()
        .fill_color(hsla(0.62, 0.14, 0.22, 1.0))
        .fill()
        // Side banks
        .begin_path()
        .move_to(0.0, 82.0)
        .line_to(116.0, 82.0)
        .line_to(14.0, 180.0)
        .line_to(0.0, 180.0)
        .close_path()
        .fill_color(hsla(0.38, 0.28, 0.22, 1.0))
        .fill()
        .begin_path()
        .move_to(204.0, 82.0)
        .line_to(320.0, 82.0)
        .line_to(320.0, 180.0)
        .line_to(306.0, 180.0)
        .close_path()
        .fill_color(hsla(0.38, 0.28, 0.22, 1.0))
        .fill()
        // Perspective rail lines (3 lanes)
        .stroke_color(hsla(0.60, 0.15, 0.62, 0.65))
        .line_width(1.6)
        .begin_path()
        .move_to(130.0, 82.0)
        .line_to(56.0, 180.0)
        .move_to(150.0, 82.0)
        .line_to(124.0, 180.0)
        .move_to(170.0, 82.0)
        .line_to(196.0, 180.0)
        .move_to(190.0, 82.0)
        .line_to(264.0, 180.0)
        .stroke()
        // Scrolling sleepers
        .stroke_color(hsla(0.08, 0.20, 0.45, 0.45))
        .line_width(2.0)
        .begin_path()
        .move_to(96.0, &sleeper1_y)
        .line_to(224.0, &sleeper1_y)
        .move_to(54.0, &sleeper2_y)
        .line_to(266.0, &sleeper2_y)
        .stroke()
        // Oncoming subway car in right lane
        .fill_color(hsla(0.02, 0.72, 0.50, 1.0))
        .fill_rect(192.0, &train_y, 38.0, 26.0)
        .fill_color(hsla(0.55, 0.60, 0.78, 0.9))
        .fill_rect(197.0, &train_y, 28.0, 9.0)
        // Golden coins in center lane
        .begin_path()
        .arc(160.0, &coin1_y, 5.0, 0.0, TAU)
        .fill_color(hsla(0.13, 0.94, 0.56, 1.0))
        .fill()
        .begin_path()
        .arc(160.0, &coin2_y, 5.5, 0.0, TAU)
        .fill_color(hsla(0.13, 0.94, 0.56, 1.0))
        .fill()
        // Runner avatar (interactive lane switching + bounce)
        .fill_color(hsla(0.58, 0.88, 0.58, 1.0))
        .fill_rect(&runner_left_x, &runner_body_y, 16.0, 22.0)
        .begin_path()
        .arc(&runner_x, &runner_head_y, 7.0, 0.0, TAU)
        .fill_color(hsla(0.08, 0.78, 0.78, 1.0))
        .fill()
        // Red cap brim
        .fill_color(hsla(0.98, 0.85, 0.52, 1.0))
        .fill_rect(&runner_left_x, &runner_head_y, 16.0, 4.0);

    aui_card_box(dark)
        .w(px(320.0))
        .flex()
        .flex_col()
        .child(
            view()
                .relative()
                .w(px(320.0))
                .h(px(180.0))
                .cursor(Cursor::Pointer)
                .on_press(move || {
                    lane.set((lane.get_untracked() + 1) % 3);
                    score.set(score.get_untracked() + 100);
                })
                .child(canvas(painter).w(px(320.0)).h(px(180.0)))
                .child(
                    view()
                        .absolute()
                        .top(px(8.0))
                        .left(px(10.0))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(RADIUS_PILL))
                        .bg(hsla(0.0, 0.0, 0.0, 0.48))
                        .child(
                            text(move || format!("SCORE {:05}", score.get()))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hsla(0.13, 0.96, 0.72, 1.0)),
                        ),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(8.0))
                        .right(px(10.0))
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(RADIUS_PILL))
                        .bg(hsla(0.0, 0.0, 0.0, 0.45))
                        .child(
                            text("Click to dodge")
                                .text_size(px(10.5))
                                .text_color(hsla(0.0, 0.0, 1.0, 0.85)),
                        ),
                ),
        )
}
