//! DUB Workbench desktop application, Tauri commands and event bridge.
mod subtitle_sync;
mod chapter_sync;
mod sync_output;
mod audio_sync;
mod audio_sync_cache;
mod engine;
mod tool_output;
mod guides;
mod model;
mod mux;
mod mux_cache;
mod operations;
mod runner;
mod tool_versions; 
mod window_state;
use model::{Engine, Scan, Settings, Task};
use operations::{Request, TrackInfo};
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

fn dialog_directory(candidates: &[String], home: &Path) -> PathBuf {
    for candidate in candidates {
        let path = Path::new(candidate);
        if !path.is_absolute() { continue; }
        if path.is_dir() { return path.to_path_buf(); }
        if path.is_file() {
            if let Some(parent) = path.parent() { return parent.to_path_buf(); }
        }
    }
    home.to_path_buf()
}
#[tauri::command]
async fn dialog_start_directory(app: AppHandle, candidates: Vec<String>) -> Result<String, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || dialog_directory(&candidates, &home).to_string_lossy().into_owned())
        .await.map_err(|e| e.to_string())
}
#[tauri::command]
async fn is_existing_directory(path: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || existing_directory(Path::new(&path)))
        .await.map_err(|e| e.to_string())
}

fn existing_directory(path: &Path) -> bool {
    path.is_absolute() && path.is_dir()
}

#[cfg(test)]
#[test]
fn dropped_destination_requires_existing_absolute_directory() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("input.mkv");
    fs::write(&file, b"fixture").unwrap();
    assert!(existing_directory(dir.path()));
    assert!(!existing_directory(&file));
    assert!(!existing_directory(&dir.path().join("missing")));
    assert!(!existing_directory(Path::new(".")));
}

