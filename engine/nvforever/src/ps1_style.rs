//! Local diagnostic PS1 style controls: internal render scale, upscale filter, dither and
//! scanlines. Read live by the Bilinear scale pass and the image-space blur skip.

use bevy::prelude::*;
use nvf_play::settings::{add_choice_list, add_setting, ChoiceList, Setting};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

pub const SCALE_KEY: &str = "ps1-render-scale";
pub const UPSCALE_KEY: &str = "ps1-upscale";
pub const DITHER_KEY: &str = "ps1-dither";
pub const SCANLINES_KEY: &str = "ps1-scanlines";

const SCALE_CHOICES: [&str; 3] = ["320x180", "384x216", "480x270"];
const UPSCALE_CHOICES: [&str; 3] = ["Bilinear", "Nearest", "Sharp"];

static RENDER_DIV: AtomicU32 = AtomicU32::new(5);
static UPSCALE: AtomicU8 = AtomicU8::new(0);
static DITHER: AtomicBool = AtomicBool::new(false);
static SCANLINES: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub mode: u8,
    pub dither: bool,
    pub scanlines: bool,
}

pub(crate) fn style() -> Style {
    Style { mode: upscale_mode(), dither: dither(), scanlines: scanlines() }
}

pub(crate) fn render_div() -> u32 {
    RENDER_DIV.load(Ordering::Relaxed).clamp(4, 6)
}

pub(crate) fn upscale_mode() -> u8 {
    UPSCALE.load(Ordering::Relaxed).min(2)
}

pub(crate) fn dither() -> bool {
    DITHER.load(Ordering::Relaxed)
}

pub(crate) fn scanlines() -> bool {
    SCANLINES.load(Ordering::Relaxed)
}

fn scale_names() -> Vec<String> {
    SCALE_CHOICES.iter().map(|s| (*s).to_string()).collect()
}

fn scale_chosen(w: &World) -> String {
    let _ = w;
    match render_div() {
        6 => "320x180",
        4 => "480x270",
        _ => "384x216",
    }
    .into()
}

fn take_scale(w: &mut World, text: &str) -> bool {
    let _ = w;
    match text.trim().to_ascii_lowercase().as_str() {
        "320x180" | "320" | "ps1" => RENDER_DIV.store(6, Ordering::Relaxed),
        "384x216" | "384" => RENDER_DIV.store(5, Ordering::Relaxed),
        "480x270" | "480" => RENDER_DIV.store(4, Ordering::Relaxed),
        _ => return false,
    }
    true
}

fn upscale_names() -> Vec<String> {
    UPSCALE_CHOICES.iter().map(|s| (*s).to_string()).collect()
}

fn upscale_chosen(w: &World) -> String {
    let _ = w;
    UPSCALE_CHOICES[usize::from(upscale_mode())].to_string()
}

fn take_upscale(w: &mut World, text: &str) -> bool {
    let _ = w;
    let t = text.trim().to_ascii_lowercase();
    let mode = match t.as_str() {
        "bilinear" | "smooth" | "0" => 0,
        "nearest" | "pixel" | "1" => 1,
        "sharp" | "sharp-bilinear" | "2" => 2,
        _ => return false,
    };
    UPSCALE.store(mode, Ordering::Relaxed);
    true
}

pub fn add_rows(app: &mut App, group: &'static str) {
    add_choice_list(
        app,
        Setting {
            key: SCALE_KEY,
            group,
            label: "PS1 render scale",
            note: "Internal 3D resolution for the PS1 look: 320x180 (PS1 width, cheapest), 384x216 or 480x270.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| scale_names(),
            chosen: scale_chosen,
            pick: take_scale,
            save: scale_chosen,
            load: take_scale,
            ask_keep: false,
        },
    );
    add_choice_list(
        app,
        Setting {
            key: UPSCALE_KEY,
            group,
            label: "PS1 upscale filter",
            note: "How the low-resolution PS1 scene is stretched: Bilinear smooth, Nearest crisp pixels, Sharp crisp when the scale is whole.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| upscale_names(),
            chosen: upscale_chosen,
            pick: take_upscale,
            save: upscale_chosen,
            load: take_upscale,
            ask_keep: false,
        },
    );
    add_setting(
        app,
        Setting {
            key: DITHER_KEY,
            group,
            label: "PS1 dither",
            note: "15-bit colour with a 4x4 ordered dither on the 3D picture (HUD stays sharp).",
            switches: "",
            get: |_| dither(),
            set: |_, on| DITHER.store(on, Ordering::Relaxed),
            slider: None,
        },
    );
    add_setting(
        app,
        Setting {
            key: SCANLINES_KEY,
            group,
            label: "PS1 scanlines",
            note: "Subtle dark scanline per rendered row on the 3D picture (HUD stays sharp).",
            switches: "",
            get: |_| scanlines(),
            set: |_, on| SCANLINES.store(on, Ordering::Relaxed),
            slider: None,
        },
    );
}
