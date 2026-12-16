//! The Graphics row Texture size (#3780): Full, Half or Quarter. Half and Quarter leave the
//! largest one or two mip levels of each world texture out as it loads
//! (`nvf_assets::texture::set_mip_skip`), so the texture takes about a quarter or a sixteenth
//! of the video memory. [design: the row and its three sizes are our own; the original's
//! `iTexMipMapSkip` is not read]
//!
//! **The run's size is fixed at the start** ([`wanted`]): the test aid `NVF_TEXTURE_SIZE`
//! (`Full`, `Half`, `Quarter`, or `0`, `1`, `2`) when set, else the row's saved value in
//! `NVForever.ini`, else Full. Textures are cut as they load and the cache keeps them, so a
//! change in the page would leave a mix of sizes: the row keeps the next start's choice
//! ([`TextureSizeRow`]), as Occlusion culling does.
//!
//! What keeps every level: interface pictures and fonts (laid out by the file's size; the
//! cache's textures in an `interface` folder too, nvf-assets texture.rs `keeps_full_size`),
//! cube maps, textures of 64 texels or fewer a side and those of three levels or fewer. A
//! block-compressed texture leaves out only levels that keep its largest one on the 4-texel
//! grid (`skip_levels`). Distant (LOD) textures read from files are cut like world textures.

use bevy::prelude::*;
use std::sync::OnceLock;

/// The settings key of the Texture size row.
pub const KEY: &str = "texture-size";

/// The row's label.
pub const LABEL: &str = "Texture size";

/// The row's note (at most 200 characters, settings-page.md §0 rule 7).
pub const NOTE: &str = "Half, Quarter or PS1: world textures load smaller (PS1 keeps a 16-texel side). Menus keep full size; PS1 can keep the player, arms and weapons. Takes effect at the next start.";

/// The row's key for keeping the player's arms, weapons and characters full size under PS1.
pub const KEEP_KEY: &str = "ps1-player-detail";
pub const KEEP_LABEL: &str = "Keep player detail (PS1)";
pub const KEEP_NOTE: &str = "With PS1 texture size, keep the player, arms, weapons and characters at full texture size while the world gets PS1 textures. Takes effect at the next start.";

/// The test aid that overrides the saved row for a run (a choice's name, or `0`, `1`, `2`).
pub const ENV: &str = "NVF_TEXTURE_SIZE";

/// The choices; a choice's place maps to the number of mip levels left out: Full 0, Half 1,
/// Quarter 2, PS1 4.
pub const CHOICES: [&str; 4] = ["Full", "Half", "Quarter", "PS1"];

/// The run's size (module notes), decided once: the mip levels left out.
static RUN: OnceLock<u8> = OnceLock::new();

/// The run's keep-player flag, decided with the run's size.
static KEEP: OnceLock<bool> = OnceLock::new();

fn place_skip(place: u8) -> u8 {
    match place {
        1 => 1,
        2 => 2,
        3 => 4,
        _ => 0,
    }
}

fn parse_bool(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Whether PS1 texture size keeps the player, arms, weapons and characters full size.
pub fn keep_player_detail() -> bool {
    *KEEP.get_or_init(|| {
        crate::settings::stored_at_start(KEEP_KEY).and_then(|v| parse_bool(&v)).unwrap_or(true)
    })
}

/// Local PS1 look: PS1 texture size (or NVF_DIAG_PS1_SHADING) turns on simplified diffuse
/// shading and a lower internal render scale. `NVF_DIAG_PS1_SHADING=0/1` overrides.
pub fn ps1_shading() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("NVF_DIAG_PS1_SHADING").ok().and_then(|v| parse_bool(&v)).unwrap_or_else(|| wanted(true) == 4)
    })
}

/// The internal render-scale divisor for PS1 look (live from `ps1-render-scale`:
/// 6 = 320x180, 5 = 384x216, 4 = 480x270). `NVF_DIAG_RENDER_DIV=2..8` overrides.
pub fn render_div() -> Option<u32> {
    if let Ok(v) = std::env::var("NVF_DIAG_RENDER_DIV") {
        if let Ok(n) = v.trim().parse::<u32>() {
            if (2..=8).contains(&n) {
                return Some(n);
            }
        }
    }
    ps1_shading().then(crate::ps1_style::render_div)
}

fn names() -> Vec<String> {
    CHOICES.map(String::from).to_vec()
}

/// A choice's place from its name (any case) or its number.
fn parse(text: &str) -> Option<u8> {
    nvf_play::settings::choice_of(text, &names(), |v| v.round().clamp(0.0, 3.0) as usize).map(|i| i as u8)
}

/// [`wanted`]'s rule: the test aid first, then the saved row, then the platform default
/// (`Half` on Android to cut RGBA8 texture memory 4× under unified RAM, `Full` on Desktop)
/// [design, #7981].
fn decide_for(aid: Option<&str>, stored: Option<u8>, is_android: bool) -> u8 {
    aid.and_then(parse).or(stored).unwrap_or(u8::from(is_android))
}

