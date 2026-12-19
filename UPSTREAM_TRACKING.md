# NVForever upstream / fork tracker

Tracking all NVForever PRs and upstream candidates worked from this fork (`bogocat/NVForever`). Local diagnostics live in `bogocat/gaming` docs (`docs/nvf-android.md`, `docs/nvf-diag-android.patch`, `docs/nvf-upstream-prs.md`) and `nvf-build-diag-rN` worktrees.

Fork issues are **enabled** (2026-12-18) and are the per-candidate tracker for work that has not yet become an upstream PR. Upstream bugs go to `LootJunkieAzza/NVForever`.

## Open PRs from this fork

- [#8440](https://github.com/LootJunkieAzza/NVForever/pull/8440) — **Display: add a 40 fps frame-rate limit choice** (branch `upstream/40fps` in this fork, commit `132c6b9ee`, based on upstream `main` `e836d6e6e`).
  - Scope: `frame-cap` choices `[0, 30, 40, 60, 90, 120, 144]`, Android Mobile frame limit 30/40/60, legacy six-choice INI fraction mapping preserved, desktop launcher list + test updated.
  - Verification: `cargo test -p nvf-launcher --lib display::tests::frame_rate_limit_steps` passes; Android APK built and installed locally on RP6 as `diag-r13-dc11c797f7.apk`; RP6 operator check pending.
  - **Status (2026-12-18):** OPEN. Owner review comment: *CHANGES NEEDED — the code is right, but the commit is not signed off and no issue is named; CI has not run (first-time contributor: the owner must approve the runs)*. Before resubmitting: signed-off commit + name/link an upstream issue.

## Related upstream issues / PRs (not authored from this fork)

- [#8433](https://github.com/LootJunkieAzza/NVForever/issues/8433) — Android `#8000` load drain waits 7-9 s on `LateMeshes` marks. Our measurements + `diag-r11` skip-late prototype (`NVF_DIAG_DRAIN_SKIP_LATE=1`) are in the issue. **jojokengly's PR [#8436](https://github.com/LootJunkieAzza/NVForever/pull/8436) MERGED 2026-12-18 07:17 UTC** (merge commit `1c8a7eab5`: drains deferred RenderAsset upload queues instead of LateMeshes marks). Issue still shows open; re-measure our load times without the diag env against a post-merge build and likely drop `NVF_DIAG_DRAIN_SKIP_LATE=1` — fork issue #7.
- [#7981](https://github.com/LootJunkieAzza/NVForever/issues/7981) — bindless texture path / Adreno kgsl RBBM faults. Our `NVF_DIAG_NO_BINDLESS=1` diagnostic and Adreno 740 1174 s+ fault-free result commented 2026-12-16; no maintainer reply yet. Workaround stays in device `diag_env.txt`.
- [#5026](https://github.com/LootJunkieAzza/NVForever/issues/5026) — open; our Adreno 740 measurement comment posted; no update yet.
- [#7386](https://github.com/LootJunkieAzza/NVForever/issues/7386) — Pip-Boy glance lights/distance; adjacent to our glance issues #3/#4.

## Base

- Local `nvf-build-diag-r20` merged upstream release **v0.10.0** (`82a3a3b39`) at merge commit `fa7964fa1`; diag-r21 (`a89fdbd02`) on top; local diag patch is `git diff v0.10.0..HEAD` (`docs/nvf-diag-android.patch`).
- **Upstream `main` is now 364 commits ahead of v0.10.0** (`9483c5b06`, 2026-12-18) and includes #8436. Local branches have not been rebased — fork issue #7.

## Candidate changes (fork issues, not yet upstream PRs)

- **[#2](https://github.com/bogocat/NVForever/issues/2) PS1 look** (local `diag-r12/r13/r17`, cumulative `d8f45b60b`): `texture-size=PS1` turns on simplified diffuse/vertex shading (normal/spec/ORM/occlusion/depth/glow/env maps stripped; matte diffuse) and Bilinear render scale output/5 = 384x216 at 1080p (HUD native). Measured on RP6 exterior 75 s spin: GPU busy 68.0% -> 44.5%, GPU wall 21.08 -> 13.52 ms, 0 faults. r14-r17 add settings rows (PS1 render scale, upscale filter, dither, scanlines, CRT, texture floor, vertex snap, nearest textures, compact HUD) and generic `render-scale`; still needs cleanup + upstream tests.
- **[#3](https://github.com/bogocat/NVForever/issues/3) Pip-Boy Glance with script-driven Pip-Boy replacements** (local `diag-r18` `de879b8b0`): `carried_pipboy`/`has_pipboy` + `Body.virtual_pipboy`; glance raises with Pip-Boy 2500/Readius when the mod only equips in MenuMode. User verified in-game.
- **[#4](https://github.com/bogocat/NVForever/issues/4) Glance sizes to 250% + handheld sleeve** (local `diag-r21` `a89fdbd02`): sizes `70..250%`; `actors.rs` counts only `pipboy3000` models as forearm-covering so handheld replacements keep the `Pipboyoff` sleeve.
- **[#5](https://github.com/bogocat/NVForever/issues/5) Restart-required preset/settings changes visible** (local `diag-r19` `2e1b5fb01`): `AppliedAtStart`/`pending_restart_rows`, preset row note names pending rows, restart prompt default on, start-only row notes.
- **[#6](https://github.com/bogocat/NVForever/issues/6) `ForcePlayIdle` queued vs `IsIdlePlaying` race** (B42 Loot + B42 Interact ShowOff): local script workaround in `nvf-test`; engine-side ordering deferred.
- **[#7](https://github.com/bogocat/NVForever/issues/7) Rebase diag patch + `local/linux-x86` onto upstream main** — post-v0.10.0 (364 commits, #8436 merged), re-measure load drain, rebuild diag-r22.
- **Tool-side only (stays in `bogocat/gaming`)**: small PS1 HUD presets `hud-ps1-small` / `hud-default`; 30 Hz physics option; `bin/nvf` device toolkit; `bin/nvf-linux` nova toolkit (gaming PR #28).
- **Deferred, unfiled**: floating distant LOD model during cell streaming; binding layers (M1/M2 layer mapping).
