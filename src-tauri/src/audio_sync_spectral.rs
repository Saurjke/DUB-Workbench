//! Local spectral-flux alignment: constant offsets and independent verification of established FPS hypotheses.
use super::{cancelled, engine, med, Point, ResultReport};
use std::{f64::consts::PI, io::Read, path::Path, sync::atomic::AtomicBool, thread};
const N: usize = 512;
const H: usize = 80;
const B: usize = 16;
const RADIUS: usize = 200; // 2 seconds at 10 ms resolution.
const FRAMES: usize = 1000;
const CLIP_MS: usize = (2 * RADIUS + FRAMES + 10) * 10;

fn duration(ffmpeg: &str, path: &str, stream: u32, cancel: &AtomicBool) -> Result<usize, String> {
    // Raw elementary audio and VBR streams can have wildly inaccurate estimated durations.
    if Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "aac"|"mp3"|"ac3"|"eac3"|"ec3"|"dts"|"dtshd"|"thd"|"truehd"|"mlp")) {
        return super::decode(ffmpeg, path, stream, cancel).map(|e| e.fine.len());
    }
    let path = Path::new(path);
    let output = engine::cmd(ffmpeg, path.parent().ok_or("Некорректный путь.")?)?
        .args(["-hide_banner", "-nostdin", "-i"])
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;
    let log = crate::tool_output::decode(&output.stderr);
    let value = log
        .split("Duration: ")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .ok_or("Не удалось определить длительность дорожки.")?;
    let parts: Vec<_> = value
        .trim()
        .split(':')
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    if parts.len() != 3 {
        return Err("Не удалось определить длительность дорожки.".into());
    }
    Ok(((parts[0] * 3600. + parts[1] * 60. + parts[2]) * 1000.).round() as usize)
}

fn clip(
    ffmpeg: &str,
    path: &str,
    stream: u32,
    start: usize,
    cancel: &AtomicBool,
) -> Result<Vec<[f32; 2]>, String> {
    cancelled(cancel)?;
    let path = Path::new(path);
    let mut child = engine::cmd(ffmpeg, path.parent().ok_or("Некорректный путь.")?)?
        .args([
            "-hide_banner",
            "-nostdin",
            "-v",
            "error",
            "-ss",
            &format!("{:.3}", start as f64 / 1000.),
            "-i",
        ])
        .arg(path)
        .args([
            "-map",
            &format!("0:{stream}"),
            "-t",
            &format!("{:.3}", CLIP_MS as f64 / 1000.),
            "-vn",
            "-sn",
            "-dn",
            "-ac",
            "2",
            "-ar",
            "8000",
            "-f",
            "f32le",
            "pipe:1",
        ])
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stdout = child.stdout.take().ok_or("Нет потока FFmpeg.")?;
    let worker = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout
            .read_to_end(&mut bytes)
            .map(|_| bytes)
            .map_err(|e| e.to_string())
    });
    let status = engine::wait(&mut [&mut child], cancel);
    let bytes = worker.join().map_err(|_| "Ошибка чтения фрагмента.")??;
    if !status?[0].success() {
        return Err("Не удалось прочитать фрагмент для спектрального анализа.".into());
    }
    Ok(bytes
        .chunks_exact(8)
        .map(|c| {
            [
                f32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                f32::from_le_bytes([c[4], c[5], c[6], c[7]]),
            ]
        })
        .collect())
}

