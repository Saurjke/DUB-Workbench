# Review of MKV Muxing Batch GUI forks (0.3.30)

Sources: [Pheromir](https://github.com/Pheromir/mkv-muxing-batch-gui), [dev-zetta changelog](https://github.com/dev-zetta/mkv-muxing-batch-gui/blob/main/CHANGELOG.md), [FlamingWater35](https://github.com/FlamingWater35/advanced-mkv-muxer), [issue 170](https://github.com/yaser01/mkv-muxing-batch-gui/issues/170).

| Feature | DUB Workbench |
|---|---|
| Discard old chapters, multiple default/forced flags, commentary | Already implemented in the mux planner. |
| Source and external subtitle compression | Existing typed settings, default none. |
| Video name / language | Language was available; added editable name with preserve-source option. |
| Audio/subtitle tab presets | Added save/apply/delete; leave path, delay and per-file overrides intact. |
| MKV title / no mux date | Existing backend options; title controls exposed, remove mode remembered, no-date already in profile. |
| Bundled/installed MKVToolNix | Shared or separate user installation already selectable. Bundling external binaries or cloning updater not needed. |
| Favorite languages | Existing profile settings; Russian is default for new profiles. Existing profiles are not overwritten. |
| Extra arguments | Avoid arbitrary command switches that can bypass output, track selection or source protection; expose typed options. |
| Output name template | Added restricted placeholders for source, episode, resolution, and queue index. Ambiguous episode or invalid filename blocks planning; no path traversal. |
| Output audio guard | Enabled by default; can be disabled deliberately for silent video. |
| M2TS, literal paths, output collision handling, nonempty output, exit code handling | Existing implementation; CRC now always removes old filename CRC when calculating a new one. |
| Issue #170 | A link to an alternative fork, not a reproducible defect. |

The implementation is independent of the forks' GUI and retains existing DUB Workbench interaction patterns.
