<p align="center"><img src="docs/assets/logo.png" width="100" alt="DUB Workbench logo"></p>
<h1 align="center">DUB Workbench</h1>
<p align="center"><b>Audio and video workstation</b><br>Dub synchronization, track processing and batch Matroska muxing in one desktop application.</p>
<p align="center"><a href="README.md">Русский</a> · English</p>
<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-51cbb1?style=flat-square&logo=opensourceinitiative&logoColor=white" alt="License: MIT"></a>
</p>

![DUB Workbench home](docs/assets/home.png)

DUB Workbench brings common media processing workflows into one graphical interface. Configure jobs, preview settings, monitor progress and run the installed command-line tools without manually assembling commands or batch files. The app uses Rust, Tauri 2, Vue 3 and TypeScript.

## License

DUB Workbench's own code is licensed under the [MIT License](LICENSE), allowing use, modification and distribution, including commercial use, with the copyright and license notices preserved. Third-party libraries and external tools remain subject to their own licenses and notices.

## Features

| Tool | Purpose |
| --- | --- |
| **Audio Sync** | Compare reference and alternate audio, estimate delay, relative speed and possible editing differences. |
| **Batch comparison** | Automatically match unambiguous episode numbers or filenames, adjust alignment manually, review individual results. |
| **MKV Merge** | Batch mux video, audio, subtitles, chapters and attachments without re-encoding. |
| **Batch delay** | Apply signed delays from folder names or manually, create folders from lists. |
| **Audio FPS conversion** | Adjust audio duration for different frame-rate workflows. |
| **Audio tracks** | Change track order, languages, names and default flags; add external audio. |
| **Audio encoding** | Convert audio with FFmpeg and QAAC, with configurable quality. |
| **Video encoding** | NVIDIA NVENC, CPU and Vulkan Video where supported, GPU decode selection and custom presets. |
| **Metadata and renaming** | Batch edit file properties and names. |
| **Other operations** | Insert or cut audio segments, collect processed files, remove audio tracks. |

## Audio Sync

Compare audio tracks from different releases using shared acoustic features, local waveform refinement and stereo difference information when available. The tool estimates a constant offset or relative speed, shows an interactive delay graph and control measurements, and distinguishes confirmed from provisional or unreliable results.

![Audio Sync report](docs/assets/audio-sync-detail.png)

In batch mode, reference and alternate tracks are displayed in aligned columns. Missing episodes remain unmatched. The review queue shows per-pair status, progress, delay and correlation; the detail dialog contains the full report. Copying includes every queue row, with approximate estimates marked and missing results shown as dashes. Every row can be transferred to the delay workflow; confirmed constant delays are numeric, other rows are dashes and do not create folders.

![Batch matching](docs/assets/audio-sync-batch-matching.png)

![Batch analysis queue](docs/assets/audio-sync-batch-queue.png)

![Individual pair report](docs/assets/audio-sync-batch-detail.png)

Audio alone cannot reliably reveal the actual video frame rate. Relative tempo estimates and precision indicators are not guarantees; different edits and weak matches may require manual verification. Confirmed constant delays can be transferred to the batch delay workflow.

[Audio Sync algorithm documentation (Russian)](AUDIO-SYNC.md).

## MKV Merge

Organize media files into groups, align external audio/subtitles with video, select track order and default flags, add chapters and common or individual attachments, and review the job queue before muxing.

![MKV matching](docs/assets/mkv-matching.png)

![Mux queue](docs/assets/mkv-merge.png)

## Encoding and preferences

Encoding quality, presets and output containers are configurable. Custom presets support CPU encoding (libx264/libx265), NVIDIA NVENC and Vulkan Video (H.264, HEVC, AV1, subject to FFmpeg, driver and GPU support). Vulkan encoding uses CPU decoding and NV12 (8-bit) frame upload. Test a draft preset before saving: the app encodes a short clip to a temporary file without modifying the source, or uses a synthetic test pattern when no source is selected.

