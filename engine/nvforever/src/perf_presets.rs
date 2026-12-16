//! Performance presets: named bundles of `[Settings]` rows read from
//! `<NVForever home>/presets/*.json` (the files `bin/nvf preset` writes), shown as the
//! Graphics tab's "Performance preset" row. Picking one applies each known row through the
//! settings registry (live rows at once; rows marked next start stay saved for the next
//! start). Unknown keys are logged and skipped. A preset file is
//! `{"name": "...", "values": {"key": "value", ...}}`.
//!
//! Local prototype: the chosen name is kept in the INI as the row's state; the rows
//! themselves remain the truth at the next start.

use bevy::prelude::*;
use nvf_play::settings::{self, add_choice_list, ChoiceList, Setting, Settings};
use std::path::{Path, PathBuf};

pub const KEY: &str = "performance-preset";
const LABEL: &str = "Performance preset";
const NOTE: &str = "Named graphics presets from JSON files in the presets folder. Most rows apply at once; texture size takes effect at the next start.";
pub const ENV_AID: &str = "NVF_PLAY_TEST_PERF_PRESET";

#[derive(Resource, Clone, Debug, Default)]
pub struct PerfPresets {
    pub presets: Vec<(String, Vec<(String, String)>)>,
}

#[derive(Resource, Clone, Debug, Default)]
struct Chosen(String);

fn read_presets(dir: &Path) -> Vec<(String, Vec<(String, String)>)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")))
        .collect();
    paths.sort();
    for p in paths {
        let text = match std::fs::read_to_string(&p) {
            Ok(t) => t,
            Err(e) => {
                warn!("performance presets: {} not read: {e}", p.display());
                continue;
            }
        };
        let v: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                warn!("performance presets: {} not JSON: {e}", p.display());
                continue;
            }
        };
        let Some(obj) = v.get("values").and_then(|x| x.as_object()) else {
            warn!("performance presets: {} has no values object", p.display());
            continue;
        };
        let name = v
            .get("name")
            .and_then(|x| x.as_str())
            .map(str::to_string)
            .or_else(|| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "preset".into());
        let rows: Vec<(String, String)> = obj
            .iter()
            .map(|(k, val)| {
                let s = match val {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                (k.clone(), s)
            })
            .collect();
        out.push((name, rows));
    }
    out
}

fn names(world: &World) -> Vec<String> {
    let chosen = world.get_resource::<Chosen>().map(|c| c.0.clone()).unwrap_or_default();
    let mut v: Vec<String> = world
        .get_resource::<PerfPresets>()
        .map(|p| p.presets.iter().map(|(n, _)| n.clone()).collect())
        .unwrap_or_default();
    if chosen.is_empty() || chosen == "Custom" {
        v.push("Custom".into());
    }
    v
}

fn chosen(world: &World) -> String {
    world
        .get_resource::<Chosen>()
        .map(|c| if c.0.is_empty() { "Custom".into() } else { c.0.clone() })
        .unwrap_or_else(|| "Custom".into())
}

fn parse_number(raw: &str) -> Option<f32> {
    let t = raw.trim();
    if let Some(p) = t.strip_suffix('%') {
        p.trim().parse::<f32>().ok().map(|v| v / 100.0)
    } else {
        t.parse::<f32>().ok()
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn apply_rows(world: &mut World, name: &str, rows: &[(String, String)]) -> bool {
    let mut applied = 0usize;
    let mut skipped_disabled = 0usize;
    let mut unknown = Vec::new();
    let mut failed = Vec::new();
    for (key, value) in rows {
        let Some(i) = world.get_resource::<Settings>().and_then(|s| s.index(key)) else {
            unknown.push(key.clone());
            continue;
        };
        let disabled = world
            .get_resource::<Settings>()
            .and_then(|s| s.disabled_status(world, i))
            .is_some();
        if disabled {
            skipped_disabled += 1;
            continue;
        }
        let (is_choice, is_slider, want_bool) = {
            let s = world.resource::<Settings>();
            (
                s.choices(i).is_some(),
                s.list()[i].slider.is_some(),
                parse_bool(value),
            )
        };
        let ok = if is_choice {
            settings::load_text(world, i, value)
        } else if is_slider {
            parse_number(value).is_some_and(|v| settings::set_slider(world, i, v).is_some())
        } else if let Some(want) = want_bool {
            let now = (world.resource::<Settings>().list()[i].get)(world);
            if now == want {
                true
            } else {
                settings::flip(world, i).is_some()
            }
        } else {
            false
        };
        if ok {
            applied += 1;
        } else {
            failed.push(format!("{key}={value}"));
        }
    }
    if !unknown.is_empty() {
        info!("performance presets: {name}: {} key(s) not settings rows (skipped): {}", unknown.len(), unknown.join(", "));
    }
    if !failed.is_empty() {
        warn!("performance presets: {name}: {} row(s) not taken: {}", failed.len(), failed.join(", "));
    }
    info!("performance presets: applied {name}: {applied} row(s), {skipped_disabled} greyed/skipped");
    applied > 0
}

fn pick(world: &mut World, name: &str) -> bool {
    let Some(canon) = world
        .get_resource::<PerfPresets>()
        .and_then(|p| p.presets.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(n, rows)| (n.clone(), rows.clone())))
    else {
        return false;
    };
    if !apply_rows(world, &canon.0, &canon.1) {
        return false;
    }
    if let Some(mut c) = world.get_resource_mut::<Chosen>() {
        c.0 = canon.0;
    }
    true
}

fn load(world: &mut World, text: &str) -> bool {
    let t = text.trim();
    let canon = world
        .get_resource::<PerfPresets>()
        .and_then(|p| p.presets.iter().find(|(n, _)| n.eq_ignore_ascii_case(t)).map(|(n, _)| n.clone()));
    if let Some(mut c) = world.get_resource_mut::<Chosen>() {
        c.0 = canon.unwrap_or_else(|| "Custom".into());
    }
    true
}

fn apply_test_aid(world: &mut World) {
    let Ok(name) = std::env::var(ENV_AID) else { return };
    let name = name.trim().to_string();
    if name.is_empty() {
        return;
    }
    info!("test aid {ENV_AID}: applying {name}");
    let Some(i) = world.get_resource::<Settings>().and_then(|s| s.index(KEY)) else {
        warn!("test aid {ENV_AID}: performance-preset row is not registered");
        return;
    };
    if settings::pick(world, i, &name) {
        info!("test aid {ENV_AID}: {name} applied");
    } else {
        warn!("test aid {ENV_AID}: {name} not found or nothing applied");
    }
}

pub fn register(app: &mut App) {
    let Some(home) = fnv_install::EngineHome::default_root() else { return };
    let dir = home.join("presets");
    let presets = read_presets(&dir);
    if presets.is_empty() {
        info!("performance presets: none in {}: the {LABEL} row is not shown", dir.display());
        return;
    }
    let offered: Vec<&str> = presets.iter().map(|(n, _)| n.as_str()).collect();
    info!("performance presets: {} from {}: {}", presets.len(), dir.display(), offered.join(", "));
    app.insert_resource(PerfPresets { presets }).init_resource::<Chosen>();
    add_choice_list(
        app,
        Setting {
            key: KEY,
            group: "Graphics",
            label: LABEL,
            note: NOTE,
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList { names, chosen, pick, save: chosen, load, ask_keep: false },
    );
    app.add_systems(PostStartup, apply_test_aid.after(settings::apply_stored));
}