fn fft(a: &mut [(f64, f64); N], tw: &[(f64, f64); N / 2]) {
    let mut j = 0;
    for i in 1..N {
        let mut b = N / 2;
        while j & b != 0 {
            j ^= b;
            b >>= 1;
        }
        j ^= b;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= N {
        for i in (0..N).step_by(len) {
            for j in 0..len / 2 {
                let (wr, wi) = tw[j * N / len];
                let (ar, ai) = a[i + j + len / 2];
                let (vr, vi) = (ar * wr - ai * wi, ar * wi + ai * wr);
                let (ur, ui) = a[i + j];
                a[i + j] = (ur + vr, ui + vi);
                a[i + j + len / 2] = (ur - vr, ui - vi);
            }
        }
        len *= 2;
    }
}
type Feature = [f64; B];
fn features(x: &[[f32; 2]], side: bool, cancel: &AtomicBool) -> Result<Vec<Feature>, String> {
    let tw = std::array::from_fn(|i| {
        let v = -2. * PI * i as f64 / N as f64;
        (v.cos(), v.sin())
    });
    let win: [f64; N] = std::array::from_fn(|i| 0.5 - 0.5 * (2. * PI * i as f64 / N as f64).cos());
    let bands: [usize; N / 2] = std::array::from_fn(|k| {
        ((k as f64 * 8000. / N as f64 / 78.).ln() / (4000f64 / 78.).ln() * B as f64).floor()
            as usize
    });
    let mut ret = Vec::new();
    for (i, w) in x.windows(N).step_by(H).enumerate() {
        if i % 100 == 0 {
            cancelled(cancel)?;
        }
        let mut a = [(0., 0.); N];
        for k in 0..N {
            let [l, r] = w[k];
            a[k] = (
                (l as f64 + if side { -(r as f64) } else { r as f64 }) * 0.5 * win[k],
                0.,
            );
        }
        fft(&mut a, &tw);
        let mut e = [0.; B];
        for k in 5..N / 2 {
            let b = bands[k];
            if b < B {
                e[b] += a[k].0 * a[k].0 + a[k].1 * a[k].1;
            }
        }
        ret.push(e.map(|v| (v + 1e-7).ln()));
    }
    // Temporal differences suppress constant EQ and gain differences.
    for i in (3..ret.len()).rev() {
        for k in 0..B {
            ret[i][k] -= ret[i - 3][k];
        }
    }
    Ok(ret)
}
fn correlation(a: &[Feature], b: &[Feature], lag: isize) -> f64 {
    let (mut sx, mut sy, mut xx, mut yy, mut xy) = ([0.; B], [0.; B], [0.; B], [0.; B], [0.; B]);
    let start = RADIUS + 3;
    let mut n = 0.;
    for i in (start..start + FRAMES).step_by(2) {
        let j = (i as isize + lag) as usize;
        n += 1.;
        for k in 0..B {
            let x = a[i][k];
            let y = b[j][k];
            sx[k] += x;
            sy[k] += y;
            xx[k] += x * x;
            yy[k] += y * y;
            xy[k] += x * y;
        }
    }
    let mut sum = 0.;
    let mut used = 0;
    for k in 0..B {
        let den = ((xx[k] - sx[k] * sx[k] / n) * (yy[k] - sy[k] * sy[k] / n))
            .max(0.)
            .sqrt();
        if den > 1e-6 {
            sum += (xy[k] - sx[k] * sy[k] / n) / den;
            used += 1;
        }
    }
    if used < B / 2 {
        0.
    } else {
        sum / used as f64
    }
}
fn peak(a: &[Feature], b: &[Feature], cancel: &AtomicBool) -> Result<Option<(i64, f64)>, String> {
    if a.len() < FRAMES + 2 * RADIUS + 3 || b.len() < FRAMES + 2 * RADIUS + 3 {
        return Ok(None);
    }
    let mut all = Vec::with_capacity(2 * RADIUS + 1);
    for lag in -(RADIUS as isize)..=RADIUS as isize {
        if lag % 20 == 0 {
            cancelled(cancel)?;
        }
        all.push((lag, correlation(a, b, lag)));
    }
    let Some(&(lag, score)) = all.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return Ok(None);
    };
    let rival = all
        .iter()
        .filter(|x| (x.0 - lag).abs() > 10)
        .map(|x| x.1)
        .fold(-1., f64::max);
    Ok(
        (score >= 0.22 && score - rival >= 0.075 && lag.abs() < (RADIUS as isize))
            .then_some((-(lag as i64) * 10, score)),
    )
}
// A dominant cluster must be distributed across the timeline, not just an intro or ending.
fn distributed(accepted: &[&Point], total: usize, duration: usize) -> bool {
    let d = duration as i64;
    let span = accepted
        .last()
        .zip(accepted.first())
        .map_or(0, |(r, l)| r.time_ms - l.time_ms);
    let max_gap = accepted
        .windows(2)
        .map(|p| p[1].time_ms - p[0].time_ms)
        .max()
        .unwrap_or(i64::MAX);
    accepted.len() >= 7
        && accepted.len() * 4 >= total * 3
        && accepted.first().is_some_and(|p| p.time_ms < d / 5)
        && accepted.last().is_some_and(|p| p.time_ms > d * 4 / 5)
        && span > d * 3 / 5
        && max_gap <= d / 5
}
fn comparable(a: usize, b: usize) -> bool {
    a.min(b) as u64 * 100 >= a.max(b) as u64 * 95
}
fn summarize(points: Vec<Point>, a: usize, b: usize) -> ResultReport {
    let accepted: Vec<_> = points.iter().filter(|p| p.accepted).collect();
    let mut values: Vec<_> = accepted.iter().map(|p| p.delay_ms as f64).collect();
    let spread = if values.is_empty() {
        None
    } else {
        values.sort_by(f64::total_cmp);
        Some((values[values.len() - 1] - values[0]) as i64)
    };
    let center = if values.is_empty() {
        None
    } else {
        Some(med(values) as i64)
    };
    let supported = distributed(&accepted, points.len(), a.min(b)) && comparable(a, b);
    let confirmed = supported && spread.is_some_and(|s| s <= 20);
    // Keep an independently measured local discrepancy. A dominant estimate is
    // diagnostic only, never evidence of a globally constant offset.
    let dominant = if supported && spread.is_some_and(|s| (21..=30).contains(&s)) {
        let min=accepted.iter().map(|p| p.delay_ms).min().unwrap();
        let max=accepted.iter().map(|p| p.delay_ms).max().unwrap();
        Some(((min as f64+max as f64)/2.).round() as i64)
    } else if supported && spread.is_some_and(|s| s > 20) {
        center.and_then(|m| {
            let cluster: Vec<_> = accepted
                .iter()
                .copied()
                .filter(|p| (p.delay_ms - m).abs() <= 10)
                .collect();
            (cluster.len() * 5 >= accepted.len() * 4
                && distributed(&cluster, points.len(), a.min(b)))
            .then(|| med(cluster.iter().map(|p| p.delay_ms as f64).collect()).round() as i64)
        })
    } else {
        None
    };
    let score = if accepted.is_empty() {
        0.
    } else {
        accepted.iter().map(|p| p.score).sum::<f64>() / accepted.len() as f64
    };
    ResultReport {
        cached: false,
        status: if confirmed {
            "constant"
        } else if spread.is_some_and(|s| s > 20) {
            "variable"
        } else {
            "uncertain"
        }
        .into(),
        delay_ms: if confirmed { center } else { None },
        provisional_delay_ms: dominant,
        stereo_recovery: false,
        before_delay_ms: None,
        tempo: confirmed.then_some(1.),
        fps: None,
        score,
        precision_ms: confirmed.then_some(20),
        spread_ms: spread,
        linearity: None,
        reference_ms: a,
        target_ms: b,
        points,
    }
}
pub(crate) fn confirmed(r: &ResultReport) -> bool {
    r.delay_ms.is_some() && matches!(r.status.as_str(), "constant" | "drift")
}
/// Prefer distributed contradictory spectral evidence to an unconfirmed baseline.
pub(crate) fn informative(r: &ResultReport) -> bool {
    confirmed(r)
        || (r.status == "variable"
            && comparable(r.reference_ms, r.target_ms)
            && distributed(
                &r.points.iter().filter(|p| p.accepted).collect::<Vec<_>>(),
                r.points.len(),
                r.reference_ms.min(r.target_ms),
            ))
}
pub(crate) fn lengths(r: &ResultReport) -> (usize,usize) {(r.reference_ms,r.target_ms)}
pub(crate) fn guide(r: &ResultReport) -> i64 {
    let fine: Vec<_> = r.points.iter().filter(|p| p.accepted && p.fine).collect();
    if fine.len() < 3 { return 0; }
    let seed = fine.iter().max_by_key(|p| fine.iter().filter(|q| p.delay_ms.abs_diff(q.delay_ms)<=65).count()).unwrap();
    let group: Vec<_> = fine.iter().copied().filter(|p| p.delay_ms.abs_diff(seed.delay_ms)<=65).collect();
    if group.len()<3 || group.len()*2<fine.len() || group.last().unwrap().time_ms-group.first().unwrap().time_ms < r.reference_ms as i64*2/5 { return 0; }
    let m = med(group.iter().map(|p| p.delay_ms as f64).collect()).round() as i64;
    if m.abs()>1500 {m} else {0}
}
fn measure_clip(ffmpeg: &str, reference: &str, reference_stream: u32,
    target: &str, target_stream: u32, t: usize, target_start: usize, cancel: &AtomicBool) -> Result<Option<(i64,f64)>,String> {
        let x = clip(ffmpeg, reference, reference_stream, t, cancel)?;
        let y = clip(ffmpeg, target, target_stream, target_start, cancel)?;
        let side = peak(
            &features(&x, true, cancel)?,
            &features(&y, true, cancel)?,
            cancel,
        )?;
        // Mono fallback is deliberately stricter; dialogue alone is unreliable.
        let found = if side.is_some() {
            side
        } else {
            peak(
                &features(&x, false, cancel)?,
                &features(&y, false, cancel)?,
                cancel,
            )?
            .filter(|(_, r)| *r >= 0.42)
        };
        Ok(found.map(|(delay, score)| (delay + t as i64 - target_start as i64, score)))
}

