//! AUTO-GENERATED from tokens/motion.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Native NSH compositor springs, cubic-bezier easings, wavefront timings, and storyboard beats.

use nsh_core::prelude::{Easing, Spring};

pub fn spring_press() -> Spring {
    Spring::new(140.0).damping_ratio(0.82)
}

pub fn spring_control() -> Spring {
    Spring::new(180.0).damping_ratio(1.00)
}

pub fn spring_pop_in() -> Spring {
    Spring::new(200.0).damping_ratio(0.88)
}

pub fn spring_glide() -> Spring {
    Spring::new(220.0).damping_ratio(0.92)
}

pub fn spring_slide() -> Spring {
    Spring::new(280.0).damping_ratio(0.94)
}

pub fn spring_sidebar() -> Spring {
    Spring::new(280.0).damping_ratio(1.00)
}

pub fn spring_enter() -> Spring {
    Spring::new(360.0).damping_ratio(0.95)
}

pub const EASE_OUT_STRONG: Easing = Easing::Bezier(0.230, 1.000, 0.320, 1.000);
pub const EASE_IN_OUT_STRONG: Easing = Easing::Bezier(0.770, 0.000, 0.175, 1.000);
pub const EASE_LINK: Easing = Easing::Bezier(0.160, 1.000, 0.300, 1.000);
pub const EASE_SLIDE: Easing = Easing::Bezier(0.220, 1.000, 0.360, 1.000);
pub const EASE_ODOMETER: Easing = Easing::Bezier(0.400, 0.000, 0.200, 1.000);

pub const DUR_INSTANT_MS: f32 = 100.0;
pub const DUR_FAST_MS: f32 = 150.0;
pub const DUR_NORMAL_MS: f32 = 200.0;
pub const DUR_GLIDE_MS: f32 = 220.0;
pub const DUR_SIDEBAR_MS: f32 = 280.0;
pub const DUR_EXPAND_MS: f32 = 300.0;
pub const DUR_MORPH_MS: f32 = 360.0;
pub const DUR_ENTER_MS: f32 = 400.0;
pub const DUR_HERO_REVEAL_MS: f32 = 800.0;
pub const DUR_SPIN_MS: f32 = 1100.0;
pub const DUR_CARET_BLINK_MS: f32 = 900.0;
pub const DUR_SHIMMER_FAST_MS: f32 = 1400.0;
pub const DUR_SHIMMER_SLOW_MS: f32 = 1800.0;
pub const DUR_EQ_BOUNCE_MS: f32 = 640.0;

pub const PRESS_SCALE: f32 = 0.960;
pub const PRESS_SCALE_ICON: f32 = 0.940;
pub const PRESS_SCALE_ROW: f32 = 0.980;
pub const FADE_UP_OFFSET_PX: f32 = 8.0;
pub const POP_IN_SCALE: f32 = 0.950;
pub const HOME_REVEAL_OFFSET_PX: f32 = 28.0;
pub const HOME_REVEAL_BLUR_PX: f32 = 17.0;

pub const PIXEL_CYCLE_MS: f32 = 1200.0;
pub const PIXEL_DIM_OPACITY: f32 = 0.160;
pub const PIXEL_PEAK_OPACITY: f32 = 1.000;
pub const PIXEL_DRIVE_DELAYS_MS: [f32; 9] = [0.0, 120.0, 240.0, 120.0, 240.0, 360.0, 240.0, 360.0, 480.0];
pub const PIXEL_DOTS_DELAYS_MS: [f32; 3] = [0.0, 180.0, 360.0];
pub const PIXEL_ORBIT_DELAYS_MS: [f32; 9] = [0.0, 120.0, 240.0, 840.0, -1.0, 360.0, 720.0, 600.0, 480.0];

pub const HOME_BEAT_GREETING_MS: u64 = 170;
pub const HOME_BEAT_COMPOSER_MS: u64 = 330;
pub const HOME_BEAT_SUGGESTIONS_MS: u64 = 400;
pub const HOME_BEAT_FOOTER_MS: u64 = 550;

pub const STREAM_WORD_REVEAL_MS: u64 = 55;
pub const STREAM_LINE_MS: u64 = 34;
pub const THINKING_STEP_MS: u64 = 520;
pub const TOOL_CHIP_STEP_MS: u64 = 320;
pub const TASK_ROW_STEP_MS: u64 = 700;
pub const APPROVAL_AUTO_ADVANCE_MS: u64 = 480;
pub const BROWSER_LOADING_MS: u64 = 2400;
pub const RECORDS_AI_STAGGER_MS: u64 = 110;
pub const CONTEXT_CHIP_DELAY_MS: u64 = 700;
pub const DIFF_TABLE_BEAT2_MS: u64 = 420;

pub fn scenario_beat_ms(id: &str) -> u64 {
    match id {
        "appeal" => 500,
        "todos" => 1100,
        "workload" => 900,
        "offboarding" => 850,
        "find-ticket" => 500,
        "suppliers" => 700,
        "restock" => 500,
        "edits" => 1000,
        "rewrite" => 700,
        "surfer" => 18000,
        _ => 700,
    }
}