#[cfg(test)]
#[test]
fn remembered_dialog_directory_uses_only_existing_paths() {
    let d=tempfile::tempdir().unwrap();
    let home=d.path().join("home");fs::create_dir(&home).unwrap();
    let a=d.path().join("original");fs::create_dir(&a).unwrap();
    let f=a.join("track.flac");fs::write(&f,b"fixture").unwrap();
    let missing=d.path().join("missing").to_string_lossy().into_owned();
    assert_eq!(dialog_directory(&[],&home),home);
    assert_eq!(dialog_directory(&[missing.clone()],&home),home);
    assert_eq!(dialog_directory(&[missing,f.to_string_lossy().into_owned()],&home),a);
    assert_eq!(dialog_directory(&[a.to_string_lossy().into_owned()],&home),a);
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
async fn scan_tool(request: Request) -> Result<operations::Preview, String> {
    tauri::async_runtime::spawn_blocking(move || operations::preview_scan(&request))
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
fn audio_preview(request: Request) -> Result<String, String> { operations::audio_preview(&request) }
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

// Only exports the embedded original script, without changing its encoding or line endings.
#[tauri::command]
fn save_original_bat(path: String, bytes: Vec<u8>) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.is_absolute()
        || !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("bat"))
        || bytes.len() > 4_000_000
    {
        return Err("Некорректный путь или размер файла".into());
    }
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|e| format!("Выберите новое имя файла: {e}"))?;
    f.write_all(&bytes).map_err(|e| e.to_string())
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
async fn mux_plan(request: mux::Request, source_info: Option<std::collections::HashMap<String, mux::Info>>) -> Result<Vec<mux::Job>, String> {
    tauri::async_runtime::spawn_blocking(move || mux::preview(&request, &source_info.unwrap_or_default()))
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
        mux::validate_request(&request)?;
        let mut unique = HashSet::new();
        let indices: Vec<_> = selected.iter().map(|id| {
            if !unique.insert(id) { return Err("Очередь содержит повторное задание".to_string()); }
            request.videos.iter().position(|v| &v.path == id).ok_or_else(|| "Очередь изменилась".to_string())
        }).collect::<Result<_,_>>()?;
        if indices.is_empty() { return Err("Очередь изменилась".into()); }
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
        let total = indices.len();
        let mut abort = false;
        let mut output_names = HashSet::new();
        for (i, index) in indices.into_iter().enumerate() {
            let input_path = &request.videos[index].path;
            let event = |status: &str, message: String, done| {
                let _ = app.emit(
                    "mux-job",
                    JobEvent {
                        input: input_path.clone(),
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
            event("preparing", "Проверка дорожек задания".into(), i);
            let job_logger: engine::Log = Arc::new({
                let app = app.clone();
                let input = input_path.clone();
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
            let result = mux::build_job(&request, index, &settings, cancel).and_then(|job| {
                if !output_names.insert(job.output.to_lowercase()) { return Err(format!("Коллизия выходных имён: {}",job.output)); }
                if let Some(warning) = &job.warning { return Err(warning.clone()); }
                event("running", "Объединение".into(), i);
                mux::run(&job, &request, &settings, cancel, &job_logger, || event("finalizing", "Сохранение результата".into(), i))
            });
            match result {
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
#[derive(serde::Serialize)]
struct AudioAnalysisResponse {
    #[serde(flatten)]
    report: audio_sync::ResultReport,
    method: &'static str,
    spectral_attempted: bool,
    spectral_error: Option<String>,
}
#[tauri::command]
async fn audio_sync_analyze(app: AppHandle, state: State<'_, Arc<Runner>>, settings: Settings,
    reference: String, reference_stream: u32, target: String, target_stream: u32, method: Option<String>
) -> Result<AudioAnalysisResponse, String> {
    let method = method.unwrap_or_else(|| "auto".into());
    if !matches!(method.as_str(), "auto" | "standard" | "spectral") {
        return Err("Неизвестный метод анализа.".into());
    }
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        static STANDARD: audio_sync_cache::SessionCache<audio_sync::ResultReport> = audio_sync_cache::SessionCache::new();
        static SPEED: audio_sync_cache::SessionCache<Option<audio_sync::ResultReport>> = audio_sync_cache::SessionCache::new();
        static SPECTRAL: audio_sync_cache::SessionCache<audio_sync::ResultReport> = audio_sync_cache::SessionCache::new();
        let progress = |percent: u8, stage: &str| {
            let _ = app.emit("audio-sync-progress", serde_json::json!({"percent":percent,"stage":stage}));
        };
        let standard_progress = |percent, stage: &str| progress(if method=="auto" {percent / 2} else {percent}, stage);
        let cancel = guard.cancellation();
        let mut baseline = None;
        if method != "spectral" {
            let (mut report, cached) = STANDARD.analyze(
                &settings.tools.ffmpeg, &reference, reference_stream, &target, target_stream,
                cancel, &standard_progress, || audio_sync::run(&settings.tools.ffmpeg, &reference, reference_stream,
                    &target, target_stream, cancel, &standard_progress))?;
            report.cached = cached;
            if method == "standard" || audio_sync::spectral::confirmed(&report) {
                progress(100, "Анализ завершён");
                return Ok(AudioAnalysisResponse {report, method:"standard", spectral_attempted:false, spectral_error:None});
            }
            baseline = Some(report);
        }
        let speed_with = |r:&audio_sync::ResultReport,start:u8,span:u8| {
            let p=|percent:u8,stage:&str|progress(start+((percent as u16*span as u16)/100) as u8,stage);
            SPEED.analyze(&settings.tools.ffmpeg,&reference,reference_stream,&target,target_stream,cancel,&p,
                || audio_sync::verify_speed(&settings.tools.ffmpeg,&reference,reference_stream,&target,target_stream,r,cancel,&p))
        };
        if let Some(r)=baseline.as_ref() {
            if let Ok((Some(mut report),cached))=speed_with(r,50,25) {
                report.cached=cached; progress(100,"Анализ завершён");
                return Ok(AudioAnalysisResponse{report,method:"spectral",spectral_attempted:true,spectral_error:None});
            }
        }
        let spectral_with = |guide, lengths, start:u8, span:u8| {
            let spectral_progress=|percent:u8,stage:&str|progress(start+((percent as u16*span as u16)/100) as u8,stage);
            SPECTRAL.analyze_guided(
            &settings.tools.ffmpeg, &reference, reference_stream, &target, target_stream, guide, lengths,
            cancel, &spectral_progress, || audio_sync::spectral::run_guided(&settings.tools.ffmpeg, &reference, reference_stream,
                &target, target_stream, guide, lengths, cancel, &spectral_progress))};
        let guide = baseline.as_ref().map(audio_sync::spectral::guide).unwrap_or(0);
        let lengths = baseline.as_ref().map(audio_sync::spectral::lengths);
        let mut spectral = spectral_with(guide,lengths,if method=="auto"{75}else{0},if method=="auto"{25}else{50});
        // Explicit spectral analysis first searches independently near zero.
        // If inconclusive, discover a distributed coarse guide without lowering
        // the spectral acceptance thresholds. Reuse an existing standard report.
        if method=="spectral" && spectral.as_ref().is_ok_and(|(r,_)| !audio_sync::spectral::confirmed(r)) {
            let standard = STANDARD.analyze(&settings.tools.ffmpeg,&reference,reference_stream,&target,target_stream,
                cancel, |p,_|progress(50+p/4,"Поиск общего сдвига"), || audio_sync::run(&settings.tools.ffmpeg,&reference,reference_stream,&target,target_stream,cancel,|p,_|progress(50+p/4,"Поиск общего сдвига")));
            if let Ok((r,_))=standard {
                if let Ok((Some(mut report),cached))=speed_with(&r,75,25) {
                    report.cached=cached; progress(100,"Анализ завершён");
                    return Ok(AudioAnalysisResponse{report,method:"spectral",spectral_attempted:true,spectral_error:None});
                }
                let g=audio_sync::spectral::guide(&r);
                if g!=0 {
                    let guided=spectral_with(g,Some(audio_sync::spectral::lengths(&r)),75,25);
                    if guided.as_ref().is_ok_and(|(r,_)|audio_sync::spectral::informative(r)){spectral=guided;}
                }
            }
        }
        if cancel.load(std::sync::atomic::Ordering::Relaxed) { return Err("Отменено".into()); }
        match spectral {
            Ok((mut report, cached)) if baseline.is_none() || audio_sync::spectral::informative(&report) => {
                report.cached = cached;
                progress(100, "Анализ завершён");
                Ok(AudioAnalysisResponse {report, method:"spectral", spectral_attempted:true, spectral_error:None})
            }
            Ok(_) => {
                progress(100, "Спектральная проверка не подтвердила задержку");
                Ok(AudioAnalysisResponse {report:baseline.ok_or("Нет результата анализа.")?, method:"standard", spectral_attempted:true, spectral_error:None})
            }
            Err(e) if baseline.is_some() && !cancel.load(std::sync::atomic::Ordering::Relaxed) => {
                progress(100, "Спектральная проверка не подтвердила задержку");
                Ok(AudioAnalysisResponse {report:baseline.ok_or("Нет результата анализа.")?, method:"standard", spectral_attempted:true, spectral_error:Some(e)})
            }
            Err(e) => Err(e),
        }
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn subtitle_sync_shift(path: String, delay: i64, state: State<'_, Arc<Runner>>) -> Result<subtitle_sync::ShiftResult, String> {
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        subtitle_sync::shift(&path, delay)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn chapter_sync_shift(path: String, delay: i64, state: State<'_, Arc<Runner>>) -> Result<chapter_sync::ShiftResult, String> {
    let guard = state.inner().try_start()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        chapter_sync::shift(&path, delay)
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
            subtitle_sync_shift,
            chapter_sync_shift,
            audio_sync_streams,
            audio_sync_analyze,
            load_settings,
            save_settings,
            check_tools,
            tool_versions,
            open_tool_update,
            open_project_repository,
            dialog_start_directory,
            is_existing_directory,
            scan_folders,
            run_tasks,
            cancel_tasks,
            scan_tool,
            encode_preview,
            audio_preview,
            test_encode,
            run_tool,
            inspect_tracks,
            read_delay_file,
            open_tool_guide,
            save_reference,
            save_original_bat,
            mux_list,
            mux_inspect,
            mux_plan,
            mux_pause,
            mux_run
        ])
        .run(tauri::generate_context!())
        .expect("DUB Workbench failed");
}