// Verify an independently discovered clock ratio using spectral flux, locally
// following the predicted target timeline instead of assuming constant delay.
pub(super) fn verify_speed(ffmpeg:&str,reference:&str,reference_stream:u32,target:&str,target_stream:u32,
    ratio:f64,center:f64,lengths:(usize,usize),cancel:&AtomicBool,progress:&impl Fn(u8,&str))->Result<Option<ResultReport>,String>{
    let (a,b)=lengths;
    let first=(center/ratio).ceil().max(0.) as usize;
    let last=((b as f64+center)/ratio).floor().max(0.) as usize;
    let last=a.min(last).saturating_sub(CLIP_MS+100);
    if last<=first+40_000 {return Ok(None);}
    let mut points=Vec::new();
    for i in 0..17 {
        cancelled(cancel)?;
        progress((5+90*i/17) as u8,"Спектральная проверка изменения скорости");
        let t=first+(last-first)*i/16;
        let target_start=(ratio*t as f64-center).round().max(0.) as usize;
        let found=measure_clip(ffmpeg,reference,reference_stream,target,target_stream,t,target_start,cancel)?;
        points.push(Point{time_ms:(t+CLIP_MS/2) as i64,delay_ms:found.map_or(0,|p|p.0),score:found.map_or(0.,|p|p.1),fine:false,accepted:found.is_some(),outlier:false,waveform:false,previous_delay_ms:None});
    }
    Ok(summarize_speed(points,a,b,ratio,center))
}

