//! Compile the actual application core without Tauri's native GUI dependencies.
//! The desktop IPC commands are not part of this test target.
#[path = "../../src-tauri/src/engine.rs"]
mod engine;
#[expect(
    dead_code,
    reason = "desktop IPC reads serialized DTOs and uses this module"
)]
#[path = "../../src-tauri/src/model.rs"]
mod model;
#[expect(
    dead_code,
    reason = "desktop IPC calls core entry points not used by every test"
)]
#[path = "../../src-tauri/src/operations.rs"]
mod operations;
#[path = "../../src-tauri/src/runner.rs"]
mod runner;

#[path = "../../src-tauri/src/guides.rs"]
mod guides;

#[expect(dead_code, reason = "desktop IPC calls the mux entry points")]
#[path = "../../src-tauri/src/mux.rs"]
mod mux;

#[path = "../../src-tauri/src/tool_versions.rs"]
mod tool_versions;
