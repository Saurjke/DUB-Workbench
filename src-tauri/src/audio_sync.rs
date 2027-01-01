//! Offline alignment of two decoded audio tracks. Positive correction delays the target.
use crate::engine;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufReader, Read},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

const RATE: usize = 8_000;
const LIMIT_MS: usize = 6 * 60 * 60 * 1000;
const COARSE_MS: usize = 40;
const RATIOS: &[(f64, &str)] = &[
    (1.0, ""),
    (24000.0 / 1001.0 / 25.0, "25 → 23.976"),
    (25.0 / (24000.0 / 1001.0), "23.976 → 25"),
    (24.0 / 25.0, "25 → 24"),
    (25.0 / 24.0, "24 → 25"),
    (1000.0 / 1001.0, "24 → 23.976"),
    (1001.0 / 1000.0, "23.976 → 24"),
];

#[derive(Debug, Serialize)]
pub(crate) struct AudioStream {
    index: u32,
    label: String,
}

pub(crate) fn streams(ffmpeg: &str, path: &str) -> Result<Vec<AudioStream>, String> {
    let path = Path::new(path);
    if !path.is_absolute() || !path.is_file() {
        return Err("Выберите существующий файл.".into());
    }
    let out = engine::cmd(ffmpeg, path.parent().ok_or("Некорректный путь.")?)?
        .args(["-hide_banner", "-nostdin", "-i"])
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;
    // FFmpeg deliberately returns nonzero when no output is specified.
    let log = crate::tool_output::decode(&out.stderr);
    let re =
        Regex::new(r"(?m)^\s*Stream #0:(\d+)(?:\[[^\]]+\])?(?:\([^\r\n]*?\))?: Audio: ([^\r\n]+)")
            .map_err(|e| e.to_string())?;
    let result: Vec<_> = re
        .captures_iter(&log)
        .filter_map(|m| {
            let index = m.get(1)?.as_str().parse().ok()?;
            let codec = m.get(2)?.as_str().trim();
            let header = m.get(0)?.as_str().trim();
            let language = header
                .split_once('(')
                .and_then(|(_, s)| s.split_once(')'))
                .map(|(s, _)| s);
            // FFmpeg global stream indices are not the same as mkvmerge track IDs.
            let label = format!(
                "#{} · {}{}",
                index,
                language.map(|s| format!("{s} · ")).unwrap_or_default(),
                codec
            );
            Some(AudioStream { index, label })
        })
        .collect();
    if result.is_empty() {
        return Err(format!(
            "Аудиодорожки не найдены.\n{}",
            log.chars().take(2500).collect::<String>()
        ));
    }
    Ok(result)
}

#[derive(Debug)]
struct Envelope {
    fine: Vec<i16>,
    coarse: Vec<f32>,
}
impl Envelope {
    fn new(fine: Vec<i16>) -> Self {
        let coarse = fine
            .chunks_exact(COARSE_MS)
            .map(|w| w.iter().map(|&x| x as f32).sum::<f32>() / w.len() as f32)
            .collect();
        Self { fine, coarse }
    }
}