fn summarize_speed(points:Vec<Point>,a:usize,b:usize,ratio:f64,prior:f64)->Option<ResultReport>{
    let accepted:Vec<_>=points.iter().filter(|p|p.accepted).collect();
    if !distributed(&accepted,points.len(),a.min(b)) {return None;}
    let residual=|p:&Point|p.delay_ms as f64-(1.-ratio)*p.time_ms as f64;
    let center=med(accepted.iter().map(|p|residual(p)).collect());
    // Reject cuts and wrong slopes; do not silently discard any spectral peak.
    let spread=accepted.iter().map(|p|(residual(p)-center).abs()).fold(0.,f64::max);
    if (center-prior).abs()>45. || spread>35. {return None;}
    let mask=points.iter().map(|p|p.accepted).collect();
    let fit=super::Fit{ratio,offset:-center,inliers:accepted.len(),span:(accepted.last()?.time_ms-accepted.first()?.time_ms) as f64/a.min(b) as f64,error:spread,
        confidence:accepted.iter().map(|p|p.score).sum::<f64>()/accepted.len() as f64,mask};
    if !super::confirmed(&points,&fit,a.min(b)){return None;}
    let mut r=super::finish_report(points,Some(fit),true,a.min(b),a,b);
    r.precision_ms=Some(if spread<=20. {20} else {40});
    Some(r)
}

