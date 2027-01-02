<p align="center">
  <img src="docs/assets/logo.png" width="100" alt="DUB Workbench logo">
</p>
<h1 align="center">DUB Workbench</h1>
<p align="center"><a href="README.md">Русский</a> · English</p>
<p align="center"><b>Audio dubs, subtitles, chapters and MKV assembly — in one place.</b></p>
<p align="center">
  <img src="https://img.shields.io/badge/version-v0.3.75-51cbb1?style=flat-square" alt="Version v0.3.75">
  <img src="https://img.shields.io/badge/Windows-x64-68a9da?style=flat-square" alt="Windows x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-51cbb1?style=flat-square&logo=opensourceinitiative&logoColor=white" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-Tauri_2-f4c478?style=flat-square" alt="Rust and Tauri 2">
</p>

![DUB Workbench home](docs/assets/home.png)

DUB Workbench is a desktop companion for building a personal media library from different releases of the same movie or series. You might have excellent Blu-ray video, a dub from another release and subtitles that appear too early or too late. Instead of juggling command-line tools and BAT files, compare the tracks, correct their timing and assemble the finished MKV in one application.

It works with local files without uploading them to a server, using familiar tools: FFmpeg, eac3to, QAAC and MKVToolNix.

> **v0.3.75 (Update 3).** [Releases](https://github.com/Saurjke/DUB-Workbench/releases) · [Changelog](CHANGELOG.md)

## What you can do

| Tool | When to use it |
| --- | --- |
| **Audio Sync** | Find the offset between an original and an alternate audio track, or detect a speed mismatch. |
| **Subtitle Sync** | Shift every cue in ASS, SSA or SRT subtitles, individually or for a whole season. |
| **Chapter Sync** | Adjust Matroska XML chapter timestamps while preserving labels and structure. |
| **Batch Delay** | Apply audio offsets from folder names such as `-990`, create folders from a delay list, or enter an offset manually. |
| **MKV Merge** | Combine video, multiple dubs, subtitles, chapters and fonts without re-encoding. |
| **Audio FPS** | Change audio speed to match releases with different frame rates. |
| **Audio and video encoding** | Separate codec, encoder and container selection; Smart, manual and custom presets. Copy changes the container without re-encoding. |
| **Audio tracks** | Change track order, language, name and flags, or add an external track. |
| **Metadata, renaming and other operations** | Batch-edit file properties and names, cut or insert segments, collect outputs and remove unwanted audio tracks. |

## From comparison to a finished release

### 1. Audio Sync — find the offset

Select the reference and alternate audio tracks. Audio Sync compares several points in the recordings and reports the offset, correlation, estimated precision and control measurements. Its report can also reveal possible differences in speed or editing.

![Single-file Audio Sync comparison](docs/assets/audio-sync.png)

![Audio Sync results](docs/assets/audio-sync-detail.png)

**Three analysis modes:** Standard compares energy patterns, Spectral uses frequency features, and Automatic rechecks uncertain results. Independent checks of shared audio and stereo differences help reject accidental matches. The chart shows measured corrections, the fitted model and local residuals; uncertain measurements remain marked separately.

**Speed mismatch.** A consistent drift can point to a conversion such as 24 → 23.976 FPS. The reported delay is the correction *after* speed adjustment; it should not be applied to the unadjusted track.

![Speed mismatch and recommended FPS conversion](docs/assets/audio-sync-speed.png)

**Local editing differences.** A dominant offset and residual discrepancies can be inspected separately. A uniform correction is not safe for all edits; review uncertain or inconsistent results before batch application.

![Local discrepancies and residual chart](docs/assets/audio-sync-edit-difference.png)

**Extended content analysis (development preview).** The content map and local delay chart help locate different intros, suspected cuts and additions before manual editing in Audacity. [Illustrated guide](docs/AUDIO-CONTENT.en.md).

![Illustrative local delay chart](docs/assets/audio-content-delay-en.svg)


For a whole season, batch comparison matches episodes by number or filename. Check the pairs and adjust them before analysis. The in-memory report cache restores prior results during the current session only when files, streams and analysis parameters are unchanged. Restarting the app always triggers a fresh analysis.

![Episode matching](docs/assets/audio-sync-batch-matching.png)

![Batch analysis queue](docs/assets/audio-sync-batch-queue.png)

Green results indicate a confirmed constant shift; yellow results are preliminary estimates. Open each pair's report for details, and review preliminary results manually. Audio alone cannot reveal an exact video frame rate, and different edits may require manual correction.

<details>
<summary>Detailed episode report</summary>

![Control measurements](docs/assets/audio-sync-batch-detail.png)

</details>

### 2. Correct audio, subtitles and chapters

Send delays directly from Audio Sync to the folder-creation list, Subtitle Sync or Chapter Sync. Folder creation deduplicates repeated offsets; subtitle and chapter correction retains episode-specific assignments.

**Batch Delay.** Select a root directory containing subfolders named by offset. The app builds the queue and selects a compatible processing method. Supported formats can be shifted without re-encoding; frame-based accuracy depends on the format. Zero offsets are omitted when importing a folder-creation list; an explicitly queued zero-delay job copies the original.

![Batch Delay](docs/assets/batch-delay.png)

**Subtitle Sync.** Apply one offset to the start and end of every cue, not just the first one. For example, `-990 ms` moves the cues 990 ms earlier. Use single or batch correction, with editable offsets per episode. ASS/SSA has 10 ms timestamp resolution and SRT has 1 ms; cues crossing the beginning of the video are handled at zero.

![Subtitle Sync](docs/assets/subtitle-sync.png)

**Chapter Sync.** Shift chapter start and end timestamps, including nested Matroska XML chapters. Names, UIDs and structure are preserved, and negative timestamps are clamped to zero.

![Chapter Sync](docs/assets/chapter-sync.png)

Both tools keep the originals and write `-new` copies one directory above the source folder. For example, `Ru Subs/Full/01.ass` becomes `Ru Subs/01-new.ass`.

### 3. MKV Merge — bring everything together

Add the source videos, groups of dubs, subtitles, chapters and attachments such as fonts. Check episode matching, adjust languages, track names, delays and flags, and customize individual jobs when needed.

![MKV Merge track matching](docs/assets/mkv-matching.png)

The queue is prepared before processing starts. Separate audio and subtitle counters open the settings for each job. Progress and status are visible during muxing, controls are available above and below the queue, and the interface unlocks after processing.

![MKV Merge queue](docs/assets/mkv-merge.png)

Muxing does not re-encode or remove the originals.

## Encoding and other operations

Video encoding features FFmpeg presets, including NVIDIA NVENC, CPU (libx264/libx265) and Vulkan Video when supported by the hardware, driver and FFmpeg build. Test a custom preset on a short clip before committing to a lengthy job.

![Video encoding](docs/assets/video-encoding.png)

**Audio FPS.** Choose the source and target FPS, output format and bitrate mode: match the original, automatic, or manual. Matching the original bitrate is the default where supported; it avoids unnecessary bitrate increases when the codec stays the same. Results use the `_fps` suffix and are written one directory above the source.

![Audio FPS and bitrate settings](docs/assets/audio-fps.png)


Audio tools support conversion, FPS adjustment, quality settings for QAAC, MP3 and OGG, and additional eac3to/FFmpeg options where supported. Download standalone BAT files for the relevant operations (18 consolidated scripts). They use Windows PowerShell and external tools, with interactive settings. All 44 originals are preserved in docs/original-bat. See [BAT audit](Tests/audits/BAT-AUDIT-v0.3.54.md) for limitations.

**MKV Merge:** refreshing the file list validates file changes and reuses identification within the session. Track rename and default flag operations edit source metadata through mkvpropedit by default, verified with mkvmerge. Uncheck direct editing for a safe copy.


**Dolby Audio:** DialNorm metadata preservation, decode attenuation and DRC are independent settings. For releases without DialNorm attenuation, disable metadata preservation and keep decode DialNorm and DRC off. FFmpeg conversion requires its accompanying FFprobe. Stream copying does not modify metadata.


## Getting started

The setup wizard helps you locate external tools and choose interface and audio preferences. Reopen it from the header whenever you need to. Changes are saved only at the end; if a tool is missing, the app warns you and prevents dependent operations from running.

![Welcome screen](docs/assets/setup-welcome.png)

<details>
<summary>Interface setup and completion</summary>

![Interface preferences](docs/assets/setup-interface.png)

![Setup complete](docs/assets/setup-finish.png)

</details>

Choose Russian or English, light or dark appearance, custom accent colors, notifications and diagnostic logs. Preferences, window size and last-used folders for individual workflows persist between sessions.

![Light appearance](docs/assets/settings-light.png)

<details>
<summary>Audio quality settings</summary>

![Audio settings](docs/assets/settings-audio.png)

</details>

## Build and run

For Windows x64:
- [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
- [Rust](https://rustup.rs/) (stable, x86_64-pc-windows-msvc target) and [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with Desktop development with C++.
- [Node.js LTS](https://nodejs.org/) and npm to rebuild the frontend; the current script can use a packaged dist without Node.js.

Download the desired source version, run `build-windows.cmd` from the project root and wait for the build to finish. The executable appears in `release-v<version>`. Then configure the paths to the external utilities.

### External tools

| Tool | Purpose |
| --- | --- |
| [eac3to](https://www.videohelp.com/software/eac3to) | Audio delay, FPS adjustments and audio conversion. |
| [FFmpeg](https://ffmpeg.org/download.html) | Audio Sync, media conversion and encoding. |
| [QAAC](https://github.com/nu774/qaac/releases) | AAC/ALAC encoding using compatible Apple CoreAudio. |
| [MKVToolNix](https://mkvtoolnix.download/downloads.html) | mkvmerge for muxing; mkvpropedit for container metadata. |

Install these tools separately; they are not bundled in the executable. eac3to 4.05 or newer is recommended for advanced parameters. Hardware encoding availability depends on your system.

## History and feedback

Read the full [CHANGELOG.md](CHANGELOG.md) and [Audio Sync notes](docs/AUDIO-SYNC.md). The in-app release history is accessible from the version number in the sidebar.

The project is developed iteratively around real media-library workflows. Found a bug? Open an [issue](https://github.com/Saurjke/DUB-Workbench/issues) with the version, file format, steps to reproduce and the error message. Do not share personal data or media without authorization.

Screenshots show the v0.3.75 interface with fictional paths and simulated demonstration results, not real measurements.

## License and credits

DUB Workbench uses Rust, Tauri 2, Vue 3 and TypeScript and is available under the [MIT License](LICENSE). The project has studied approaches from [MKV Muxing Batch GUI](https://github.com/yaser01/mkv-muxing-batch-gui) and recommendations from [BeautifulRust](https://github.com/morganlinton/BeautifulRust). Third-party notices are retained; external utilities have their own licensing terms.

[Tests and audits](Tests/) · [Third-party licenses](docs/licenses/)
