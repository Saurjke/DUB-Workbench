//! DUB Workbench desktop application, Tauri commands and event bridge.
mod audio_sync;
mod engine;
mod guides;
mod model;
mod mux;
mod operations;
mod runner;
mod tool_versions; 
mod window_state;
use model::{Engine, Scan, Settings, Task};
use operations::{Request, Row, TrackInfo};
use runner::Runner;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc},
};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Serialize)]
struct JobEvent {
    input: String,
    status: String,
    message: String,
    done: usize,
    total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_size: Option<u64>,
}
#[derive(Clone, Serialize)]
struct LogEvent {
    message: String,
    error: bool,
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("settings.json"))
}
#[tauri::command]
fn load_settings(app: AppHandle) -> Result<Settings, String> {
    let path = settings_path(&app)?;
    if !path.exists() {
        return Ok(Settings::default());
    }
    serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    settings.validate()?;
    let path = settings_path(&app)?;
    let tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or("Не удалось определить папку настроек")?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        tmp.path(),
        serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
fn check_tools(settings: Settings) -> [bool; 5] {
    settings.tool_availability()
}
#[tauri::command]
async fn tool_versions(settings: Settings) -> Result<[Option<String>; 5], String> {
    tauri::async_runtime::spawn_blocking(move || tool_versions::installed(&settings))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_project_repository() -> Result<(), String> {
    guides::open_project_repository()
}

#[tauri::command]
fn open_tool_update(tool: String) -> Result<(), String> {
    guides::open_update(&tool)
}

#[tauri::command]
async fn scan_folders(root: String, mode: Option<String>) -> Result<Scan, String> {
    tauri::async_runtime::spawn_blocking(move || model::scan_with_mode(Path::new(&root), mode.as_deref().unwrap_or("auto")))
        .await
        .map_err(|e| e.to_string())?
}
fn log(app: &AppHandle, message: String, error: bool) {
    let _ = app.emit("dub-log", LogEvent { message, error });
}
fn event(app: &AppHandle, task: &Task, status: &str, message: String, done: usize, total: usize) {
    let _ = app.emit(
        "dub-job",
        JobEvent {
            input: task.input.to_string_lossy().into_owned(),
            status: status.into(),
            message,
            done,
            total,
            output_size: None,
        },
    );
}
#[tauri::command]
async fn run_tasks(
    app: AppHandle,
    state: State<'_, Arc<Runner>>,
    root: String,
    mode: Option<String>,
    selected: Vec<String>,
    settings: Settings,
) -> Result<(), String> {
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let cancelled = guard.cancellation();
        settings.validate()?;
        let plan = model::scan_with_mode(Path::new(&root), mode.as_deref().unwrap_or("auto"))?;
        let ids: HashSet<_> = selected.into_iter().collect();
        let tasks: Vec<_> = plan
            .tasks
            .into_iter()
            .filter(|t| ids.contains(t.input.to_string_lossy().as_ref()) && t.warning.is_none())
            .collect();
        if tasks.len() != ids.len() || tasks.is_empty() {
            return Err("План изменился или выбран конфликтующий файл. Обновите список.".into());
        }
        let available = settings.tool_availability();
        for t in &tasks {
            let ok = match t.engine {
                Engine::Eac3to => available[0],
                Engine::Ffmpeg | Engine::RawAac | Engine::RawMp3 => available[1],
                Engine::Qaac => available[1] && available[2],
                Engine::Copy => true,
            };
            if !ok {
                return Err(format!("Отсутствует утилита для {}", t.name));
            }
        }
        let total = tasks.len();
        log(&app, format!("Заданий: {total}"), false);
        let logger: engine::Log = Arc::new({
            let app = app.clone();
            move |message, error| log(&app, message, error)
        });
        let mut done = 0;
        let mut failures = 0;
        for task in &tasks {
            if cancelled.load(Ordering::Relaxed) {
                event(&app, task, "cancelled", "Отменено".into(), done, total);
                continue;
            }
            event(&app, task, "running", "Обработка".into(), done, total);
            log(
                &app,
                format!("{} · {:+} ms · {:?}", task.name, task.delay, task.engine),
                false,
            );
            let (status, message) = match engine::execute(task, &settings, cancelled, &logger) {
                Ok(()) => ("done", "Готово".to_owned()),
                Err(e) => {
                    failures += 1;
                    log(&app, format!("{}: {e}", task.name), true);
                    (
                        if cancelled.load(Ordering::Relaxed) {
                            "cancelled"
                        } else {
                            "failed"
                        },
                        e,
                    )
                }
            };
            done += 1;
            event(&app, task, status, message, done, total);
        }
        log(
            &app,
            format!("Завершено: {done}/{total}. Ошибок или отменено: {failures}"),
            failures > 0,
        );
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn cancel_tasks(state: State<'_, Arc<Runner>>) {
    state.cancel();
}
#[tauri::command]
async fn inspect_tracks(path: String, settings: Settings) -> Result<Vec<TrackInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        operations::track_info(Path::new(&path), &settings)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn scan_tool(request: Request) -> Result<Vec<Row>, String> {
    tauri::async_runtime::spawn_blocking(move || operations::scan(&request))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn read_delay_file(path: String) -> Result<String, String> {
    operations::read_delay_file(&path)
}
#[tauri::command]
async fn run_tool(
    app: AppHandle,
    state: State<'_, Arc<Runner>>,
    request: Request,
    selected: Vec<String>,
    settings: Settings,
) -> Result<(), String> {
    settings.validate()?;
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let cancelled = guard.cancellation();
        let ids: HashSet<_> = selected.into_iter().collect();
        let rows: Vec<_> = operations::scan(&request)?
            .into_iter()
            .filter(|r| r.warning.is_none() && ids.contains(r.input.to_string_lossy().as_ref()))
            .collect();
        if rows.is_empty() || rows.len() != ids.len() {
            return Err("Список изменился. Обновите предварительный просмотр.".into());
        }
        let log: engine::Log = Arc::new({
            let app = app.clone();
            move |message, error| {
                let _ = app.emit("tool-log", LogEvent { message, error });
            }
        });
        let total = rows.len();
        let mut done = 0;
        for row in &rows {
            let event = |status: &str, message: String, done| {
                let _ = app.emit(
                    "tool-job",
                    JobEvent {
                        input: row.input.to_string_lossy().into_owned(),
                        status: status.into(),
                        message,
                        done,
                        total,
                        output_size: None,
                    },
                );
            };
            if cancelled.load(Ordering::Relaxed) {
                done += 1;
                event("cancelled", "Отменено".into(), done);
                continue;
            }
            event("running", "Обработка".into(), done);
            log(format!("{} → {}", row.name, row.output.display()), false);
            let outcome = operations::execute(row, &request, &settings, cancelled, &log);
            done += 1;
            match outcome {
                Ok(()) => event("done", "Готово".into(), done),
                Err(e) => {
                    log(e.clone(), true);
                    event(
                        if cancelled.load(Ordering::Relaxed) {
                            "cancelled"
                        } else {
                            "failed"
                        },
                        e,
                        done,
                    );
                }
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn encode_preview(request: Request) -> Result<String, String> {
    operations::encode_preview(&request)
}
#[tauri::command]
async fn test_encode(request: Request, settings: Settings, source: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || operations::test_encode(&request, &settings, source))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_tool_guide(tool: String) -> Result<(), String> {
    guides::open(&tool)
}

#[tauri::command]
fn save_reference(path: String, content: String) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.is_absolute()
        || !p.extension().is_some_and(|e| {
            e.eq_ignore_ascii_case("bat")
                || e.eq_ignore_ascii_case("json")
                || e.eq_ignore_ascii_case("txt")
        })
        || content.len() > 4_000_000
    {
        return Err("Некорректный путь или размер файла".into());
    }
    // Native save dialog is the explicit user action; do not alter unrelated files.
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|e| format!("Выберите новое имя файла: {e}"))?;
    use std::io::Write;
    f.write_all(content.as_bytes()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn mux_list(path: String, kind: String, filter: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || mux::list(&path, &kind, &filter))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn mux_inspect(path: String, settings: Settings) -> Result<mux::Info, String> {
    tauri::async_runtime::spawn_blocking(move || mux::inspect(&path, &settings))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn mux_plan(request: mux::Request, settings: Settings) -> Result<Vec<mux::Job>, String> {
    tauri::async_runtime::spawn_blocking(move || mux::plan(&request, &settings))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn mux_pause(state: State<'_, Arc<Runner>>, paused: bool) {
    state.pause(paused);
}
#[tauri::command]
async fn mux_run(
    app: AppHandle,
    state: State<'_, Arc<Runner>>,
    request: mux::Request,
    settings: Settings,
    selected: Vec<String>,
) -> Result<(), String> {
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let cancel = guard.cancellation();
        let mut planned: std::collections::HashMap<_, _> = mux::plan(&request, &settings)?
            .into_iter()
            .map(|j| (j.input.clone(), j))
            .collect();
        let jobs: Vec<_> = selected
            .iter()
            .filter_map(|id| planned.remove(id))
            .filter(|j| j.warning.is_none())
            .collect();
        if jobs.len() != selected.len() || jobs.is_empty() {
            return Err("Очередь изменилась".into());
        }
        let log_file = if request.keep_log {
            let file = tempfile::Builder::new()
                .prefix("DUB-MKV-Merge-")
                .suffix(".txt")
                .tempfile_in(&request.destination)
                .map_err(|e| format!("Не удалось создать журнал: {e}"))?;
            let (file, path) = file.keep().map_err(|e| e.to_string())?;
            let _ = app.emit(
                "mux-log",
                LogEvent {
                    message: format!("Журнал: {}", path.display()),
                    error: false,
                },
            );
            Some(std::sync::Mutex::new(file))
        } else {
            None
        };
        let logger: engine::Log = Arc::new({
            let app = app.clone();
            move |message, error| {
                if let Some(file) = &log_file {
                    use std::io::Write;
                    let result = file.lock().map_err(|e| e.to_string()).and_then(|mut f| {
                        writeln!(f, "{}{}", if error { "ERROR: " } else { "" }, message)
                            .map_err(|e| e.to_string())
                    });
                    if let Err(e) = result {
                        let _ = app.emit(
                            "mux-log",
                            LogEvent {
                                message: format!("Ошибка записи журнала: {e}"),
                                error: true,
                            },
                        );
                    }
                }
                let _ = app.emit("mux-log", LogEvent { message, error });
            }
        });
        let total = jobs.len();
        let mut abort = false;
        for (i, j) in jobs.iter().enumerate() {
            let event = |status: &str, message: String, done| {
                let _ = app.emit(
                    "mux-job",
                    JobEvent {
                        input: j.input.clone(),
                        status: status.into(),
                        output_size: if status == "done" {
                            fs::metadata(&message).ok().map(|m| m.len())
                        } else {
                            None
                        },
                        message,
                        done,
                        total,
                    },
                );
            };
            if !abort {
                guard.wait_if_paused();
            }
            if abort || cancel.load(Ordering::Relaxed) {
                event("cancelled", "Отменено".into(), i + 1);
                continue;
            }
            event("running", "Объединение".into(), i);
            let job_logger: engine::Log = Arc::new({
                let app = app.clone();
                let input = j.input.clone();
                let logger = Arc::clone(&logger);
                move |message, error| {
                    if let Some(percent) = mux::progress_percent(&message) {
                        let _ = app.emit(
                            "mux-progress",
                            serde_json::json!({"input": input, "percent": percent}),
                        );
                    }
                    logger(message, error);
                }
            });
            match mux::run(j, &request, &settings, cancel, &job_logger) {
                Ok(path) => event("done", path, i + 1),
                Err(e) => {
                    logger(e.clone(), true);
                    event(
                        if cancel.load(Ordering::Relaxed) {
                            "cancelled"
                        } else {
                            "failed"
                        },
                        e,
                        i + 1,
                    );
                    abort = request.abort_on_error;
                }
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn audio_sync_streams(path: String, settings: Settings) -> Result<Vec<audio_sync::AudioStream>, String> {
    tauri::async_runtime::spawn_blocking(move || audio_sync::streams(&settings.tools.ffmpeg, &path))
        .await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn audio_sync_analyze(app: AppHandle, state: State<'_, Arc<Runner>>, settings: Settings,
    reference: String, reference_stream: u32, target: String, target_stream: u32
) -> Result<audio_sync::ResultReport, String> {
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        audio_sync::run(&settings.tools.ffmpeg, &reference, reference_stream, &target, target_stream,
            guard.cancellation(), |percent, stage| {
                let _ = app.emit("audio-sync-progress", serde_json::json!({"percent":percent,"stage":stage}));
            })
    }).await.map_err(|e| e.to_string())?
}

/// Starts the native Tauri application and registers its IPC commands.
///
/// # Panics
/// Panics if the desktop application cannot be initialized or run.
pub fn run() {
    tauri::Builder::default()
        .manage(Arc::new(Runner::default()))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| { window_state::install(app); Ok(()) })
        .invoke_handler(tauri::generate_handler![
            audio_sync_streams,
            audio_sync_analyze,
            load_settings,
            save_settings,
            check_tools,
            tool_versions,
            open_tool_update,
            open_project_repository,
            scan_folders,
            run_tasks,
            cancel_tasks,
            scan_tool,
            encode_preview,
            test_encode,
            run_tool,
            inspect_tracks,
            read_delay_file,
            open_tool_guide,
            save_reference,
            mux_list,
            mux_inspect,
            mux_plan,
            mux_pause,
            mux_run
        ])
        .run(tauri::generate_context!())
        .expect("DUB Workbench failed");
}
