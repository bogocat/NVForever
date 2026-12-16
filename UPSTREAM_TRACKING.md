# NVForever upstream / fork PR tracker

Tracking all NVForever PRs and upstream candidates worked from this fork (`bogocat/NVForever`). Local diagnostics live in `bogocat/gaming` docs (`docs/nvf-android.md`, `docs/nvf-diag-android.patch`) and `nvf-build-diag-rN` worktrees.

## Open PRs from this fork

- [#8440](https://github.com/LootJunkieAzza/NVForever/pull/8440) — **Display: add a 40 fps frame-rate limit choice** (branch `upstream/40fps` in this fork, commit `132c6b9ee`, based on upstream `main` `e836d6e6e`).
  - Scope: `frame-cap` choices `[0, 30, 40, 60, 90, 120, 144]`, Android Mobile frame limit 30/40/60, legacy six-choice INI fraction mapping preserved, desktop launcher list + test updated.
  - Verification: `cargo test -p nvf-launcher --lib display::tests::frame_rate_limit_steps` passes; Android APK built and installed locally on RP6 as `diag-r13-dc11c797f7.apk`; RP6 operator check pending.

## Related upstream issues / PRs (not authored from this fork)

- [#8433](https://github.com/LootJunkieAzza/NVForever/issues/8433) — Android `#8000` load drain waits 7-9 s on `LateMeshes` marks. Our measurements + `diag-r11` skip-late prototype (`NVF_DIAG_DRAIN_SKIP_LATE=1`, exterior start 5.85-6.08 s, travel 0.71-0.95 s / 3.06-3.11 s, 0 kgsl faults) are in the issue. **Taking: jojokengly, draft PR [#8436](https://github.com/LootJunkieAzza/NVForever/pull/8436)** (drains deferred RenderAsset upload queues instead of LateMeshes marks). Track #8436; don't duplicate.
- [#7981](https://github.com/LootJunkieAzza/NVForever/issues/7981) — bindless texture path / Adreno kgsl RBBM faults. Our `NVF_DIAG_NO_BINDLESS=1` diagnostic and Adreno 740 1174 s+ fault-free result commented 2026-12-16; no maintainer reply yet. Workaround stays in device `diag_env.txt`.
- [#5026](https://github.com/LootJunkieAzza/NVForever/issues/5026) — open; our Adreno 740 measurement comment posted; no update yet.

## Candidate changes (not yet upstream PRs)

- **PS1 look (local `diag-r12/r13`, branch `nvf-build-diag-r13` `dc11c797f`)**: `texture-size=PS1` turns on simplified diffuse/vertex shading (normal/spec/ORM/occlusion/depth/glow/env maps stripped; matte diffuse) and Bilinear render scale output/5 = 384x216 at 1080p (HUD native). Measured on RP6 exterior 75 s spin: GPU busy 68.0% -> 44.5%, GPU wall 21.08 -> 13.52 ms, 0 faults. Needs an explicit settings row / clean UX (instead of env hooks wired to texture-size=PS1) + tests before an upstream PR.
- **Small PS1 HUD preset (local `gaming` tool presets `hud-ps1-small` / `hud-default`)**: 75% health/AP/compass part sizes, Green HUD + Pip-Boy, Original raster font; applied via existing in-game Performance preset row or `nvf preset apply`; default preset restores 100%/Amber. Tool-side only, no engine change.
- **Snowglobe / B42 Interact + B42 Loot ShowOff idle-state race**: local script workaround in `nvf-test`; engine-side `ForcePlayIdle` state ordering issue deferred (future upstream issue candidate).
- **Deferred**: floating distant LOD model during cell streaming; binding layers (M1/M2 layer mapping).