fn decide(aid: Option<&str>, stored: Option<u8>) -> u8 {
    decide_for(aid, stored, cfg!(target_os = "android"))
}

/// How many mip levels this run's world textures leave out: the test aid when set, else the
/// saved row (only for a `--play` run, `read_ini`, as for Occlusion culling), else none.
/// Decided at the first call.
pub fn wanted(read_ini: bool) -> u8 {
    let place = *RUN.get_or_init(|| {
        let stored = if read_ini { crate::settings::stored_at_start(KEY).and_then(|v| parse(&v)) } else { None };
        decide(std::env::var(ENV).ok().as_deref(), stored)
    });
    let _ = keep_player_detail();
    place_skip(place)
}

/// The start's log line for a size.
pub fn describe(skip: u8) -> &'static str {
    match skip {
        0 => "Full",
        1 => "Half (largest mip level left out)",
        2 => "Quarter (two largest mip levels left out)",
        _ => "PS1 (four largest mip levels left out; 16-texel floor)",
    }
}

/// The row's value: the next start's choice (module notes).
#[derive(Resource, Default)]
pub struct TextureSizeRow(pub u8);

fn chosen(w: &World) -> String {
    CHOICES[usize::from(w.resource::<TextureSizeRow>().0.min(3))].to_string()
}

fn take(w: &mut World, text: &str) -> bool {
    let Some(skip) = parse(text) else { return false };
    w.resource_mut::<TextureSizeRow>().0 = skip;
    true
}

/// Registers the Texture size row (Graphics › Detail and Distance; nvf-settings-layout places
/// it). Its value before the INI is read is the default (Full, or the test aid's): what
/// Defaults puts back. The INI's saved value replaces it at PostStartup.
pub fn add_row(app: &mut App, group: &'static str) {
    app.insert_resource(TextureSizeRow(decide(std::env::var(ENV).ok().as_deref(), None)));
    nvf_play::settings::add_choice_list(
        app,
        nvf_play::settings::Setting { key: KEY, group, label: LABEL, note: NOTE, switches: "", get: |_| false, set: |_, _| {}, slider: None },
        nvf_play::settings::ChoiceList { names: |_| names(), chosen, pick: take, save: chosen, load: take, ask_keep: false },
    );
    // Read once at the start ([`wanted`]): the row keeps the next start's choice.
    nvf_play::settings::set_applies_at_start(app, KEY);
    nvf_play::settings::add_setting(
        app,
        nvf_play::settings::Setting {
            key: KEEP_KEY,
            group,
            label: KEEP_LABEL,
            note: KEEP_NOTE,
            switches: "",
            get: |_| keep_player_detail(),
            set: |_, on| {
                let _ = KEEP.set(on);
                nvf_assets::texture::set_keep_player_textures(on);
            },
            slider: None,
        },
    );
    nvf_play::settings::set_applies_at_start(app, KEEP_KEY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_aid_wins_then_the_saved_row_then_full() {
        assert_eq!(decide(Some("Half"), Some(2)), 1);
        assert_eq!(decide(Some("quarter"), None), 2);
        assert_eq!(decide(Some("0"), Some(2)), 0);
        assert_eq!(decide(None, Some(1)), 1);
        assert_eq!(decide(None, None), 0, "Full by default");
        assert_eq!(decide_for(None, None, false), 0, "Desktop defaults to Full");
        assert_eq!(decide_for(None, None, true), 1, "Android defaults to Half");
        assert_eq!(decide_for(Some("Full"), None, true), 0, "aid overrides Android Half default");
        assert_eq!(decide_for(None, Some(0), true), 0, "stored INI overrides Android Half default");
        assert_eq!(decide(Some("huge"), Some(1)), 1, "an aid value that is no choice leaves the row's");
    }

    #[test]
    fn a_choice_is_read_by_name_or_number() {
        assert_eq!(parse("Full"), Some(0));
        assert_eq!(parse(" half "), Some(1));
        assert_eq!(parse("2"), Some(2));
        assert_eq!(parse("9"), Some(2), "a number past the list is its last choice");
        assert_eq!(parse("tiny"), None);
    }

    #[test]
    fn the_note_fits_and_says_when_it_applies() {
        assert!(NOTE.chars().count() <= 200, "{} characters", NOTE.chars().count());
        assert!(NOTE.ends_with("Takes effect at the next start."));
    }

    #[test]
    fn picking_in_the_page_keeps_the_choice_for_the_next_start() {
        let mut world = World::new();
        world.insert_resource(TextureSizeRow(0));
        assert!(take(&mut world, "Quarter"));
        assert_eq!(chosen(&world), "Quarter");
        assert!(!take(&mut world, "tiny"));
        assert_eq!(chosen(&world), "Quarter");
    }
}