// One compact logarithmic RMS per millisecond; never retain full PCM.
// Decoder reads stream in a worker while the caller can cancel/kill FFmpeg.
fn decode(ffmpeg: &str, path: &str, stream: u32, cancel: &AtomicBool) -> Result<Envelope, String> {
    decode_feature(ffmpeg, path, stream, cancel, false)
}
fn decode_feature(
    ffmpeg: &str,
    path: &str,
    stream: u32,
    cancel: &AtomicBool,
    side: bool,
) -> Result<Envelope, String> {
    let p = Path::new(path);
    if !p.is_file() || !p.is_absolute() {
        return Err("Выберите существующий файл.".into());
    }
    let mut command = engine::cmd(ffmpeg, p.parent().ok_or("Некорректный путь.")?)?;
    let mut child = command
        .args(["-hide_banner", "-nostdin", "-v", "error", "-i"])
        .arg(p)
        .args([
            "-map",
            &format!("0:{stream}"),
            "-vn",
            "-sn",
            "-dn",
            "-af",
            if side {
                "aformat=channel_layouts=stereo,pan=mono|c0=0.5*c0-0.5*c1"
            } else {
                "anull"
            },
            "-ac",
            "1",
            "-ar",
            "8000",
            "-f",
            "s16le",
            "pipe:1",
        ])
        .spawn()
        .map_err(|e| format!("FFmpeg: {e}"))?;
    let stdout = child.stdout.take().ok_or("Нет потока FFmpeg.")?;
    let stderr = child.stderr.take().ok_or("Нет журнала FFmpeg.")?;
    let errors = thread::spawn(move || {
        let mut reader = BufReader::new(stderr);
        let mut log = Vec::new();
        let mut buf = [0; 4096];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            if log.len() < 8192 {
                log.extend_from_slice(&buf[..n]);
            }
        }
        crate::tool_output::decode(&log).into_owned()
    });
    let worker = thread::spawn(move || -> Result<Vec<i16>, String> {
        let mut reader = BufReader::with_capacity(64 * 1024, stdout);
        let mut block = [0u8; 2 * RATE / 1000];
        let mut result = Vec::new();
        loop {
            match reader.read_exact(&mut block) {
                Ok(()) => {
                    let power = block
                        .chunks_exact(2)
                        .map(|b| {
                            let s = i16::from_le_bytes([b[0], b[1]]) as f64 / 32768.0;
                            s * s
                        })
                        .sum::<f64>()
                        / (RATE / 1000) as f64;
                    result.push((1000.0 * (1.0 + 100.0 * power.sqrt()).ln()).round() as i16);
                    if result.len() > LIMIT_MS {
                        return Err("Поддерживаются дорожки длительностью до 6 часов.".into());
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(result)
    });
    let status = engine::wait(&mut [&mut child], cancel);
    let data = worker.join().map_err(|_| "Ошибка чтения аудио.")?;
    let error = errors.join().unwrap_or_default();
    let data = data?;
    let statuses = status.map_err(|e| {
        if error.trim().is_empty() {
            e
        } else {
            format!("{e}: {error}")
        }
    })?;
    if !statuses[0].success() {
        return Err(format!("FFmpeg не смог декодировать дорожку: {error}"));
    }
    if data.len() < 3000 {
        return Err("Для сравнения нужно не менее 3 секунд аудио.".into());
    }
    Ok(Envelope::new(data))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Point {
    time_ms: i64,
    delay_ms: i64,
    score: f64,
    fine: bool,
    accepted: bool,
    outlier: bool,
    waveform: bool,
    previous_delay_ms: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct ResultReport {
    #[serde(default)]
    pub(crate) cached: bool,
    status: String,
    delay_ms: Option<i64>,
    provisional_delay_ms: Option<i64>,
    stereo_recovery: bool,
    before_delay_ms: Option<i64>,
    tempo: Option<f64>,
    fps: Option<String>,
    score: f64,
    precision_ms: Option<u32>,
    spread_ms: Option<i64>,
    linearity: Option<f64>,
    reference_ms: usize,
    target_ms: usize,
    points: Vec<Point>,
}
fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("Отменено".into())
    } else {
        Ok(())
    }
}

fn med(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 0 {
        (v[n / 2 - 1] + v[n / 2]) * 0.5
    } else {
        v[n / 2]
    }
}

// Pearson correlation over full windows. Mean-centered template, rolling target
// energy. Search is on coarse features; no circular wrap or lag sign ambiguity.
// The runner-up outside the same peak rejects repeating/ambiguous material.
fn best_match<F: Fn(usize) -> f32>(
    template: &[f32],
    at: F,
    lo: usize,
    hi: usize,
    exclusion: usize,
) -> Option<(usize, f64, f64)> {
    if template.len() < 8 || hi < lo {
        return None;
    }
    let n = template.len();
    let mean = template.iter().map(|&x| x as f64).sum::<f64>() / n as f64;
    let centered: Vec<f32> = template.iter().map(|&x| x - mean as f32).collect();
    let norm = centered.iter().map(|x| x * x).sum::<f32>() as f64;
    if norm < n as f64 * 4.0 {
        return None;
    }
    let mut sum = (lo..lo + n).map(|i| at(i) as f64).sum::<f64>();
    let mut sq = (lo..lo + n)
        .map(|i| {
            let v = at(i) as f64;
            v * v
        })
        .sum::<f64>();
    let mut scores = Vec::with_capacity(hi - lo + 1);
    let mut best = (lo, -1.0);
    for j in lo..=hi {
        let var = (sq - sum * sum / n as f64).max(0.0);
        let s = if var < n as f64 * 4.0 {
            -1.0
        } else {
            let dot = centered
                .iter()
                .enumerate()
                .fold(0.0f32, |a, (i, v)| a + *v * at(j + i));
            (dot as f64 / (norm * var).sqrt()).clamp(-1.0, 1.0)
        };
        scores.push(s);
        if s > best.1 {
            best = (j, s);
        }
        if j < hi {
            let a = at(j) as f64;
            let b = at(j + n) as f64;
            sum += b - a;
            sq += b * b - a * a;
        }
    }
    let second = scores
        .iter()
        .enumerate()
        .filter(|(i, _)| (lo + *i).abs_diff(best.0) > exclusion)
        .map(|(_, x)| *x)
        .fold(-1.0, f64::max);
    Some((best.0, best.1, best.1 - second))
}

fn warped<F: Fn(usize) -> f32>(at: F, start: usize, len: usize, ratio: f64) -> Vec<f32> {
    // Correspondence target time = ratio * reference time + offset.
    let count = ((len - 1) as f64 * ratio).floor() as usize + 1;
    (0..count)
        .map(|i| {
            let x = (i as f64 / ratio).min((len - 1) as f64);
            let k = x.floor() as usize;
            let f = (x - k as f64) as f32;
            at(start + k) * (1.0 - f) + at(start + (k + 1).min(len - 1)) * f
        })
        .collect()
}
fn point(
    a: &Envelope,
    b: &Envelope,
    start: usize,
    len: usize,
    ratio: f64,
    margin: usize,
) -> Option<Point> {
    point_with_hint(a, b, start, len, ratio, margin, None)
}
fn point_with_hint(
    a: &Envelope,
    b: &Envelope,
    start: usize,
    len: usize,
    ratio: f64,
    margin: usize,
    hint: Option<i64>,
) -> Option<Point> {
    let template = warped(|i| a.coarse[i], start, len, ratio);
    let max = b.coarse.len().checked_sub(template.len())?;
    let predicted = ((start as f64 * ratio).round() as i64 - hint.unwrap_or(0) / COARSE_MS as i64)
        .max(0) as usize;
    let lo = predicted.saturating_sub(margin).min(max);
    let hi = predicted.saturating_add(margin).min(max);
    let (pos, score, gap) = best_match(&template, |i| b.coarse[i], lo, hi, 12)?;
    let center = start * COARSE_MS + len * COARSE_MS / 2;
    let target_center = pos as f64 * COARSE_MS as f64 + (center - start * COARSE_MS) as f64 * ratio;
    let delay = (center as f64 - target_center).round() as i64;
    let mut p = Point {
        time_ms: center as i64,
        delay_ms: delay,
        score,
        fine: false,
        accepted: score >= 0.26 && gap >= 0.035,
        outlier: false,
        waveform: false,
        previous_delay_ms: None,
    };
    if !p.accepted {
        return Some(p);
    }
    // Refine independently at several overlapping windows, using both the
    // raw 1 ms envelope and a locally smoothed envelope. Only agreeably
    // located peaks can override the coarse result.
    let mut candidates: Vec<(i64, f64, f64)> = Vec::new();
    for (width, shift, smooth) in [
        (1800usize, 0i64, false),
        (3200, -800, true),
        (3200, 800, true),
    ] {
        let fine_len = width.min(a.fine.len());
        let fstart = (center as i64 + shift - fine_len as i64 / 2)
            .clamp(0, (a.fine.len() - fine_len) as i64) as usize;
        let feature = |data: &[i16], i: usize| -> f32 {
            if !smooth {
                return data[i] as f32;
            }
            let start = i.saturating_sub(2);
            let end = (i + 2).min(data.len() - 1);
            data[start..=end].iter().map(|&v| v as f32).sum::<f32>() / (end - start + 1) as f32
        };
        let temp = warped(|i| feature(&a.fine, i), fstart, fine_len, ratio);
        if let Some(max) = b.fine.len().checked_sub(temp.len()) {
            let expected = (target_center + (fstart as f64 - center as f64) * ratio).round() as i64;
            let lo = (expected - 120).clamp(0, max as i64) as usize;
            let hi = (expected + 120).clamp(0, max as i64) as usize;
            // Precompute target slice once rather than smoothing each sample for each lag.
            let local: Vec<f32> = (lo..hi + temp.len()).map(|i| feature(&b.fine, i)).collect();
            if let Some((pos, score, gap)) = best_match(&temp, |i| local[i], 0, hi - lo, 12) {
                if score >= 0.30 && gap >= 0.012 {
                    let t = (lo + pos) as f64 + (center as f64 - fstart as f64) * ratio;
                    candidates.push(((center as f64 - t).round() as i64, score, gap));
                }
            }
        }
    }
    let mut best: Vec<f64> = Vec::new();
    for &(d, _, _) in &candidates {
        let group: Vec<_> = candidates
            .iter()
            .filter(|(v, _, _)| v.abs_diff(d) <= 5)
            .map(|(v, _, _)| *v as f64)
            .collect();
        if group.len() > best.len() {
            best = group;
        }
    }
    if best.len() >= 2 {
        p.delay_ms = med(best).round() as i64;
        p.fine = true;
    } else if let Some(&(d, _score, _gap)) = candidates
        .iter()
        .find(|(_, score, gap)| *score >= 0.65 && *gap >= 0.04)
    {
        p.delay_ms = d;
        p.fine = true;
    }
    Some(p)
}

fn measure(
    a: &Envelope,
    b: &Envelope,
    ratio: f64,
    margin: usize,
    window: usize,
    cancel: &AtomicBool,
) -> Result<Vec<Point>, String> {
    let overlap = a.coarse.len().min((b.coarse.len() as f64 / ratio) as usize);
    let len = window.min(overlap / 3).max(25); // shorter windows can discover unknown drift
    if overlap < len {
        return Ok(Vec::new());
    }
    let count = if overlap < 250 {
        3
    } else if overlap < 750 {
        5
    } else if overlap < 6000 {
        9
    } else if overlap < 90_000 {
        13
    } else {
        15
    };
    let mut out = Vec::new();
    for i in 0..count {
        cancelled(cancel)?;
        let start = (overlap - len) * ((count - 1) + 18 * i) / (20 * (count - 1));
        if let Some(p) = point(a, b, start, len, ratio, margin) {
            out.push(p);
        }
    }
    validate_distant_matches(a,b,&mut out,ratio,cancel)?;
    Ok(out)
}

// Broad energy searches can align unrelated scenes with similar dynamics.
// Require independent time-local evidence before an isolated, distant peak
// can contradict the distributed refined anchors. Preserve unverified peaks
// as diagnostics, not accepted measurements.
fn validate_distant_matches(
    a: &Envelope, b: &Envelope, points: &mut [Point], ratio: f64,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let residual = |p: &Point| p.delay_ms as f64 - (1.0-ratio)*p.time_ms as f64;
    let fine: Vec<_> = points.iter().filter(|p| p.accepted && p.fine).collect();
    if fine.len() < 3 { return Ok(()); }
    let seed = fine.iter().max_by_key(|p| fine.iter().filter(|q|
        (residual(p)-residual(q)).abs() <= 65.).count()).unwrap();
    let anchors: Vec<_> = fine.iter().filter(|p| (residual(p)-residual(seed)).abs()<=65.).collect();
    if anchors.len()<3 || anchors.len()*2<fine.len()
        || anchors.last().unwrap().time_ms-anchors.first().unwrap().time_ms < a.fine.len() as i64*2/5 {
        return Ok(());
    }
    let offset = med(anchors.iter().map(|p|residual(p)).collect());
    for p in points.iter_mut() {
        cancelled(cancel)?;
        let expected = ((1.-ratio)*p.time_ms as f64+offset).round() as i64;
        if !p.accepted || p.fine || p.delay_ms.abs_diff(expected)<=2000 { continue; }
        let distant = p.delay_ms;
        // Two separate windows around the suspect position must independently
        // corroborate a distant alignment. Check its own hypothesis, too.
        let check = |hint: i64, shift: i64| -> Option<Point> {
            let time = p.time_ms+shift;
            let width=60usize;
            if time<1200 || time+1200>a.fine.len() as i64 { return None; }
            let start=(time as usize/COARSE_MS).saturating_sub(width/2);
            let actual_hint=(hint as f64-(1.-ratio)*p.time_ms as f64).round() as i64;
            point_with_hint(a,b,start,width,ratio,15,Some(actual_hint)).filter(|q|q.accepted&&q.fine&&q.score>=0.60
                && (residual(q)-(hint as f64-(1.-ratio)*p.time_ms as f64)).abs()<=65.)
        };
        if check(distant,-3500).is_some() && check(distant,3500).is_some() { continue; }
        // Keep the original value visible as a rejected candidate, but use
        // the refined local measurement if backed by a separate nearby window.
        if let Some(mut q)=check(expected,0) {
            if check(expected,-3500).is_some() || check(expected,3500).is_some() {
                q.time_ms=p.time_ms;
                q.previous_delay_ms=Some(distant);
                *p=q;
                continue;
            }
        }
        p.accepted=false;
        p.outlier=true;
    }
    Ok(())
}

#[derive(Debug)]
struct Fit {
    ratio: f64,
    offset: f64,
    inliers: usize,
    span: f64,
    error: f64,
    confidence: f64,
    mask: Vec<bool>,
}

fn fit(points: &[Point], expected: f64, len: usize, discover: bool) -> Option<Fit> {
    let valid: Vec<_> = points.iter().filter(|p| p.accepted).collect();
    if valid.len() < 3 {
        return None;
    }
    // Robust fixed-ratio consensus; then refine using local regression.
    let mut models = vec![expected];
    for (i, p) in valid.iter().enumerate() {
        for q in &valid[i + 1..] {
            let dx = (q.time_ms - p.time_ms) as f64;
            if dx >= 2000.0 {
                let r = 1.0 - (q.delay_ms - p.delay_ms) as f64 / dx;
                if (discover || (r - expected).abs() < 0.003) && (0.85..=1.15).contains(&r) {
                    models.push(r);
                }
            }
        }
    }
    let mean_x = valid.iter().map(|p| p.time_ms as f64).sum::<f64>() / valid.len() as f64;
    let mean_y = valid.iter().map(|p| p.delay_ms as f64).sum::<f64>() / valid.len() as f64;
    let xx = valid
        .iter()
        .map(|p| (p.time_ms as f64 - mean_x).powi(2))
        .sum::<f64>();
    if xx > 0.0 {
        let xy = valid
            .iter()
            .map(|p| (p.time_ms as f64 - mean_x) * (p.delay_ms as f64 - mean_y))
            .sum::<f64>();
        let r = 1.0 - xy / xx;
        if (discover || (r - expected).abs() < 0.003) && (0.85..=1.15).contains(&r) {
            models.push(r);
        }
    }
    let mut best: Option<Fit> = None;
    for ratio in models {
        let offsets: Vec<_> = valid
            .iter()
            .map(|p| (1.0 - ratio) * p.time_ms as f64 - p.delay_ms as f64)
            .collect();
        for &seed in &offsets {
            let group: Vec<_> = offsets
                .iter()
                .copied()
                .filter(|x| (*x - seed).abs() <= 65.0)
                .collect();
            if group.len() < 3 {
                continue;
            }
            let offset = med(group);
            let mask: Vec<_> = points
                .iter()
                .map(|p| {
                    p.accepted
                        && ((1.0 - ratio) * p.time_ms as f64 - p.delay_ms as f64 - offset).abs()
                            <= 65.0
                })
                .collect();
            let members: Vec<_> = points
                .iter()
                .zip(&mask)
                .filter_map(|(p, m)| if *m { Some(p) } else { None })
                .collect();
            let span =
                (members.last()?.time_ms - members.first()?.time_ms) as f64 / len.max(1) as f64;
            let error = members
                .iter()
                .map(|p| ((1.0 - ratio) * p.time_ms as f64 - p.delay_ms as f64 - offset).abs())
                .fold(0., f64::max);
            let confidence = members.iter().map(|p| p.score).sum::<f64>() / members.len() as f64;
            let f = Fit {
                ratio,
                offset,
                inliers: members.len(),
                span,
                error,
                confidence,
                mask,
            };
            let quality =
                |f: &Fit| f.inliers as f64 + f.span * 0.4 + f.confidence * 0.2 - f.error / 500.0;
            if best.as_ref().is_none_or(|b| quality(&f) > quality(b)) {
                best = Some(f);
            }
        }
    }
    best
}
// R² is computed on measured delays, not on the much larger absolute timestamps.
fn linearity(points: &[Point], fit: &Fit) -> Option<f64> {
    let valid: Vec<_> = points.iter().filter(|p| p.accepted).collect();
    if valid.len() < 3 {
        return None;
    }
    let mean = valid.iter().map(|p| p.delay_ms as f64).sum::<f64>() / valid.len() as f64;
    let total = valid
        .iter()
        .map(|p| (p.delay_ms as f64 - mean).powi(2))
        .sum::<f64>();
    if total < 1.0 {
        return None;
    }
    let residual = valid
        .iter()
        .map(|p| ((1.0 - fit.ratio) * p.time_ms as f64 - fit.offset - p.delay_ms as f64).powi(2))
        .sum::<f64>();
    Some((1.0 - residual / total).clamp(0.0, 1.0))
}
// A rejected measurement is missing evidence, not a vote against the model.
// Keep the original 75% rule for weak/coarse data. Strong, well distributed
// measurements can confirm a model with a lower yield, but never override
// an accepted contradictory measurement.
fn complete_fit(points: &[Point], fit: &Fit, len: usize) -> bool {
    if fit.inliers < 3
        || fit.span < 0.42
        || points.iter().zip(&fit.mask).any(|(p, m)| p.accepted && !*m)
    {
        return false;
    }
    if fit.inliers * 4 >= points.len() * 3 {
        return true;
    }
    if fit.inliers < 5 || fit.inliers * 2 < points.len() || fit.span < 0.65 || fit.confidence < 0.65
    {
        return false;
    }
    let duration = len.max(1) as f64;
    let times: Vec<_> = points
        .iter()
        .zip(&fit.mask)
        .filter_map(|(p, m)| m.then_some(p.time_ms as f64 / duration))
        .collect();
    let fine: Vec<_> = points
        .iter()
        .zip(&fit.mask)
        .filter_map(|(p, m)| (*m && p.fine).then_some(p.time_ms as f64 / duration))
        .collect();
    let fine_span = fine.last().zip(fine.first()).map_or(0.0, |(a, b)| a - b);
    times.first().is_some_and(|t| *t <= 0.25)
        && times.last().is_some_and(|t| *t >= 0.75)
        && times.iter().any(|t| (0.25..=0.75).contains(t))
        && times.windows(2).all(|w| w[1] - w[0] <= 0.35)
        && fine.len() >= 3
        && fine.len() * 2 >= fit.inliers
        && fine_span >= 0.42
}

// Strong resolved fine measurements must not be flattened into a constant
// merely because their total drift is smaller than the coarse 60 ms threshold.
fn fine_trend(points: &[Point], len: usize) -> bool {
    let fine: Vec<_> = points.iter().filter(|p| p.accepted && p.fine).collect();
    if fine.len() < 4 {
        return false;
    }
    let span = (fine.last().unwrap().time_ms - fine[0].time_ms) as f64;
    if span < 0.42 * len as f64 {
        return false;
    }
    let n = fine.len() as f64;
    let mx = fine.iter().map(|p| p.time_ms as f64).sum::<f64>() / n;
    let my = fine.iter().map(|p| p.delay_ms as f64).sum::<f64>() / n;
    let xx = fine
        .iter()
        .map(|p| (p.time_ms as f64 - mx).powi(2))
        .sum::<f64>();
    let yy = fine
        .iter()
        .map(|p| (p.delay_ms as f64 - my).powi(2))
        .sum::<f64>();
    let xy = fine
        .iter()
        .map(|p| (p.time_ms as f64 - mx) * (p.delay_ms as f64 - my))
        .sum::<f64>();
    xx > 0.0 && yy > 0.0 && (xy / xx).abs() * span >= 12.0 && xy * xy / (xx * yy) >= 0.98
}

// Test a horizontal line directly, independently of the best sloped fit.
// Use median precise measurements where there is sufficient representative
// coverage. A fine point and a coarse point have different uncertainty.
fn constant_fit(points: &[Point], len: usize) -> Option<Fit> {
    let valid: Vec<_> = points.iter().filter(|p| p.accepted).collect();
    if valid.len() < 3 || fine_trend(points, len) {
        return None;
    }
    let fine: Vec<_> = valid.iter().copied().filter(|p| p.fine).collect();
    let fine_span = fine.last().zip(fine.first()).map_or(0.0, |(a, b)| {
        (a.time_ms - b.time_ms) as f64 / len.max(1) as f64
    });
    let center = if fine.len() >= 3 && fine.len() * 2 >= valid.len() && fine_span >= 0.42 {
        med(fine.iter().map(|p| p.delay_ms as f64).collect())
    } else {
        med(valid.iter().map(|p| p.delay_ms as f64).collect())
    };
    if valid
        .iter()
        .any(|p| (p.delay_ms as f64 - center).abs() > if p.fine { 20.0 } else { 65.0 })
    {
        return None;
    }
    let f = Fit {
        ratio: 1.0,
        offset: -center,
        inliers: valid.len(),
        span: (valid.last()?.time_ms - valid.first()?.time_ms) as f64 / len.max(1) as f64,
        error: valid
            .iter()
            .map(|p| (p.delay_ms as f64 - center).abs())
            .fold(0.0, f64::max),
        confidence: valid.iter().map(|p| p.score).sum::<f64>() / valid.len() as f64,
        mask: points.iter().map(|p| p.accepted).collect(),
    };
    complete_fit(points, &f, len).then_some(f)
}
// A single coarse false match must not veto an otherwise representative fit.
// Never discard a refined disagreement or a group of conflicting observations.
fn isolated_coarse_candidate(points: &[Point], len: usize) -> Option<(usize, Fit)> {
    let count = points.iter().filter(|p| p.accepted).count();
    if count < 7 {
        return None;
    }
    for (i, p) in points.iter().enumerate() {
        if !p.accepted || p.fine {
            continue;
        }
        if !points[..i].iter().any(|q| q.accepted && q.fine)
            || !points[i + 1..].iter().any(|q| q.accepted && q.fine)
        {
            continue;
        }
        let mut clean = points.to_vec();
        clean[i].accepted = false;
        if let Some(f) = constant_fit(&clean, len) {
            if f.span >= 0.65
                && f.confidence >= 0.65
                && f.inliers * 5 >= count * 4
                && clean.iter().filter(|q| q.accepted && q.fine).count() >= 4
                && (p.delay_ms as f64 + f.offset).abs() > 250.0
            {
                return Some((i, f));
            }
        }
    }
    None
}

// Recheck short windows on both sides, including inside the original
// six-second window. Broad search avoids forcing the dominant alignment.
fn check_isolated(
    a: &Envelope,
    b: &Envelope,
    point_ms: i64,
    center: f64,
    margin: usize,
    cancel: &AtomicBool,
) -> Result<bool, String> {
    let width = 60usize;
    if a.coarse.len() < width {
        return Ok(false);
    }
    let mut left = false;
    let mut right = false;
    let mut inner = false;
    let mut fine = false;
    let mut conflict = false;
    let mut count = 0;
    for offset in [-8000i64, -1400, 1400, 8000] {
        cancelled(cancel)?;
        let c = point_ms + offset;
        if c < 1200 || c + 1200 > a.fine.len() as i64 {
            continue;
        }
        let start = (c as usize / COARSE_MS).saturating_sub(width / 2);
        if let Some(p) = point(a, b, start, width, 1.0, margin) {
            if !p.accepted {
                continue;
            }
            if (p.delay_ms as f64 - center).abs() <= if p.fine { 20.0 } else { 65.0 } {
                left |= offset < 0;
                right |= offset > 0;
                inner |= offset.abs() < 2000;
                fine |= p.fine;
                count += 1;
            } else {
                conflict = true;
            }
        }
    }
    Ok(!conflict && left && right && inner && (fine || count >= 3))
}
fn confirmed(points: &[Point], fit: &Fit, len: usize) -> bool {
    fit.ratio != 1.0
        && complete_fit(points, fit, len)
        && ((fit.ratio - 1.0).abs() * len as f64 >= 60.0 || fine_trend(points, len))
        && linearity(points, fit).is_some_and(|r| r >= 0.98)
}
fn conflicting_measurements(points: &[Point]) -> bool {
    let accepted: Vec<_> = points.iter().filter(|p| p.accepted).collect();
    accepted.len() >= 3
        && accepted.iter().enumerate().any(|(i, p)| {
            accepted[i + 1..]
                .iter()
                .any(|q| p.delay_ms.abs_diff(q.delay_ms) > if p.fine && q.fine { 40 } else { 130 })
        })
}
// A known clock ratio must be supported by original, independently measured
// fine anchors before a guided search. Duration alone is never evidence.
fn known_speed_seed(points: &[Point], len: usize, ratio: f64) -> Option<f64> {
    if (1.0-ratio).abs()*(len as f64) < 120.0 { return None; }
    let fine: Vec<_> = points.iter().filter(|p| p.accepted && p.fine).collect();
    let residual = |p: &Point| p.delay_ms as f64-(1.0-ratio)*p.time_ms as f64;
    let seed = fine.iter().max_by_key(|p| fine.iter().filter(|q| (residual(p)-residual(q)).abs()<=45.).count())?;
    let group: Vec<_> = fine.iter().filter(|p| (residual(p)-residual(seed)).abs()<=45.).collect();
    if group.len()<3 || group.len()*5<fine.len()*3 {return None;}
    let center=med(group.iter().map(|p|residual(p)).collect());
    let anchors:Vec<_>=points.iter().filter(|p|p.accepted&&(residual(p)-center).abs()<=if p.fine {45.} else {100.}).collect();
    if anchors.len()<4 || anchors.last()?.time_ms-anchors.first()?.time_ms < len as i64/2 {return None;}
    Some(center)
}

#[cfg(test)]
#[test]
fn speed_hypothesis_ignores_distant_false_matches_but_not_constant_audio() {
    let ratio=1000./1001.; let len=1_650_000; let offset=-3034.;
    let mut points:Vec<_>=(0..13).map(|i| {let time_ms=80_000+i*123_000;
        Point{time_ms,delay_ms:(offset+(1.-ratio)*time_ms as f64).round() as i64,score:0.9,fine:true,accepted:true,outlier:false,waveform:false,previous_delay_ms:None}}).collect();
    for i in [2,5,9] {points[i].delay_ms=120_000;points[i].fine=false;}
    assert!((known_speed_seed(&points,len,ratio).unwrap()-offset).abs()<2.);
    for p in &mut points {p.delay_ms=-20;p.fine=true;}
    assert!(known_speed_seed(&points,len,ratio).is_none());
}

fn report(
    a: &Envelope,
    b: &Envelope,
    cancel: &AtomicBool,
    progress: &impl Fn(u8, &str),
) -> Result<ResultReport, String> {
    let len = a.fine.len().min(b.fine.len());
    // At least five minutes either side; longer releases allow up to ten minutes.
    let margin = (300_000usize.max(a.fine.len() / 16 + a.fine.len().abs_diff(b.fine.len()))
        / COARSE_MS)
        .min(600_000 / COARSE_MS);
    let mut points = measure(a, b, 1.0, margin, 150, cancel)?;
    if let Some((index, f)) = isolated_coarse_candidate(&points, len) {
        progress(63, "Перепроверка подозрительного замера");
        let center = -f.offset;
        let verified = check_isolated(a, b, points[index].time_ms, center, margin, cancel)?;
        points[index].outlier = true;
        points[index].accepted = false;
        let mut result = finish_report(points, Some(f), verified, len, a.fine.len(), b.fine.len());
        if !verified {
            result.provisional_delay_ms = Some(center.round() as i64);
        }
        return Ok(result);
    }
    let constant = constant_fit(&points, len);
    let mut verified = constant.is_some() && !points.iter().any(|p| p.outlier);
    let mut model = constant.or_else(|| fit(&points, 1.0, len, false));
    if constant_fit(&points, len).is_some() && points.iter().any(|p| p.outlier) {
        let mut r = finish_report(points, model, false, len, a.fine.len(), b.fine.len());
        if let Some(f) = constant_fit(&r.points, len) { r.provisional_delay_ms = Some((-f.offset).round() as i64); }
        return Ok(r);
    }
    if !verified {
        // Discover arbitrary clock ratios from real local matches. Duration alone
        // is only a hypothesis: an intro, cut or different ending changes it too.
        let mut candidates = Vec::new();
        if let Some(f) = fit(&points, 1.0, len, true) {
            if confirmed(&points, &f, len) {
                candidates.push(f.ratio);
            }
        }
        let duration = b.fine.len() as f64 / a.fine.len() as f64;
        if (0.85..=1.15).contains(&duration) {
            candidates.push(duration);
        }
        candidates.extend(RATIOS.iter().skip(1).map(|(r, _)| *r));
        // A shorter unwarped window is less sensitive to nonstandard tempo.
        // Only use it to discover a ratio; a separate full-window pass must confirm it.
        progress(64, "Поиск нестандартного темпа");
        let short = measure(a, b, 1.0, margin, 60, cancel)?;
        if let Some(f) = fit(&short, 1.0, len, true) {
            if confirmed(&short, &f, len) {
                candidates.insert(0, f.ratio);
            }
        }
        let mut tried = vec![1.0];
        // Deduplicate only hypotheses that differ by at most ~5 ms over the
        // actual timeline; a real small drift in a long episode must still be checked.
        let dedup = (5.0 / len.max(1) as f64).clamp(0.00000001, 0.00002);
        for (i, ratio) in candidates.into_iter().enumerate() {
            cancelled(cancel)?;
            if tried.iter().any(|r| (r - ratio).abs() < dedup) {
                continue;
            }
            tried.push(ratio);
            progress((68 + i as u8 * 3).min(95), "Проверка скорости и FPS");
            let alt = measure(a, b, ratio, margin, 150, cancel)?;
            if let Some(f) = fit(&alt, ratio, len, false) {
                let good = confirmed(&alt, &f, len) && !alt.iter().any(|p| p.outlier);
                let current_good =
                    verified && model.as_ref().is_some_and(|m| confirmed(&points, m, len));
                let better = model.as_ref().is_none_or(|m| {
                    f.inliers > m.inliers
                        || (f.inliers == m.inliers
                            && (f.confidence > m.confidence + 0.015
                                || (f.confidence + 0.015 >= m.confidence
                                    && f.error + 5.0 < m.error)))
                });
                if (good && !current_good) || (good == current_good && better) {
                    points = alt;
                    model = Some(f);
                    verified = good;
                }
                // A well supported arbitrary slope need not match a predefined FPS.
                // Keep checking only if its support is weak or some zones disagree.
                if verified
                    && model.as_ref().is_some_and(|m| {
                        confirmed(&points, m, len)
                            && m.inliers == points.len()
                            && m.confidence >= 0.75
                            && m.error <= 20.0
                    })
                {
                    break;
                }
            }
        }
    }
    if !verified {
        validate_distant_matches(a,b,&mut points,1.0,cancel)?;
        // An unconfirmed tempo hypothesis must not make unrelated, minute-scale
        // coarse matches look like confirmed discontinuities.
        if let Some(f)=constant_fit(&points,len) {
            let unresolved=points.iter().any(|p| p.outlier);
            let delay=(-f.offset).round() as i64;
            let mut r=finish_report(points,Some(f),!unresolved,len,a.fine.len(),b.fine.len());
            if unresolved {r.provisional_delay_ms=Some(delay);}
            return Ok(r);
        }
        model=fit(&points,1.0,len,false);
    }
    Ok(finish_report(
        points,
        model,
        verified,
        len,
        a.fine.len(),
        b.fine.len(),
    ))
}

// Two independent signal representations. The stereo difference attenuates
// centred voice-over, but is never sufficient by itself to certify a correction.
fn recover_constant(
    a: &Envelope,
    b: &Envelope,
    sa: &Envelope,
    sb: &Envelope,
    cancel: &AtomicBool,
) -> Result<Option<ResultReport>, String> {
    let len = a.fine.len().min(b.fine.len());
    let margin = (300_000usize.max(a.fine.len() / 16 + a.fine.len().abs_diff(b.fine.len()))
        / COARSE_MS)
        .min(600_000 / COARSE_MS);
    let mid = measure(a, b, 1.0, margin, 150, cancel)?;
    let side = measure(sa, sb, 1.0, margin, 150, cancel)?;
    if mid.len() != side.len()
        || mid.len() < 7
        || mid
            .iter()
            .zip(&side)
            .any(|(m, s)| m.time_ms.abs_diff(s.time_ms) > 1000)
    {
        return Ok(None);
    }
    let agrees = |p: &Point, center: i64| {
        p.accepted && p.delay_ms.abs_diff(center) <= if p.fine { 20 } else { 65 }
    };
    let seeds: Vec<_> = mid
        .iter()
        .chain(&side)
        .filter(|p| p.accepted && p.fine)
        .map(|p| p.delay_ms)
        .collect();
    let Some(center) = seeds.iter().copied().max_by_key(|&d| {
        mid.iter()
            .zip(&side)
            .filter(|(m, s)| (m.fine && agrees(m, d)) || (s.fine && agrees(s, d)))
            .count()
    }) else {
        return Ok(None);
    };
    let choose = |m: &Point, s: &Point, center: i64| -> Option<Point> {
        [m, s]
            .into_iter()
            .filter(|p| agrees(p, center))
            .max_by(|x, y| x.fine.cmp(&y.fine).then(x.score.total_cmp(&y.score)))
            .cloned()
    };
    let initial: Vec<_> = mid
        .iter()
        .zip(&side)
        .filter_map(|(m, s)| choose(m, s, center))
        .filter(|p| p.fine)
        .map(|p| p.delay_ms as f64)
        .collect();
    if initial.len() < 4 {
        return Ok(None);
    }
    let center = med(initial).round() as i64;
    let mid_fine = mid.iter().filter(|p| p.fine && agrees(p, center)).count();
    let side_fine = side.iter().filter(|p| p.fine && agrees(p, center)).count();
    if mid_fine < 3 || side_fine < 3 {
        return Ok(None);
    }
    let mut points = Vec::new();
    let mut unresolved = false;
    for (m, s) in mid.iter().zip(&side) {
        cancelled(cancel)?;
        let conflicting = [m, s].into_iter().any(|p| p.accepted && !agrees(p, center));
        let fine_conflict = [m, s]
            .into_iter()
            .any(|p| p.accepted && p.fine && !agrees(p, center));
        let preferred = choose(m, s, center);
        if !m.outlier && !s.outlier && !fine_conflict && (!conflicting || preferred.as_ref().is_some_and(|p| p.fine)) {
            points.push(preferred.unwrap_or_else(|| {
                if m.score >= s.score {
                    m.clone()
                } else {
                    s.clone()
                }
            }));
            continue;
        }
        // Search independently at the expected location, with multiple short
        // windows. Never override an opposing refined broad match.
        let mut recovered = Vec::new();
        if !fine_conflict {
            for (shift, width) in [
                (-1800i64, 60usize),
                (1800, 60),
                (0, 150),
                (-4000, 100),
                (4000, 100),
            ] {
                for (x, y) in [(a, b), (sa, sb)] {
                    let t = m.time_ms + shift;
                    let half = (width * COARSE_MS / 2) as i64;
                    if t < half || t + half > x.fine.len() as i64 {
                        continue;
                    }
                    let start = (t as usize / COARSE_MS).saturating_sub(width / 2);
                    if let Some(q) = point_with_hint(x, y, start, width, 1.0, 15, Some(center)) {
                        if q.fine && q.score >= 0.60 && agrees(&q, center) {
                            recovered.push((shift, q));
                        }
                    }
                }
            }
        }
        if !fine_conflict
            && recovered.iter().any(|(s, _)| *s < 0)
            && recovered.iter().any(|(s, _)| *s > 0)
            && recovered.iter().any(|(s, _)| s.abs() <= 1800)
        {
            let q = recovered
                .into_iter()
                .max_by(|x, y| x.1.score.total_cmp(&y.1.score))
                .unwrap()
                .1;
            points.push(q);
        } else {
            unresolved = true;
            let mut q = [m, s]
                .into_iter()
                .filter(|p| p.outlier || (p.accepted && !agrees(p, center)))
                .max_by(|x, y| x.fine.cmp(&y.fine).then(x.score.total_cmp(&y.score)))
                .unwrap_or(m)
                .clone();
            q.accepted = false;
            q.outlier = true;
            points.push(q);
        }
    }
    let Some(f) = constant_fit(&points, len) else {
        return Ok(None);
    };
    if f.inliers < 7 || f.span < 0.65 || f.confidence < 0.65 || f.inliers * 5 < points.len() * 3 {
        return Ok(None);
    }
    let candidate = (-f.offset).round() as i64;
    let mut r = finish_report(
        points,
        Some(f),
        !unresolved,
        len,
        a.fine.len(),
        b.fine.len(),
    );
    r.stereo_recovery = true;
    if unresolved {
        r.provisional_delay_ms = Some(candidate);
    } else {
        r.delay_ms = Some(candidate);
        r.before_delay_ms = Some(candidate);
    }
    Ok(Some(r))
}
fn finish_report(
    points: Vec<Point>,
    model: Option<Fit>,
    verified: bool,
    len: usize,
    reference_ms: usize,
    target_ms: usize,
) -> ResultReport {
    let mut result = ResultReport {
        cached: false,
        status: "uncertain".into(),
        delay_ms: None,
        provisional_delay_ms: None,
        stereo_recovery: false,
        before_delay_ms: None,
        tempo: None,
        fps: None,
        score: 0.,
        precision_ms: None,
        spread_ms: None,
        linearity: None,
        reference_ms,
        target_ms,
        points,
    };
    if let Some(mut f) = model {
        result.score = f.confidence;
        result.spread_ms = Some(f.error.round() as i64);
        result.linearity = linearity(&result.points, &f);
        let complete = verified && (f.ratio == 1.0 || confirmed(&result.points, &f, len));
        if complete {
            let refined: Vec<_> = result
                .points
                .iter()
                .zip(&f.mask)
                .filter_map(|(p, m)| if *m && p.fine { Some(p) } else { None })
                .collect();
            let refined_span = refined
                .last()
                .zip(refined.first())
                .map_or(0., |(last, first)| {
                    (last.time_ms - first.time_ms) as f64 / len.max(1) as f64
                });
            let enough =
                refined.len() >= 3 && refined.len() * 2 >= f.inliers && refined_span >= 0.42;
            if enough && f.ratio == 1.0 {
                f.offset = -med(refined.iter().map(|p| p.delay_ms as f64).collect());
            }
            let residual = |p: &Point| {
                ((1. - f.ratio) * p.time_ms as f64 - p.delay_ms as f64 - f.offset).abs()
            };
            let spread = result
                .points
                .iter()
                .zip(&f.mask)
                .filter_map(|(p, m)| m.then(|| residual(p)))
                .fold(0., f64::max);
            let fine_spread = refined.iter().map(|p| residual(p)).fold(0., f64::max);
            result.spread_ms = Some(spread.ceil() as i64);
            // Quantify observed precision, not an absolute guarantee. Coarse
            // points must still agree within normal coarse measurement error.
            let precision = if refined.len() == f.inliers && fine_spread <= 2. {
                1
            } else if enough && fine_spread <= 5. && spread <= 45. {
                5
            } else if enough && fine_spread <= 10. && spread <= 50. {
                10
            } else if enough && fine_spread <= 20. && spread <= 55. {
                20
            } else {
                40
            };
            let correction = -f.offset / f.ratio;
            let rounded = |x: f64| {
                let step = match precision {
                    1 => 1,
                    5 => 5,
                    _ => 10,
                };
                (x / step as f64).round() as i64 * step
            };
            result.status = (if f.ratio == 1. { "constant" } else { "drift" }).into();
            result.delay_ms = Some(
                if f.ratio == 1.0 && enough && result.points.iter().any(|p| p.outlier) {
                    correction.round() as i64
                } else {
                    rounded(correction)
                },
            );
            result.before_delay_ms = if f.ratio == 1.0 {
                result.delay_ms
            } else {
                Some(rounded(-f.offset))
            };
            result.tempo = Some(f.ratio);
            result.precision_ms = Some(precision);
            if f.ratio != 1. {
                // Label a standard ratio only within the observed timing resolution,
                // never silently snap the measured coefficient to a known FPS.
                let tolerance = (precision as f64 * 2.0 / len.max(1) as f64)
                    .max(0.000002)
                    .min(0.0001);
                result.fps = RATIOS
                    .iter()
                    .skip(1)
                    .find(|(ratio, _)| (f.ratio - ratio).abs() <= tolerance)
                    .map(|(_, label)| (*label).to_owned());
            } else {
                result.linearity = None;
            }
        }
    }
    if result.delay_ms.is_none() && conflicting_measurements(&result.points) {
        result.status = "variable".into();
    }
    result
}

// Decode only a small local slice; the full PCM is never retained.
fn side_clip(
    ffmpeg: &str,
    path: &str,
    stream: u32,
    start_ms: i64,
    duration_ms: i64,
    cancel: &AtomicBool,
) -> Result<Vec<i16>, String> {
    let path = Path::new(path);
    let secs = |ms: i64| format!("{}.{:03}", ms / 1000, ms % 1000);
    cancelled(cancel)?;
    let mut child = engine::cmd(ffmpeg, path.parent().ok_or("Некорректный путь.")?)?
        .args([
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-ss",
            &secs(start_ms),
            "-i",
        ])
        .arg(path)
        .args([
            "-map",
            &format!("0:{stream}"),
            "-t",
            &secs(duration_ms),
            "-vn",
            "-sn",
            "-dn",
            "-af",
            "aformat=channel_layouts=stereo,pan=mono|c0=0.5*c0-0.5*c1",
            "-ac",
            "1",
            "-ar",
            "8000",
            "-f",
            "s16le",
            "pipe:1",
        ])
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().ok_or("Нет потока FFmpeg.")?;
    let worker = thread::spawn(move || {
        let mut data = Vec::new();
        // Drain output even while the parent monitors the cancellation flag.
        let mut reader = BufReader::new(stdout);
        reader
            .read_to_end(&mut data)
            .map(|_| data)
            .map_err(|e| e.to_string())
    });
    let status = engine::wait(&mut [&mut child], cancel);
    let data = worker.join().map_err(|_| "Ошибка чтения фрагмента.")??;
    if !status?[0].success() {
        return Err("Не удалось прочитать фрагмент для перепроверки.".into());
    }
    Ok(data
        .chunks_exact(2)
        .map(|p| i16::from_le_bytes([p[0], p[1]]))
        .collect())
}

// Normalized waveform correlation, searching every sample while using every
// fourth reference sample in the dot product. Reject quiet or ambiguous peaks.
fn waveform_match(x: &[i16], y: &[i16], margin: usize) -> Option<(usize, f64)> {
    if x.len() < RATE || y.len() < x.len() + margin * 2 {
        return None;
    }
    let n = x.len().div_ceil(4) as f64;
    let mean = x.iter().step_by(4).map(|&v| v as f64).sum::<f64>() / n;
    let template: Vec<_> = x.iter().step_by(4).map(|&v| v as f64 - mean).collect();
    let norm = template.iter().map(|v| v * v).sum::<f64>();
    if norm / n < 25.0 {
        return None;
    }
    let mut scores = Vec::with_capacity(margin * 2 + 1);
    for lag in 0..=margin * 2 {
        let (mut dot, mut sum, mut sq) = (0.0, 0.0, 0.0);
        for (i, &v) in template.iter().enumerate() {
            let z = y[lag + i * 4] as f64;
            dot += v * z;
            sum += z;
            sq += z * z;
        }
        let variance = (sq - sum * sum / n).max(0.0);
        let score = if variance / n >= 25.0 {
            (dot / (norm * variance).sqrt()).abs()
        } else {
            0.0
        };
        scores.push(score);
    }
    let (pos, &score) = scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))?;
    let second = scores
        .iter()
        .enumerate()
        .filter(|(i, _)| i.abs_diff(pos) > 24)
        .map(|(_, v)| *v)
        .fold(0.0, f64::max);
    (score >= 0.60 && score - second >= 0.10).then_some((pos, score))
}

fn confirm_waveform(
    ffmpeg: &str,
    reference: &str,
    reference_stream: u32,
    target: &str,
    target_stream: u32,
    mut r: ResultReport,
    cancel: &AtomicBool,
) -> Result<ResultReport, String> {
    let Some(center) = r.provisional_delay_ms else {
        return Ok(r);
    };
    let suspects = r.points.iter().filter(|p| p.outlier).count();
    if suspects == 0 || suspects > 3 {
        return Ok(r);
    }
    for p in r.points.iter_mut().filter(|p| p.outlier) {
        let mut matches = Vec::new();
        // Non-overlapping windows at the original measurement and immediately
        // before and after it. One matching musical motif is not enough.
        for shift in [-2000i64, 0, 2000] {
            cancelled(cancel)?;
            let start = p.time_ms + shift - 1000;
            let target_start = start - center - 80;
            if start < 0
                || target_start < 0
                || start + 2000 > r.reference_ms as i64
                || target_start + 2160 > r.target_ms as i64
            {
                continue;
            }
            let x = side_clip(ffmpeg, reference, reference_stream, start, 2000, cancel);
            cancelled(cancel)?;
            let y = side_clip(ffmpeg, target, target_stream, target_start, 2160, cancel);
            cancelled(cancel)?;
            let (Ok(x), Ok(y)) = (x, y) else {
                continue;
            };
            if let Some((pos, score)) = waveform_match(&x, &y, 640) {
                let delay = center + 80 - (pos as f64 / 8.0).round() as i64;
                if delay.abs_diff(center) <= 20 {
                    matches.push((delay, score));
                }
            }
        }
        if matches.len() == 3
            && matches.iter().map(|x| x.0).max().unwrap()
                - matches.iter().map(|x| x.0).min().unwrap()
                <= 3
        {
            p.previous_delay_ms = Some(p.delay_ms);
            p.delay_ms = med(matches.iter().map(|x| x.0 as f64).collect()).round() as i64;
            p.score = matches.iter().map(|x| x.1).sum::<f64>() / 3.0;
            p.fine = true;
            p.accepted = true;
            p.outlier = false;
            p.waveform = true;
        }
    }
    let len = r.reference_ms.min(r.target_ms);
    let verified = !r.points.iter().any(|p| p.outlier);
    if let Some(f) = constant_fit(&r.points, len) {
        let candidate = (-f.offset).round() as i64;
        let mut updated = finish_report(
            r.points,
            Some(f),
            verified,
            len,
            r.reference_ms,
            r.target_ms,
        );
        updated.stereo_recovery = true;
        if verified {
            updated.delay_ms = Some(candidate);
            updated.before_delay_ms = Some(candidate);
        } else {
            updated.provisional_delay_ms = Some(candidate);
        }
        return Ok(updated);
    }
    // Retain a visible candidate but do not generate a command when
    // the newly verified signal contradicts a global horizontal model.
    r.delay_ms = None;
    r.before_delay_ms = None;
    r.tempo = None;
    r.status = "uncertain".into();
    Ok(r)
}
/// Independent FPS verification for the automatic/spectral modes only.
pub(crate) fn verify_speed(ffmpeg:&str,reference:&str,reference_stream:u32,target:&str,target_stream:u32,
    report:&ResultReport,cancel:&AtomicBool,progress:&impl Fn(u8,&str))->Result<Option<ResultReport>,String>{
    let len=report.reference_ms.min(report.target_ms);
    for &(ratio,_) in RATIOS.iter().skip(1) {
        if let Some(center)=known_speed_seed(&report.points,len,ratio) {
            progress(5,"Спектральная проверка изменения скорости");
            if let Some(verified)=spectral::verify_speed(ffmpeg,reference,reference_stream,target,target_stream,ratio,center,
                (report.reference_ms,report.target_ms),cancel,progress)? {return Ok(Some(verified));}
        }
    }
    Ok(None)
}

pub(crate) fn run(
    ffmpeg: &str,
    reference: &str,
    reference_stream: u32,
    target: &str,
    target_stream: u32,
    cancel: &AtomicBool,
    progress: impl Fn(u8, &str),
) -> Result<ResultReport, String> {
    progress(5, "Декодирование оригинала");
    let a = decode(ffmpeg, reference, reference_stream, cancel)?;
    cancelled(cancel)?;
    progress(30, "Декодирование сравниваемой дорожки");
    let b = decode(ffmpeg, target, target_stream, cancel)?;
    cancelled(cancel)?;
    progress(60, "Поиск задержки по контрольным точкам");
    let baseline = report(&a, &b, cancel, &progress)?;
    let mut result = baseline;
    if result.delay_ms.is_none() {
        progress(96, "Перепроверка фоновых стереопризнаков");
        let sa = decode_feature(ffmpeg, reference, reference_stream, cancel, true);
        cancelled(cancel)?;
        let sb = decode_feature(ffmpeg, target, target_stream, cancel, true);
        cancelled(cancel)?;
        if let (Ok(sa), Ok(sb)) = (sa, sb) {
            if let Some(recovered) = recover_constant(&a, &b, &sa, &sb, cancel)? {
                result = confirm_waveform(
                    ffmpeg,
                    reference,
                    reference_stream,
                    target,
                    target_stream,
                    recovered,
                    cancel,
                )?;
            }
        }
        cancelled(cancel)?;
    }
    progress(100, "Анализ завершён");
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(ms: usize) -> Vec<i16> {
        let mut seed = 42u32;
        let mut current = 0f64;
        (0..ms)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if i % 19 == 0 {
                    current = (seed >> 16) as f64 / 65535. * 2700.;
                }
                (400. + current + (seed % 70) as f64) as i16
            })
            .collect()
    }
    fn transform(a: &[i16], ratio: f64, offset: i64) -> Vec<i16> {
        let len = (a.len() as f64 * ratio + offset as f64).max(1.) as usize;
        (0..len)
            .map(|i| {
                let p = (i as f64 - offset as f64) / ratio;
                if p < 0. || p >= a.len() as f64 {
                    0
                } else {
                    a[p as usize]
                }
            })
            .collect()
    }
    fn test_report(a: Vec<i16>, b: Vec<i16>) -> ResultReport {
        report(
            &Envelope::new(a),
            &Envelope::new(b),
            &AtomicBool::new(false),
            &|_, _| {},
        )
        .expect("analysis")
    }
    #[test]
    fn distant_coarse_peak_requires_independent_evidence() {
        let signal = fixture(120_000);
        let a = Envelope::new(signal.clone());
        let points = || [10_000,30_000,60_000,90_000,110_000].into_iter().map(|t| Point {
            time_ms:t, delay_ms:if t==60_000 {-10_000} else {0},
            score:0.9, fine:t!=60_000, accepted:true, outlier:false, waveform:false, previous_delay_ms:None,
        }).collect::<Vec<_>>();
        let mut false_match=points();
        let b=Envelope::new(signal.clone());
        validate_distant_matches(&a,&b,&mut false_match,1.,&AtomicBool::new(false)).unwrap();
        assert!(false_match[2].outlier || false_match[2].delay_ms.abs()<=65);
        assert!(!false_match[2].accepted || false_match[2].delay_ms.abs()<=65);
        // Actual displaced content extends across both independent windows.
        let mut changed=signal.clone();
        changed[64_000..76_000].copy_from_slice(&signal[54_000..66_000]);
        let mut actual=points();
        validate_distant_matches(&a,&Envelope::new(changed),&mut actual,1.,&AtomicBool::new(false)).unwrap();
        assert!(actual[2].accepted && actual[2].delay_ms == -10_000);
    }
    fn sparse_user_points() -> Vec<Point> {
        let data = [
            (73440, Some(-995), 0.91, true),
            (179120, None, 0.63, false),
            (284760, None, 0.45, false),
            (390440, Some(-995), 0.93, true),
            (496120, None, 0.79, false),
            (601800, Some(-1000), 0.79, false),
            (707480, Some(-995), 0.81, true),
            (813120, Some(-993), 0.72, true),
            (918800, Some(-993), 0.89, true),
            (1024480, Some(-993), 0.81, true),
            (1130160, None, 0.58, false),
            (1235840, Some(-1000), 0.70, false),
            (1341480, Some(-988), 0.85, true),
        ];
        data.into_iter()
            .map(|(time_ms, delay, score, fine)| Point {
                time_ms,
                delay_ms: delay.unwrap_or(0),
                score,
                fine,
                accepted: delay.is_some(),
                outlier: false,
                waveform: false,
                previous_delay_ms: None,
            })
            .collect()
    }
    #[test]
    fn nine_of_thirteen_consistent_measurements_confirm_delay() {
        let p = sparse_user_points();
        let f = constant_fit(&p, 1414970).expect("constant delay with sparse but strong coverage");
        let r = finish_report(p, Some(f), true, 1414970, 1414970, 1416977);
        assert_eq!(r.status, "constant");
        assert_eq!(r.delay_ms, Some(-995));
        assert_eq!(r.precision_ms, Some(5));
        assert_eq!(r.tempo, Some(1.0));
    }
    #[test]
    fn sparse_support_must_cover_the_timeline() {
        let mut p = sparse_user_points();
        for p in &mut p {
            p.time_ms /= 2;
        }
        assert!(constant_fit(&p, 1414970).is_none());
        let r = finish_report(p, None, false, 1414970, 1414970, 1414970);
        assert_eq!(r.status, "uncertain");
    }
    #[test]
    fn accepted_contradiction_blocks_constant_delay() {
        let mut p = sparse_user_points();
        p[12].delay_ms += 328;
        assert!(constant_fit(&p, 1414970).is_none());
        let r = finish_report(p, None, false, 1414970, 1414970, 1414970);
        assert_eq!(r.status, "variable");
        assert_eq!(r.delay_ms, None);
    }
    #[test]
    fn precise_small_drift_is_not_flattened() {
        let mut p = sparse_user_points();
        for p in &mut p {
            p.delay_ms = -995 + p.time_ms / 50000;
            p.fine = p.accepted;
        }
        assert!(fine_trend(&p, 1414970));
        assert!(constant_fit(&p, 1414970).is_none());
        let f = fit(&p, 1.0, 1414970, false).unwrap();
        assert!(confirmed(&p, &f, 1414970));
    }
    #[test]
    fn positive_and_negative_delay() {
        let a = fixture(94_000);
        for offset in [-1452, 823, 0] {
            let r = test_report(a.clone(), transform(&a, 1., offset));
            assert_eq!(r.status, "constant", "{r:?}");
            assert!((r.delay_ms.unwrap() + offset).abs() <= 2, "{r:?}");
        }
    }
    #[test]
    fn refined_precision_with_noisy_dub() {
        let a = fixture(94_000);
        let mut b = transform(&a, 1., -1453);
        for (i, v) in b.iter_mut().enumerate() {
            *v = (*v as f64 * 0.62 + 300. + ((i * 37) % 201) as f64) as i16;
        }
        let r = test_report(a, b);
        assert_eq!(r.status, "constant", "{r:?}");
        assert!((r.delay_ms.unwrap() - 1453).abs() <= 5, "{r:?}");
        assert!(r.precision_ms.unwrap() <= 5, "{r:?}");
    }
    #[test]
    fn speed_and_delay() {
        let a = fixture(110_000);
        let ratio = 24000. / 1001. / 25.;
        let r = test_report(a.clone(), transform(&a, ratio, -913));
        assert_eq!(r.status, "drift", "{r:?}");
        assert!((r.tempo.unwrap() - ratio).abs() < 0.0005, "{r:?}");
        assert!(
            (r.delay_ms.unwrap() - (913. / ratio).round() as i64).abs() < 50,
            "{r:?}"
        );
    }
    #[test]
    fn nonstandard_tempo_and_delay() {
        let a = fixture(160_000);
        for ratio in [24000.0 / 1001.0 / 23.8, 23.8 / (24000.0 / 1001.0)] {
            let r = test_report(a.clone(), transform(&a, ratio, -1452));
            assert_eq!(r.status, "drift", "{r:?}");
            assert!((r.tempo.unwrap() - ratio).abs() < 0.0003, "{r:?}");
            assert!(
                (r.delay_ms.unwrap() - (1452. / ratio).round() as i64).abs() <= 60,
                "{r:?}"
            );
            assert!(r.linearity.unwrap() >= 0.98, "{r:?}");
            assert!(r.fps.is_none(), "{r:?}");
        }
    }
    #[test]
    fn different_intro_and_ending_without_tempo_change() {
        let a = fixture(110_000);
        let b = a[10_000..a.len() - 3_000].to_vec();
        let r = test_report(a, b);
        assert_eq!(r.status, "constant", "{r:?}");
        assert!((r.delay_ms.unwrap() - 10_000).abs() <= 5, "{r:?}");
        assert_eq!(r.tempo, Some(1.0));
    }
    #[test]
    fn silent_not_confirmed() {
        let r = test_report(vec![0; 30_000], vec![0; 30_000]);
        assert_eq!(r.status, "uncertain");
        assert_eq!(r.delay_ms, None);
    }
    #[test]
    fn cut_no_global_delay() {
        let a = fixture(90_000);
        let mut b = a[..40_000].to_vec();
        b.extend_from_slice(&a[43_000..]);
        let r = test_report(a, b);
        assert_eq!(r.delay_ms, None, "{r:?}");
    }
    #[test]
    fn unequal_gain_and_noise() {
        let a = fixture(65_000);
        let mut b = transform(&a, 1., -520);
        for (i, v) in b.iter_mut().enumerate() {
            *v = (*v as f64 * 0.7 + 200. + (i % 71) as f64) as i16;
        }
        let r = test_report(a, b);
        assert_eq!(r.status, "constant", "{r:?}");
        assert!((r.delay_ms.unwrap() - 520).abs() <= 10, "{r:?}");
    }

    #[test]
    fn ffmpeg_end_to_end_when_configured() {
        let Ok(ffmpeg) = std::env::var("DUB_TEST_FFMPEG") else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("original.wav");
        let target = dir.path().join("target.wav");
        let mkv = dir.path().join("two tracks.mka");
        // Deterministic noise bursts with changing amplitude; no musical material.
        let ms = fixture(78_000);
        let mut seed = 123u32;
        let samples: Vec<i16> = ms
            .iter()
            .flat_map(|&v| (0..8).map(move |i| (v as i32, i)).collect::<Vec<_>>())
            .map(|(v, _)| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (((seed >> 16) as i32 - 32768) * v / 4000) as i16
            })
            .collect();
        fn wav(path: &Path, samples: &[i16]) {
            use std::io::Write;
            let size = (samples.len() * 2) as u32;
            let mut f = std::fs::File::create(path).unwrap();
            f.write_all(b"RIFF").unwrap();
            f.write_all(&(36 + size).to_le_bytes()).unwrap();
            f.write_all(b"WAVEfmt ").unwrap();
            f.write_all(&16u32.to_le_bytes()).unwrap();
            f.write_all(&1u16.to_le_bytes()).unwrap();
            f.write_all(&1u16.to_le_bytes()).unwrap();
            f.write_all(&8000u32.to_le_bytes()).unwrap();
            f.write_all(&16000u32.to_le_bytes()).unwrap();
            f.write_all(&2u16.to_le_bytes()).unwrap();
            f.write_all(&16u16.to_le_bytes()).unwrap();
            f.write_all(b"data").unwrap();
            f.write_all(&size.to_le_bytes()).unwrap();
            for s in samples {
                f.write_all(&s.to_le_bytes()).unwrap();
            }
        }
        wav(&original, &samples);
        let mut shifted = vec![0; 823 * 8];
        shifted.extend_from_slice(&samples);
        wav(&target, &shifted);
        let original = original.to_str().unwrap();
        let target = target.to_str().unwrap();
        let mkv = mkv.to_str().unwrap();
        let probe = streams(&ffmpeg, original).unwrap();
        assert_eq!(probe.len(), 1);
        let cancel = AtomicBool::new(false);
        let r = run(
            &ffmpeg,
            original,
            probe[0].index,
            target,
            0,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(r.status, "constant", "{r:?}");
        assert!((r.delay_ms.unwrap() + 823).abs() <= 3, "{r:?}");
        let output = engine::cmd(&ffmpeg, dir.path())
            .unwrap()
            .args([
                "-hide_banner",
                "-v",
                "error",
                "-i",
                original,
                "-i",
                target,
                "-map",
                "0:a:0",
                "-map",
                "1:a:0",
                "-c:a",
                "flac",
                mkv,
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let tracks = streams(&ffmpeg, mkv).unwrap();
        assert_eq!(tracks.len(), 2);
        let r = run(
            &ffmpeg,
            mkv,
            tracks[0].index,
            mkv,
            tracks[1].index,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        assert!((r.delay_ms.unwrap() + 823).abs() <= 3, "{r:?}");
        cancel.store(true, Ordering::Relaxed);
        assert!(run(&ffmpeg, original, 0, target, 0, &cancel, |_, _| {}).is_err());
    }
    #[test]
    fn short_clip_and_unrelated() {
        let a = fixture(9_000);
        let r = test_report(a.clone(), transform(&a, 1., -300));
        assert_eq!(r.status, "constant", "{r:?}");
        assert!((r.delay_ms.unwrap() - 300).abs() <= 3, "{r:?}");
        let mut b = fixture(54_000);
        b.reverse();
        let r = test_report(fixture(54_000), b);
        assert!(r.delay_ms.is_none(), "{r:?}");
    }

    #[test]
    fn episode_25_coarse_outlier_preserves_dominant_delay() {
        let data = [
            (73440, Some(-998), 0.95, true),
            (179160, None, 0.51, false),
            (284880, Some(110797), 0.63, false),
            (390600, Some(-994), 0.66, true),
            (496320, Some(-994), 0.81, true),
            (602040, Some(-1003), 0.69, false),
            (707760, None, 0.55, false),
            (813440, Some(-994), 0.51, true),
            (919160, Some(-1003), 0.94, false),
            (1024880, Some(-991), 0.71, true),
            (1130600, None, 0.53, false),
            (1236320, Some(-963), 0.68, false),
            (1342040, Some(-990), 0.95, true),
        ];
        let mut points: Vec<Point> = data
            .iter()
            .map(|&(time_ms, d, score, fine)| Point {
                time_ms,
                delay_ms: d.unwrap_or(0),
                score,
                fine,
                accepted: d.is_some(),
                outlier: false,
                waveform: false,
                previous_delay_ms: None,
            })
            .collect();
        let (index, f) = isolated_coarse_candidate(&points, 1415970).unwrap();
        assert_eq!(index, 2);
        assert_eq!(f.offset, 994.0);
        points[2].fine = true;
        assert!(isolated_coarse_candidate(&points, 1415970).is_none());
        points[2].fine = false;
        points[3].delay_ms = 110790;
        assert!(isolated_coarse_candidate(&points, 1415970).is_none());
        points[3].delay_ms = -994;
        points[index].accepted = false;
        points[index].outlier = true;
        let r = finish_report(points, Some(f), true, 1415970, 1415970, 1416977);
        assert_eq!(r.delay_ms, Some(-994));
    }

    #[test]
    fn waveform_refinement_detects_shared_signal_and_rejects_ambiguity() {
        let noise = |mut seed: u32, n: usize| {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    ((seed >> 16) as i32 - 32768) as i16
                })
                .collect::<Vec<_>>()
        };
        let x = noise(123, 16000);
        let mut y = noise(456, 17280);
        let pos = 681;
        for (i, &sample) in x.iter().enumerate() {
            y[pos + i] = (sample as f64 * 0.7 + y[pos + i] as f64 * 0.15) as i16;
        }
        let (found, score) = waveform_match(&x, &y, 640).unwrap();
        assert_eq!(found, pos);
        assert!(score > 0.85);
        assert!(waveform_match(&x, &noise(987, 17280), 640).is_none());
        assert!(waveform_match(&vec![0; 16000], &vec![0; 17280], 640).is_none());
        let periodic: Vec<i16> = (0..17280)
            .map(|i| if i % 80 < 40 { 5000 } else { -5000 })
            .collect();
        assert!(waveform_match(&periodic[..16000], &periodic, 640).is_none());
    }

    #[test]
    fn stereo_consensus_does_not_confirm_a_real_cut_or_tempo_change() {
        let a = fixture(300_000);
        let mut cut = a[..150_000].to_vec();
        cut.extend_from_slice(&a[155_000..]);
        let drift = transform(&a, 1.001, 800);
        let a = Envelope::new(a);
        for b in [Envelope::new(cut), Envelope::new(drift)] {
            let r = recover_constant(&a, &b, &a, &b, &AtomicBool::new(false)).unwrap();
            assert!(r.is_none_or(|r| r.delay_ms.is_none()));
        }
    }
}

// Additional method (standard analysis above unchanged).
#[path = "audio_sync_spectral.rs"]
pub(crate) mod spectral;