Switch between Russian and English in Settings → General. The selection is persisted locally; external tool logs retain their original wording. Light and dark themes, accent colors and diagnostics are also available.

![Video encoding](docs/assets/video-encoding.png)

![Audio settings](docs/assets/settings-audio.png)

## Build on Windows

Requirements:

- Windows x64 with Microsoft Edge WebView2 Runtime.
- [Rust stable](https://rustup.rs/) (x86_64-pc-windows-msvc).
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with Desktop development with C++.
- [Node.js LTS](https://nodejs.org/) and npm to rebuild the frontend. The packaged dist directory allows the build script to use the prebuilt frontend when Node.js is unavailable.

Clone or download the repository, then run `build-windows.cmd` from its root. When compilation succeeds, launch `release-v0.3.31/dub-workbench.exe`. Configure paths to the required external tools in Settings.

| External tool | Purpose |
| --- | --- |
| [eac3to](https://www.videohelp.com/software/eac3to) | Audio delay, FPS conversion and format processing |
| [FFmpeg](https://ffmpeg.org/download.html) | Media analysis and encoding (including FFprobe) |
| [QAAC](https://github.com/nu774/qaac/releases) | AAC / ALAC encoding using Apple CoreAudio |
| [MKVToolNix](https://mkvtoolnix.download/downloads.html) | Matroska muxing and metadata editing |

Recommended versions: eac3to **4.05+** and QAAC **2.87+** (prefer 2.89). Audio settings support optional LUFS/true-peak measurement and dBTP normalization (4.05+), as well as Dolby DRC/DialNorm during PCM/FLAC decoding (4.01+). New features are off by default and version-checked before processing. QAAC receives PCM from FFmpeg and requires a matching Apple CoreAudioToolbox architecture. eac3to 4.04 fixes delay handling for non-48 kHz E-AC3; eac3to 4.02 and later are 64-bit. [eac3to history](https://www.videohelp.com/software/eac3to/version-history) · [QAAC history](https://www.videohelp.com/software/qaac/version-history).

External tools are not bundled; install them separately. QAAC and NVENC require compatible components or hardware. User preferences and window geometry are stored in the user's configuration directory, not beside the EXE.

Media analysis runs locally, without uploading audio. Source files are not overwritten by muxing. Review operation settings before processing; some file-management tools can move files. The application UI is currently Russian; screenshots use demonstration inputs and illustrative results.

## History and credits

[Changelog (Russian)](CHANGELOG.md) · [Technical overview](docs/technical-overview.md)

The project uses Rust, Tauri 2, Vue 3, TypeScript and Vite. Development studied approaches from [MKV Muxing Batch GUI](https://github.com/yaser01/mkv-muxing-batch-gui) and [BeautifulRust](https://github.com/morganlinton/BeautifulRust). Their license notices are retained; external utilities have their own licensing terms.

Report bugs and suggestions in Issues. Include the app version, file format and reproducible steps. Do not share private data or media without authorization.

### What’s new in 0.3.31

- Batch delay: two explicit processing types, compatible method selection, format warnings and MP3/AAC whole-frame shifting. Zero delay copies the source.
- Audio Sync: measured deviation map, common confirmed mean when spread is at most 40 ms, complete transfer of rows with placeholders for unknown results.
- MKV Merge: aligned video and MKV title fields, clearer disabled controls and consistent checkbox spacing; track presets temporarily removed.

### Batch delay modes

Without re-encoding: eac3to (WAV/W64/FLAC, AC3/E-AC3/DTS), or whole-frame ADTS AAC-LC and MP3; automatic mode combines both. MKA/M4A/OGG/Opus require a different method. MP3 cuts require an independent frame within 100 ms; obsolete Xing/Info/VBRI and ID3 metadata are omitted for nonzero shifts. The actual shift is logged. Re-encoding: retain the format for AAC/MP3/OGG/Opus/MKA/M4A or convert to M4A (QAAC) or AC3 (FFmpeg). Incompatible files are blocked; zero delay copies the original.
