# Technical overview

DUB Workbench is a Windows desktop application built with Tauri 2 and Rust. Vue 3 / TypeScript render the interface through WebView2. Media processing uses external executables configured by the user.

- **Audio Sync:** local FFmpeg decoding, compact acoustic features, correlation, robust delay and relative tempo estimation. See [algorithm documentation](../AUDIO-SYNC.md).
- **Batch comparison:** filename/episode identification, manual alignment, sequential analysis, individual reports.
- **MKV Merge:** container operations with MKVToolNix, per-job options and attachments, without video re-encoding.
- **Processing:** Rust validates inputs and runs external processes; progress and cancellation are exposed through Tauri IPC.
- **Settings:** local user configuration, window state, theme, encoding options.

The public screenshots use demonstration inputs and illustrative analysis reports. Actual results depend on the input media, installed tools, and hardware.

Build instructions: [Русский](../README.md) · [English](../README.en.md).
