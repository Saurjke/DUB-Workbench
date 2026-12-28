//! Remember the main window independently from tool preferences.
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, sync::Mutex};
use tauri::{Manager, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow, WindowEvent};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Bounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale: f64,
    frame_width: u32,
    frame_height: u32,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Saved {
    normal: Bounds,
    maximized: bool,
}
#[derive(Clone, Copy, Debug)]
struct Area {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale: f64,
}
fn valid(b: Bounds) -> bool {
    b.width > 0
        && b.height > 0
        && b.width < 32768
        && b.height < 32768
        && b.scale.is_finite()
        && (0.5..=8.0).contains(&b.scale)
}
fn intersection(b: Bounds, a: Area) -> i64 {
    let w = (i64::from(b.x) + i64::from(b.width) + i64::from(b.frame_width))
        .min(i64::from(a.x) + i64::from(a.width))
        - i64::from(b.x.max(a.x));
    let h = (i64::from(b.y) + i64::from(b.height) + i64::from(b.frame_height))
        .min(i64::from(a.y) + i64::from(a.height))
        - i64::from(b.y.max(a.y));
    w.max(0) * h.max(0)
}
fn fit(b: Bounds, a: Area, center: bool) -> Bounds {
    let ratio = a.scale / b.scale;
    let fw = (b.frame_width as f64 * ratio).round().max(0.) as u32;
    let fh = (b.frame_height as f64 * ratio).round().max(0.) as u32;
    let w = ((b.width as f64 * ratio).round() as u32)
        .max((930. * a.scale).round() as u32)
        .min(a.width.saturating_sub(fw).max(1));
    let h = ((b.height as f64 * ratio).round() as u32)
        .max((620. * a.scale).round() as u32)
        .min(a.height.saturating_sub(fh).max(1));
    let left = i64::from(a.x);
    let top = i64::from(a.y);
    let dx = i64::from(a.width.saturating_sub(w.saturating_add(fw)));
    let dy = i64::from(a.height.saturating_sub(h.saturating_add(fh)));
    Bounds {
        x: if center {
            left + dx / 2
        } else {
            i64::from(b.x).clamp(left, left + dx)
        } as i32,
        y: if center {
            top + dy / 2
        } else {
            i64::from(b.y).clamp(top, top + dy)
        } as i32,
        width: w,
        height: h,
        scale: a.scale,
        frame_width: fw,
        frame_height: fh,
    }
}
fn area(m: &tauri::Monitor) -> Area {
    let r = m.work_area();
    Area {
        x: r.position.x,
        y: r.position.y,
        width: r.size.width,
        height: r.size.height,
        scale: m.scale_factor(),
    }
}
fn current<R: Runtime>(w: &WebviewWindow<R>) -> Option<Bounds> {
    let p = w.outer_position().ok()?;
    let i = w.inner_size().ok()?;
    let o = w.outer_size().ok()?;
    let b = Bounds {
        x: p.x,
        y: p.y,
        width: i.width,
        height: i.height,
        scale: w.scale_factor().ok()?,
        frame_width: o.width.saturating_sub(i.width),
        frame_height: o.height.saturating_sub(i.height),
    };
    valid(b).then_some(b)
}
fn read(path: &Path) -> Option<Saved> {
    let s: Saved = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    valid(s.normal).then_some(s)
}
fn save(path: &Path, s: Saved) -> Result<(), Box<dyn std::error::Error>> {
    let parent = path.parent().ok_or("missing config directory")?;
    fs::create_dir_all(parent)?;
    let tmp = tempfile::NamedTempFile::new_in(parent)?;
    fs::write(tmp.path(), serde_json::to_vec_pretty(&s)?)?;
    tmp.persist(path)?;
    Ok(())
}
fn capture<R: Runtime>(w: &WebviewWindow<R>, state: &mut Option<Saved>) {
    if w.is_minimized().unwrap_or(true) {
        return;
    }
    if w.is_maximized().unwrap_or(false) {
        if let Some(s) = state {
            s.maximized = true;
        }
    } else if let Some(b) = current(w) {
        *state = Some(Saved {
            normal: b,
            maximized: false,
        });
    }
}
pub(crate) fn install<R: Runtime>(app: &tauri::App<R>) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    let path = app
        .path()
        .app_config_dir()
        .ok()
        .map(|p| p.join("window-state.json"));
    let stored = path.as_deref().and_then(read);
    let mut state = stored;
    if let Some(saved) = stored {
        let monitors = w.available_monitors().unwrap_or_default();
        let best = monitors
            .iter()
            .map(area)
            .filter(|a| intersection(saved.normal, *a) > 0)
            .max_by_key(|a| intersection(saved.normal, *a));
        let chosen = best.or_else(|| w.primary_monitor().ok().flatten().as_ref().map(area));
        if let Some(a) = chosen {
            let b = fit(saved.normal, a, best.is_none());
            let _ = w.set_position(PhysicalPosition::new(b.x, b.y));
            let _ = w.set_size(PhysicalSize::new(b.width, b.height));
            state = Some(Saved {
                normal: b,
                maximized: saved.maximized,
            });
        }
    }
    if state.is_none() {
        capture(&w, &mut state);
    }
    if stored.is_some_and(|s| s.maximized) {
        let _ = w.maximize();
    }
    if let Some(path) = path {
        let watched = w.clone();
        let state = Mutex::new(state);
        w.on_window_event(move |event| {
            if matches!(
                event,
                WindowEvent::Moved(_)
                    | WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::CloseRequested { .. }
            ) {
                if let Ok(mut state) = state.lock() {
                    capture(&watched, &mut state);
                    if matches!(event, WindowEvent::CloseRequested { .. }) {
                        if let Some(s) = *state {
                            let _ = save(&path, s);
                        }
                    }
                }
            }
        });
    }
    let _ = w.show();
}
#[cfg(test)]
mod tests {
    use super::*;
    fn b() -> Bounds {
        Bounds {
            x: 160,
            y: 120,
            width: 1120,
            height: 740,
            scale: 1.,
            frame_width: 16,
            frame_height: 40,
        }
    }
    fn a() -> Area {
        Area {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
            scale: 1.,
        }
    }
    #[test]
    fn preserves_normal_geometry() {
        let x = fit(b(), a(), false);
        assert_eq!((x.x, x.y, x.width, x.height), (160, 120, 1120, 740));
    }
    #[test]
    fn offscreen_centered() {
        let x = fit(Bounds { x: 4000, ..b() }, a(), true);
        assert_eq!(x.x, 392);
    }
    #[test]
    fn fits_smaller_screen() {
        let x = fit(
            b(),
            Area {
                width: 1280,
                height: 720,
                ..a()
            },
            false,
        );
        assert_eq!(x.height, 680);
        assert_eq!(x.y, 0);
    }
    #[test]
    fn second_monitor() {
        let x = fit(Bounds { x: -1800, ..b() }, Area { x: -1920, ..a() }, false);
        assert_eq!(x.x, -1800);
    }
    #[test]
    fn dpi_adjust() {
        let x = fit(
            b(),
            Area {
                width: 2560,
                height: 1600,
                scale: 1.25,
                ..a()
            },
            false,
        );
        assert_eq!(x.width, 1400);
    }
    #[test]
    fn state_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("window-state.json");
        save(
            &p,
            Saved {
                normal: b(),
                maximized: true,
            },
        )
        .unwrap();
        assert!(read(&p).unwrap().maximized);
        fs::write(&p, "bad").unwrap();
        assert!(read(&p).is_none());
    }
}