pub(crate) fn run_guided(
    ffmpeg: &str,
    reference: &str,
    reference_stream: u32,
    target: &str,
    target_stream: u32,
    guide_ms: i64,
    lengths: Option<(usize,usize)>,
    cancel: &AtomicBool,
    progress: impl Fn(u8, &str),
) -> Result<ResultReport, String> {
    progress(3, "Спектральный анализ: определение длительности");
    cancelled(cancel)?;
    let (a,b) = if let Some(lengths)=lengths { lengths } else {(duration(ffmpeg, reference, reference_stream,cancel)?,duration(ffmpeg, target,target_stream,cancel)?)};
    let first = guide_ms.max(0) as usize;
    let last_end = (a as i64).min(b as i64 + guide_ms).max(0) as usize;
    let d = last_end.saturating_sub(first);
    let target_time = |t: usize| (t as i64 - guide_ms) as usize;
    let mut points = Vec::new();
    if d < 40_000 {
        return Ok(summarize(points, a, b));
    }
    let count = 17;
    let last = last_end.saturating_sub(CLIP_MS + 100);
    for i in 0..count {
        cancelled(cancel)?;
        let t = first + (last - first) * i / (count - 1);
        progress(
            (5 + 90 * i / count) as u8,
            "Спектральный анализ: контрольные точки",
        );
        let mut measured_at = t;
        let mut found = measure_clip(ffmpeg, reference, reference_stream, target, target_stream, t, target_time(t), cancel)?;
        // A quiet or dialogue-heavy window may have no distinguishable peak.
        // Retry separate neighbouring windows, not the same peak with a lower threshold.
        if found.is_none() {
            if let (Some(left), Some(right)) = (t.checked_sub(8000).filter(|v| *v>=first), t.checked_add(8000).filter(|v| *v<=last)) {
                let l = measure_clip(ffmpeg, reference, reference_stream, target, target_stream, left, target_time(left), cancel)?;
                let r = measure_clip(ffmpeg, reference, reference_stream, target, target_stream, right, target_time(right), cancel)?;
                if let (Some(l),Some(r)) = (l,r) {
                    if l.0.abs_diff(r.0)<=20 {
                        // Keep the real time and measurement of the stronger window.
                        if l.1>=r.1 { measured_at=left; found=Some(l); }
                        else { measured_at=right; found=Some(r); }
                    }
                }
            }
        }
        points.push(Point {
            time_ms: (measured_at + CLIP_MS / 2) as i64,
            delay_ms: found.map_or(0, |p| p.0),
            score: found.map_or(0., |p| p.1),
            fine: false,
            accepted: found.is_some(),
            outlier: false,
            waveform: false,
            previous_delay_ms: None,
        });
    }
    progress(100, "Спектральный анализ завершён");
    Ok(summarize(points, a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn points(delays: &[i64]) -> Vec<Point> {
        delays
            .iter()
            .enumerate()
            .map(|(i, &delay_ms)| Point {
                time_ms: 5000 + i as i64 * 5000,
                delay_ms,
                score: 0.8,
                fine: false,
                accepted: true,
                outlier: false,
                waveform: false,
                previous_delay_ms: None,
            })
            .collect()
    }
    #[test]
    fn known_fps_spectral_requires_distributed_linear_evidence() {
        let ratio=1000./1001.; let center=-3034.; let duration=1_650_000;
        let samples:Vec<_>=(0..17).map(|i|Point{time_ms:8000+i*100000,delay_ms:(center+(1.-ratio)*(8000+i*100000) as f64).round() as i64,
            score:0.80,fine:false,accepted:i!=7,outlier:false,waveform:false,previous_delay_ms:None}).collect();
        let r=summarize_speed(samples.clone(),duration,duration+1300,ratio,center).unwrap();
        assert_eq!(r.status,"drift"); assert_eq!(r.tempo,Some(ratio)); assert!(r.delay_ms.unwrap().abs_diff(-3037)<=10);
        let mut cut=samples.clone(); for p in &mut cut[9..] {p.delay_ms+=150;}
        assert!(summarize_speed(cut,duration,duration+1300,ratio,center).is_none());
        let mut constant=samples;for p in &mut constant {p.delay_ms=-3034;}
        assert!(summarize_speed(constant,duration,duration+1300,ratio,center).is_none());
    }
    #[test]
    fn consistent_and_cut() {
        let r = summarize(
            points(&[
                70, 80, 70, 80, 70, 80, 70, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80,
            ]),
            90_000,
            90_000,
        );
        assert_eq!(r.delay_ms, Some(80));
        let r = summarize(
            points(&[
                70, 80, 70, 80, 70, 80, 70, 80, 80, 80, 80, 80, 80, 80, 80, 80, 500,
            ]),
            90_000,
            90_000,
        );
        assert_eq!(r.delay_ms, None);
    }
    #[test]
    fn shorter_tail_with_consistent_points_confirms_e03() {
        let delays = [
            30, 30, 30, 40, 30, 30, 30, 30, 40, 30, 30, 30, 30, 30, 30, 30, 30,
        ];
        let mut p = points(&delays);
        // Exact checkpoint timestamps from the E03 cached report.
        let times = [
            7050, 94878, 182707, 270536, 358365, 446193, 534022, 621851, 709680, 797508, 885337,
            973166, 1060995, 1148823, 1236652, 1324481, 1412310,
        ];
        for (point, time) in p.iter_mut().zip(times) {
            point.time_ms = time;
            point.score = 0.59;
        }
        let r = summarize(p.clone(), 1_422_010, 1_419_460);
        assert_eq!(r.status, "constant");
        assert_eq!(r.delay_ms, Some(30));
        assert_eq!(r.spread_ms, Some(10));
        assert_eq!(r.points.iter().filter(|x| x.accepted).count(), 17);
        // A much shorter release or contradictory local shift remains unconfirmed.
        assert_eq!(summarize(p.clone(), 1_700_000, 1_419_460).delay_ms, None);
        p[8].delay_ms = 500;
        assert_eq!(summarize(p, 1_422_010, 1_419_460).delay_ms, None);
    }
    #[test]
    fn small_distributed_step_has_diagnostic_compromise_not_confirmation() {
        let d=[-4006,-4016,-4016,-4016,-4006,-4016,-4016,-4006,-4016,-4036,-4036,-4036,-4036,-4036,-4036,-4036,-4036];
        let mut p=points(&d);
        for (i,pt) in p.iter_mut().enumerate(){pt.time_ms=7050+i as i64*88172;pt.fine=true;}
        p[11].accepted=false;
        let r=summarize(p,1_451_035,1_428_992);
        assert!(informative(&r));
        assert_eq!(r.status,"variable");
        assert_eq!(r.delay_ms,None);
        assert_eq!(r.provisional_delay_ms,Some(-4021));
        assert!(guide(&r).abs_diff(-4016)<=20);
    }
    #[test]
    fn dominant_offset_does_not_hide_real_local_change() {
        let d = [
            80, 80, 80, 80, 80, 80, 80, 80, 240, 80, 80, 70, 80, 70, 80, 70, 70,
        ];
        let mut p = points(&d);
        for (i, pt) in p.iter_mut().enumerate() {
            pt.time_ms = 7050 + i as i64 * 87974;
        }
        let r = summarize(p, 1_422_010, 1_421_780);
        assert!(informative(&r));
        assert_eq!(r.status, "variable");
        assert_eq!(r.delay_ms, None);
        assert_eq!(r.provisional_delay_ms, Some(80));
        assert_eq!(r.points[8].delay_ms, 240);
        assert!(r.points[8].accepted);
        let mut p = points(&[
            70, 70, 70, 70, 70, 70, 70, 70, 70, 110, 110, 110, 110, 110, 110, 110, 110,
        ]);
        for (i, pt) in p.iter_mut().enumerate() {
            pt.time_ms = 7050 + i as i64 * 87974;
        }
        let r = summarize(p, 1_422_050, 1_418_180);
        assert!(informative(&r));
        assert_eq!(r.status, "variable");
        assert_eq!(r.delay_ms, None);
        assert_eq!(r.provisional_delay_ms, None);
    }
    #[test]
    fn silent_and_shift() {
        let cancel = AtomicBool::new(false);
        let a = vec![[0.; B]; 1410];
        assert!(peak(&a, &a, &cancel).unwrap().is_none());
        let mut seed = 42u32;
        let x: Vec<Feature> = (0..1410)
            .map(|_| {
                std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 16) as f64
                })
            })
            .collect();
        let mut b = vec![[0.; B]; 1410];
        b[..1402].copy_from_slice(&x[8..]);
        assert_eq!(peak(&x, &b, &cancel).unwrap().unwrap().0, 80);
    }
}
