use crate::model::{Engine, Settings, Task};
use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

pub(crate) type Log = Arc<dyn Fn(String, bool) + Send + Sync>;

pub(crate) fn cmd(path: &str, cwd: &Path) -> Result<Command, String> {
    let p = Path::new(path);
    if !p.is_absolute() || !p.is_file() {
        return Err(format!("Утилита не найдена: {path}"));
    }
    let mut c = Command::new(p);
    c.current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW prevents console windows from appearing for each utility.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    Ok(c)
}
fn capture<R: Read + Send + 'static>(
    mut reader: R,
    label: &'static str,
    log: Log,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        let mut line = Vec::new();
        while let Ok(n) = reader.read(&mut buffer) {
            if n == 0 {
                break;
            }
            for &b in &buffer[..n] {
                if (b == b'\r' || b == b'\n' || line.len() >= 8192) && !line.is_empty() {
                    let decoded = crate::tool_output::decode(&line);
                    let text = decoded.trim();
                    if !text.is_empty() {
                        log(format!("[{label}] {text}"), false);
                    }
                    line.clear();
                }
                if b != b'\r' && b != b'\n' {
                    line.push(b);
                }
            }
        }
        if !line.is_empty() {
            log(
                format!("[{label}] {}", crate::tool_output::decode(&line)),
                false,
            );
        }
    })
}
pub(crate) fn collect(
    child: &mut Child,
    label: &'static str,
    log: &Log,
) -> Vec<thread::JoinHandle<()>> {
    let mut threads = vec![];
    if let Some(r) = child.stdout.take() {
        threads.push(capture(r, label, Arc::clone(log)));
    }
    if let Some(r) = child.stderr.take() {
        threads.push(capture(r, label, Arc::clone(log)));
    }
    threads
}
pub(crate) fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
pub(crate) fn wait(
    children: &mut [&mut Child],
    cancel: &AtomicBool,
) -> Result<Vec<ExitStatus>, String> {
    let mut statuses = vec![None; children.len()];
    loop {
        if cancel.load(Ordering::Relaxed) {
            for c in children.iter_mut() {
                kill(c);
            }
            return Err("Отменено".into());
        }
        for i in 0..children.len() {
            if statuses[i].is_none() {
                match children[i].try_wait() {
                    Ok(status) => statuses[i] = status,
                    Err(e) => {
                        for c in children.iter_mut() {
                            kill(c);
                        }
                        return Err(e.to_string());
                    }
                }
            }
        }
        if let Some(status) = statuses.iter().flatten().find(|s| !s.success()) {
            for (i, c) in children.iter_mut().enumerate() {
                if statuses[i].is_none() {
                    kill(c);
                }
            }
            return Err(format!("Код завершения: {status}"));
        }
        if statuses.iter().all(Option::is_some) {
            return Ok(statuses.into_iter().flatten().collect());
        }
        thread::sleep(Duration::from_millis(100));
    }
}
pub(crate) fn single(
    mut c: Command,
    label: &'static str,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    let mut child = c.spawn().map_err(|e| e.to_string())?;
    let readers = collect(&mut child, label, log);
    let status = wait(&mut [&mut child], cancel);
    for r in readers {
        let _ = r.join();
    }
    status.map(|_| ())
}
fn ffmpeg_input(c: &mut Command, task: &Task, settings: &Settings, cwd: &Path, log: &Log) -> Result<(), String> {
    c.args([
        "-hide_banner",
        "-nostdin",
        "-loglevel",
        "warning",
        "-stats",
        "-n",
    ]);
    ffmpeg_dolby_input(c, settings, cwd, &task.input, task.output.extension().is_some_and(|e| e.eq_ignore_ascii_case("mka")), log)?;
    c.arg("-i")
        .arg(&task.input)
        .args(["-map", if task.output.extension().is_some_and(|e| e.eq_ignore_ascii_case("mka")) {"0:a"} else {"0:a:0"}, "-vn", "-sn", "-dn"]);
    if task.delay > 0 {
        c.args(["-af", &format!("adelay={}:all=1", task.delay)]);
    }
    if task.delay < 0 {
        let millis = task.delay.unsigned_abs();
        let (seconds, fraction) = (millis / 1000, millis % 1000);
        c.args([
            "-af",
            &format!("atrim=start={seconds}.{fraction:03},asetpts=PTS-STARTPTS"),
        ]);
    }
    Ok(())
}
// ADTS LC packet delay: retain every original compressed frame, trimming or
// prefixing only complete frames. Reject unsupported profiles/configurations.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct AdtsConfig { frequency:u32, channels:u8 }
fn adts_frame(r:&mut impl Read)->Result<Option<(AdtsConfig,Vec<u8>)>,String>{
    let mut h=[0u8;7];
    if r.read(&mut h[..1]).map_err(|e|e.to_string())?==0{return Ok(None);}
    r.read_exact(&mut h[1..]).map_err(|e|e.to_string())?;
    if h[0]!=0xff || h[1]&0xf6!=0xf0 || h[2]>>6!=1 || h[6]&3!=0 {return Err("AAC: поддерживается только обычный ADTS AAC-LC с одним блоком на кадр".into());}
    let frequency=* [96000,88200,64000,48000,44100,32000,24000,22050,16000,12000,11025,8000,7350].get(((h[2]>>2)&15) as usize).ok_or("AAC: неизвестная частота")?;
    let channels=((h[2]&1)<<2)|(h[3]>>6);
    if channels==0||channels>6{return Err("AAC: неподдерживаемая конфигурация каналов".into());}
    let len=(((h[3]&3) as usize)<<11)|((h[4] as usize)<<3)|((h[5] as usize)>>5);
    if len<if h[1]&1==0 {9} else {7}{return Err("AAC: некорректная длина кадра".into());}
    let mut frame=vec![0;len];frame[..7].copy_from_slice(&h);r.read_exact(&mut frame[7..]).map_err(|e|e.to_string())?;
    Ok(Some((AdtsConfig{frequency,channels},frame)))
}
fn raw_aac_delay(task:&Task,temp:&Path,s:&Settings,cancel:&AtomicBool,log:&Log)->Result<(),String>{
    let cwd=temp.parent().ok_or("Нет папки результата")?;
    // FFprobe detects HE-AAC signalled inside a nominal LC ADTS header.
    let probe=Path::new(&s.tools.ffmpeg).with_file_name(if cfg!(windows){"ffprobe.exe"}else{"ffprobe"});
    let out=cmd(&probe.to_string_lossy(),cwd)?.args(["-v","error","-select_streams","a:0","-show_entries","stream=profile","-of","csv=p=0"]).arg(&task.input).output().map_err(|e|e.to_string())?;
    if !out.status.success()||String::from_utf8_lossy(&out.stdout).trim()!="LC"{return Err("AAC: режим без перекодирования требует ADTS AAC-LC".into());}
    let mut input=io::BufReader::new(fs::File::open(&task.input).map_err(|e|e.to_string())?);
    let (config,first)=adts_frame(&mut input)?.ok_or("AAC: пустой файл")?;
    let frames=(task.delay.unsigned_abs()*config.frequency as u64+512000)/1024000;
    let applied=frames as f64*1024000.0/config.frequency as f64;
    log(format!("AAC: {} кадров, фактический сдвиг {:+.3} ms (без перекодирования исходных пакетов)",frames,if task.delay<0{-applied}else{applied}),false);
    let mut output=io::BufWriter::new(fs::File::create(temp).map_err(|e|e.to_string())?);
    if task.delay>0 && frames>0 {
        let silence=cwd.join("silence.aac");
        let layout=match config.channels{1=>"mono",2=>"stereo",3=>"3.0",4=>"4.0",5=>"5.0",6=>"5.1",_=>unreachable!()};
        let mut c=cmd(&s.tools.ffmpeg,cwd)?;
        c.args(["-n","-f","lavfi","-i",&format!("anullsrc=r={}:cl={layout}",config.frequency),"-c:a","aac","-profile:a","aac_low","-frames:a",&(frames+1).to_string(),"-f","adts"]).arg(&silence);
        single(c,"FFmpeg AAC silence",cancel,log)?;
        let mut r=io::BufReader::new(fs::File::open(silence).map_err(|e|e.to_string())?);
        for _ in 0..frames {if cancel.load(Ordering::Relaxed){return Err("Отменено".into());}
            let (cfg,bytes)=adts_frame(&mut r)?.ok_or("AAC: недостаточно кадров тишины")?;
            if cfg!=config{return Err("AAC: несовместимая конфигурация тишины".into());}
            output.write_all(&bytes).map_err(|e|e.to_string())?;
        }
    }
    let skip=if task.delay<0{frames}else{0};
    let mut n=0u64;let mut next=Some((config,first));
    while let Some((cfg,bytes))=next {
        if cancel.load(Ordering::Relaxed){return Err("Отменено".into());}
        if cfg!=config{return Err("AAC: параметры меняются внутри файла".into());}
        if n>=skip{output.write_all(&bytes).map_err(|e|e.to_string())?;}
        n+=1;next=adts_frame(&mut input)?;
    }
    if n<=skip{return Err("AAC: задержка удаляет всю дорожку".into());}
    output.flush().map_err(|e|e.to_string())
}
// MPEG Layer III packets: never re-encode source audio. Avoid cutting into
// a bit reservoir, and discard obsolete Xing/Info/VBRI seek metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mp3Config { rate:u32, channels:u8, samples:u32 }
struct Mp3Frame { config:Mp3Config, bitrate:u32, independent:bool, metadata:bool, bytes:Vec<u8> }
fn mp3_bounds(r:&mut (impl Read+Seek))->Result<u64,String>{
    let end=r.seek(SeekFrom::End(0)).map_err(|e|e.to_string())?;
    r.seek(SeekFrom::Start(0)).map_err(|e|e.to_string())?;
    let mut tag=[0;10];
    r.read_exact(&mut tag).map_err(|e|e.to_string())?;
    let start=if &tag[..3]==b"ID3" {
        if tag[6..10].iter().any(|b|b&128!=0){return Err("MP3: invalid ID3 size".into());}
        10+tag[6..10].iter().fold(0u64,|n,b|n*128+*b as u64)+if tag[3]==4&&tag[5]&16!=0{10}else{0}
    }else{0};
    let mut limit=end;
    if end>=128 {
        r.seek(SeekFrom::Start(end-128)).map_err(|e|e.to_string())?;
        let mut marker=[0;3];r.read_exact(&mut marker).map_err(|e|e.to_string())?;
        if &marker==b"TAG"{limit-=128;}
    }
    if start>=limit{return Err("MP3: empty audio".into());}
    r.seek(SeekFrom::Start(start)).map_err(|e|e.to_string())?;
    Ok(limit)
}
fn mp3_frame(r:&mut (impl Read+Seek),end:u64)->Result<Option<Mp3Frame>,String>{
    let pos=r.stream_position().map_err(|e|e.to_string())?;
    if pos==end{return Ok(None);}
    if pos+4>end{return Err("MP3: incomplete frame".into());}
    let mut h=[0;4];r.read_exact(&mut h).map_err(|e|e.to_string())?;
    let version=(h[1]>>3)&3;
    let rate_index=((h[2]>>2)&3) as usize;
    let rate_base=* [44100,48000,32000].get(rate_index).ok_or("MP3: invalid sample rate")?;
    if h[0]!=255||h[1]&224!=224||version==1||(h[1]>>1)&3!=1{return Err("MP3: expected MPEG Layer III frames".into());}
    let rate=rate_base/if version==3{1}else if version==2{2}else{4};
    let table=if version==3{[0,32,40,48,56,64,80,96,112,128,160,192,224,256,320,0]}else{[0,8,16,24,32,40,48,56,64,80,96,112,128,144,160,0]};
    let bitrate=table[(h[2]>>4) as usize];
    if bitrate==0{return Err("MP3: free-format or invalid bitrate".into());}
    let len=((if version==3{144000}else{72000})*bitrate/rate+((h[2]>>1)&1) as u32) as usize;
    let channels=if h[3]>>6==3{1}else{2};
    let side=4+if h[1]&1==0{2}else{0};
    let side_len=if version==3{if channels==1{17}else{32}}else if channels==1{9}else{17};
    if len<side+side_len||pos+len as u64>end{return Err("MP3: invalid frame length".into());}
    let mut bytes=vec![0;len];bytes[..4].copy_from_slice(&h);r.read_exact(&mut bytes[4..]).map_err(|e|e.to_string())?;
    let independent=bytes[side]==0&&(version!=3||bytes[side+1]&128==0);
    let marker=bytes.get(side+side_len..side+side_len+4);
    let metadata=marker==Some(b"Xing")||marker==Some(b"Info")||bytes.get(36..40)==Some(b"VBRI");
    Ok(Some(Mp3Frame{config:Mp3Config{rate,channels,samples:if version==3{1152}else{576}},bitrate,independent,metadata,bytes}))
}
fn raw_mp3_strict_delay(task:&Task,temp:&Path,s:&Settings,cancel:&AtomicBool,log:&Log)->Result<(),String>{
    let cwd=temp.parent().ok_or("MP3: no output folder")?;
    let mut input=io::BufReader::new(fs::File::open(&task.input).map_err(|e|e.to_string())?);
    let end=mp3_bounds(&mut input)?;
    let mut first=mp3_frame(&mut input,end)?.ok_or("MP3: empty file")?;
    if first.metadata{first=mp3_frame(&mut input,end)?.ok_or("MP3: no audio after metadata")?;}
    let config=first.config;
    let frame_ms=config.samples as f64*1000.0/config.rate as f64;
    let frames=(task.delay.unsigned_abs() as f64/frame_ms).round() as u64;
    let mut out=io::BufWriter::new(fs::File::create(temp).map_err(|e|e.to_string())?);
    if task.delay>0&&frames>0 {
        if !first.independent{return Err("MP3: source starts with a dependent frame".into());}
        let silence=cwd.join("silence.mp3");
        let mut c=cmd(&s.tools.ffmpeg,cwd)?;
        c.args(["-n","-f","lavfi","-i",&format!("anullsrc=r={}:cl={}",config.rate,if config.channels==1{"mono"}else{"stereo"}),"-c:a","libmp3lame","-b:a",&format!("{}k",first.bitrate),"-reservoir","0","-write_xing","0","-id3v2_version","0","-frames:a",&(frames+2).to_string()]).arg(&silence);
        single(c,"FFmpeg MP3 silence",cancel,log)?;
        let mut r=io::BufReader::new(fs::File::open(silence).map_err(|e|e.to_string())?);
        let limit=mp3_bounds(&mut r)?;
        for _ in 0..frames{
            if cancel.load(Ordering::Relaxed){return Err("Отменено".into());}
            let f=mp3_frame(&mut r,limit)?.ok_or("MP3: insufficient silence frames")?;
            if f.config!=config||f.metadata{return Err("MP3: incompatible silence".into());}
            out.write_all(&f.bytes).map_err(|e|e.to_string())?;
        }
    }
    let skip=if task.delay<0{frames}else{0};
    let mut n=0u64;let mut written=0u64;let mut actual=0u64;let mut next=Some(first);
    while let Some(f)=next{
        if cancel.load(Ordering::Relaxed){return Err("Отменено".into());}
        if f.config!=config||f.metadata{return Err("MP3: changing parameters or unexpected metadata".into());}
        if n>=skip&&written==0&&task.delay<0&&skip>0&&(n-skip) as f64*frame_ms>100.0{return Err("MP3: no independent frame within 100 ms of requested cut".into());}
        if n>=skip&&(written>0||task.delay>=0||skip==0||f.independent){
            if written==0{actual=n;}
            out.write_all(&f.bytes).map_err(|e|e.to_string())?;written+=1;
        }
        n+=1;next=mp3_frame(&mut input,end)?;
    }
    if written==0{return Err("MP3: no audio remains after requested cut".into());}
    log(format!("MP3: actual packet shift {:+.3} ms; source audio frames copied, seek/gapless metadata omitted",if task.delay<0{-(actual as f64)*frame_ms}else{frames as f64*frame_ms}),false);
    out.flush().map_err(|e|e.to_string())
}
fn raw_mp3_delay(task:&Task,temp:&Path,s:&Settings,cancel:&AtomicBool,log:&Log)->Result<(),String>{
    match raw_mp3_strict_delay(task,temp,s,cancel,log) {
        Ok(()) => Ok(()),
        Err(reason) if task.delay < 0 && !cancel.load(Ordering::Relaxed) &&
            (reason.starts_with("MP3: no independent frame") ||
             reason.starts_with("MP3: invalid frame length") ||
             reason.starts_with("MP3: expected MPEG Layer III frames") ||
             reason.starts_with("MP3: changing parameters or unexpected metadata") ||
             reason.starts_with("MP3: incomplete frame")) => {
            // The strict reader may reject common bit-reservoir boundaries or
            // metadata it cannot parse. FFmpeg stream copy follows the supplied
            // BAT's negative-delay recipe; never re-encode or overwrite sources.
            log(format!("MP3: {reason}; FFmpeg stream copy fallback (possible brief decoder artifact at the cut)"),false);
            if temp.exists(){fs::remove_file(temp).map_err(|e|e.to_string())?;}
            let cwd=temp.parent().ok_or("MP3: no output folder")?;
            let ms=task.delay.unsigned_abs();
            let offset=format!("{}.{:03}",ms/1000,ms%1000);
            let mut c=cmd(&s.tools.ffmpeg,cwd)?;
            c.args(["-hide_banner","-nostdin","-loglevel","warning","-n","-ss",&offset,"-i"])
                .arg(&task.input)
                .args(["-map","0:a:0","-vn","-sn","-dn","-c:a","copy","-abort_on","empty_output"])
                .arg(temp);
            single(c,"FFmpeg MP3 stream copy",cancel,log)
        }
        Err(reason)=>Err(reason)
    }
}
pub(crate) fn eac_path(c: &mut Command, path: &Path) {
    // eac3to treats unquoted plus as file concatenation, even inside filenames.
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::process::CommandExt;
        let mut quoted = OsString::from("\"");
        quoted.push(path.as_os_str());
        quoted.push("\"");
        c.raw_arg(quoted);
    }
    #[cfg(not(windows))]
    {
        c.arg(path);
    }
}
// These options are restricted to actual eac3to operations. Dolby decode controls
// apply only to lossless PCM/FLAC outputs, never to compressed passthrough.
fn eac_audio_flags(settings: &Settings, input_ext: &str, output_ext: &str) -> (Vec<String>, Option<(u32, u32)>) {
    let mut flags = Vec::new();
    let mut minimum = None;
    let pcm = ["flac", "wav", "w64", "rf64"].contains(&output_ext);
    let dolby = ["ac3", "eac3", "thd", "truehd"].contains(&input_ext);
    let apply_dn = pcm && dolby && settings.eac3to_apply_dialnorm;
    if settings.keep_dialnorm && dolby && !apply_dn {
        flags.push("-keepdialnorm".into());
    }
    if apply_dn {
        flags.push("-applyDialnorm".into());
        minimum = Some((4, 1));
    }
    if pcm && ["ac3", "eac3"].contains(&input_ext) && settings.eac3to_allow_drc {
        flags.push("-allowDrc".into());
        minimum = Some((4, 1));
    }
    if settings.eac3to_normalize && pcm {
        if let Some(target) = settings.eac3to_true_peak {
            flags.push(format!("-normalize={target}"));
            minimum = Some((4, 5));
        } else {
            flags.push("-normalize".into());
        }
    }
    if settings.eac3to_loudness {
        flags.push("-loudness".into());
        minimum = Some((4, 5));
    }
    (flags, minimum)
}

pub(crate) fn eac_audio_options(c: &mut Command, settings: &Settings, input: &Path, output: &Path, log: &Log) -> Result<(), String> {
    let input_ext = input.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let output_ext = output.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    // ffprobe is optional for standalone eac3to operations. A container or WAV
    // can contain Dolby audio despite its extension.
    let detected = probe_audio_streams(settings, output.parent().ok_or("Некорректный выходной путь")?, input)
        .ok().and_then(|streams| if streams.len() == 1 { streams.into_iter().next().map(|x| x.codec) } else { None });
    let codec = detected.as_deref().unwrap_or(&input_ext);
    let (flags, minimum) = eac_audio_flags(settings, codec, &output_ext);
    if let Some(minimum) = minimum {
        crate::tool_versions::require_eac3to(settings, minimum)?;
    }
    if ["ac3", "eac3", "thd", "truehd"].contains(&codec) {
        log(format!("eac3to: Dolby {codec}; параметры: {}; сохранение метки DialNorm: {}", flags.join(" "), if settings.keep_dialnorm {"включено (где применимо)"} else {"выключено (где применимо)"}), false);
    }
    c.args(flags);
    Ok(())
}

#[cfg(test)]
mod eac_option_tests {
    use super::*;
    #[test]
    fn preserves_legacy_defaults_and_compressed_outputs() {
        let mut s = Settings::default();
        assert_eq!(eac_audio_flags(&s, "ac3", "ac3"), (vec![String::from("-keepdialnorm")], None));
        s.keep_dialnorm = false;
        assert_eq!(eac_audio_flags(&s, "ac3", "ac3"), (Vec::new(), None));
        s.keep_dialnorm = true;
        s.eac3to_normalize = true;
        s.eac3to_apply_dialnorm = true;
        s.eac3to_allow_drc = true;
        s.eac3to_true_peak = Some(-2);
        assert_eq!(eac_audio_flags(&s, "ac3", "ac3"), (vec![String::from("-keepdialnorm")], None));
        assert_eq!(eac_audio_flags(&s, "ac3", "flac"), (vec![String::from("-applyDialnorm"), String::from("-allowDrc"), String::from("-normalize=-2")], Some((4,5))));
        assert_eq!(eac_audio_flags(&s, "thd", "flac"), (vec![String::from("-applyDialnorm"), String::from("-normalize=-2")], Some((4,5))));
        s.eac3to_true_peak = None;
        assert_eq!(eac_audio_flags(&s, "flac", "flac"), (vec![String::from("-normalize")], None));
        s.eac3to_loudness = true;
        assert_eq!(eac_audio_flags(&s, "flac", "flac"), (vec![String::from("-normalize"), String::from("-loudness")], Some((4,5))));
    }
}

// Do not silently drop extra audio streams when exporting a single elementary track.
#[derive(Debug, serde::Deserialize)]
struct AudioStream {
    index: u64,
    #[serde(rename = "codec_name")]
    codec: String,
    channels: u64,
}
fn probe_audio_streams(s: &Settings, cwd: &Path, input: &Path) -> Result<Vec<AudioStream>, String> {
    let probe=Path::new(&s.tools.ffmpeg).with_file_name(if cfg!(windows) {"ffprobe.exe"} else {"ffprobe"});
    let out=cmd(&probe.to_string_lossy(),cwd)?.args(["-v","error","-select_streams","a","-show_entries","stream=index,codec_name,channels","-of","json"]).arg(input).output().map_err(|e|e.to_string())?;
    if !out.status.success(){return Err("FFprobe: не удалось прочитать аудиопотоки".into());}
    #[derive(serde::Deserialize)]
    struct Streams { streams: Vec<AudioStream> }
    let parsed: Streams = serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())?;
    Ok(parsed.streams)
}
fn delay_audio_streams(s: &Settings, cwd: &Path, input: &Path) -> Result<Vec<(String,u64)>,String> {
    Ok(probe_audio_streams(s,cwd,input)?.into_iter().map(|x| (x.codec,x.channels)).collect())
}
fn dolby_decode_flags(s: &Settings, stream: &AudioStream) -> Result<Vec<String>, String> {
    match stream.codec.as_str() {
        "ac3" | "eac3" => Ok(vec![
            format!("-drc_scale:{}", stream.index), (if s.eac3to_allow_drc {"1"} else {"0"}).into(),
            format!("-target_level:{}", stream.index), (if s.eac3to_apply_dialnorm {"-31"} else {"0"}).into(),
        ]),
        "truehd" if s.eac3to_apply_dialnorm => Err("FFmpeg: применение DialNorm для TrueHD не поддерживается этим режимом. Отключите применение DialNorm или предварительно декодируйте через eac3to 4.01+.".into()),
        _ => Ok(Vec::new()),
    }
}
// Only for actual audio decoding. Stream-specific options must precede -i;
// demuxing, remuxing and packet-copy paths never call this helper.
pub(crate) fn ffmpeg_dolby_input(c: &mut Command, s: &Settings, cwd: &Path, input: &Path, all_audio: bool, log: &Log) -> Result<(), String> {
    let streams = probe_audio_streams(s,cwd,input)?;
    for stream in streams.iter().take(if all_audio {usize::MAX} else {1}) {
        let flags = dolby_decode_flags(s, stream)?;
        if !flags.is_empty() {
            log(format!("FFmpeg: Dolby {} #{}: {}",stream.codec,stream.index,flags.join(" ")),false);
            c.args(flags);
        }
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn dolby_decode_options_are_stream_specific() {
    let mut s = Settings::default();
    let mut stream = AudioStream {index: 3, codec: "eac3".into(), channels: 6};
    assert_eq!(dolby_decode_flags(&s,&stream).unwrap(), ["-drc_scale:3","0","-target_level:3","0"]);
    s.eac3to_apply_dialnorm = true;
    s.eac3to_allow_drc = true;
    assert_eq!(dolby_decode_flags(&s,&stream).unwrap(), ["-drc_scale:3","1","-target_level:3","-31"]);
    stream.codec = "aac".into();
    assert!(dolby_decode_flags(&s,&stream).unwrap().is_empty());
    stream.codec = "truehd".into();
    assert!(dolby_decode_flags(&s,&stream).is_err());
}
fn pipe(
    task: &Task,
    temp: &Path,
    s: &Settings,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    let cwd = temp.parent().ok_or("Некорректный выходной путь")?;
    if delay_audio_streams(s,cwd,&task.input)?.len()!=1 {
        return Err("QAAC: требуется один аудиопоток; извлеките нужную дорожку".into());
    }
    let mut ff = cmd(&s.tools.ffmpeg, cwd)?;
    ffmpeg_input(&mut ff, task, s, cwd, log)?;
    ff.args(["-c:a", "pcm_s24le", "-f", "wav", "pipe:1"]);
    let mut qaac = cmd(&s.tools.qaac, cwd)?;
    qaac.args([
        "--tvbr",
        &s.qaac_quality.to_string(),
        "--quality",
        &s.qaac_encoder_quality.to_string(),
        "--ignorelength",
        "-",
        "-o",
    ])
    .arg(temp);
    run_pipeline(ff, qaac, "Не удалось открыть поток WAV", cancel, log)
}
// Connect FFmpeg stdout directly to QAAC, reap both children on every failure path.
pub(crate) fn run_pipeline(
    mut ff: Command,
    mut qaac: Command,
    missing_stream: &str,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    let mut producer = ff.spawn().map_err(|e| e.to_string())?;
    let Some(output) = producer.stdout.take() else {
        kill(&mut producer);
        return Err(missing_stream.into());
    };
    qaac.stdin(Stdio::from(output));
    let mut threads = collect(&mut producer, "FFmpeg", log);
    let spawned = qaac.spawn();
    // Command retains the pipe handle; release it so an early consumer exit unblocks FFmpeg.
    drop(qaac);
    let mut consumer = match spawned {
        Ok(c) => c,
        Err(e) => {
            kill(&mut producer);
            for r in threads {
                let _ = r.join();
            }
            return Err(e.to_string());
        }
    };
    threads.extend(collect(&mut consumer, "QAAC", log));
    let status = wait(&mut [&mut producer, &mut consumer], cancel);
    for r in threads {
        let _ = r.join();
    }
    status.map(|_| ())
}
pub(crate) fn publish(temp: &Path, output: &Path) -> Result<(), String> {
    let size = fs::metadata(temp)
        .map_err(|e| format!("Выходной файл не создан: {e}"))?
        .len();
    if size == 0 {
        return Err("Результат пуст".into());
    }
    if fs::hard_link(temp, output).is_ok() {
        return Ok(());
    }
    // Filesystems without hardlinks: create_new guarantees no overwrite.
    let mut dest = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| format!("Не удалось создать результат (возможно, уже существует): {e}"))?;
    let result = (|| {
        let mut src = fs::File::open(temp)?;
        io::copy(&mut src, &mut dest)?;
        dest.sync_all()
    })();
    drop(dest);
    if let Err(e) = result {
        let _ = fs::remove_file(output);
        return Err(e.to_string());
    }
    Ok(())
}
pub(crate) fn execute(
    task: &Task,
    settings: &Settings,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    settings.validate()?;
    if task.output.exists() {
        return Err("Результат уже существует".into());
    }
    let parent = task.output.parent().ok_or("Некорректный выходной путь")?;
    let folder = tempfile::Builder::new()
        .prefix(".dub-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    let ext = task.output.extension().unwrap_or_default();
    let temp: PathBuf = folder.path().join("result").with_extension(ext);
    match task.engine {
        Engine::Copy => {
            fs::copy(&task.input, &temp).map_err(|e| e.to_string())?;
        }
        Engine::Eac3to => {
            let mut c = cmd(&settings.tools.eac3to, folder.path())?;
            eac_path(&mut c, &task.input);
            eac_path(&mut c, &temp);
            c.arg(format!("{:+}ms", task.delay)).arg("-progressnumbers");
            eac_audio_options(&mut c, settings, &task.input, &temp, log)?;
            single(c, "eac3to", cancel, log)?;
        }
        Engine::Ffmpeg => {
            let mut c = cmd(&settings.tools.ffmpeg, folder.path())?;
            ffmpeg_input(&mut c, task, settings, folder.path(), log)?;
            match ext.to_string_lossy().to_ascii_lowercase().as_str() {
                "mp3" => { c.args(["-c:a", "libmp3lame", "-q:a", &settings.mp3_quality.to_string()]); }
                "aac" => { c.args(["-c:a", "aac", "-b:a", &format!("{}k", settings.ffmpeg_bitrate)]); }
                "mka" => { c.args(["-c:a", "flac"]); }
                "opus" => { c.args(["-c:a", "libopus", "-b:a", &format!("{}k", settings.ffmpeg_bitrate)]); }
                "ogg" => {
                    let tracks=delay_audio_streams(settings,folder.path(),&task.input)?;
                    if tracks.len()!=1 {return Err("OGG содержит несколько аудиопотоков".into());}
                    match tracks[0].0.as_str() {
                        "opus" => { c.args(["-c:a","libopus","-b:a",&format!("{}k",settings.ffmpeg_bitrate)]); },
                        "vorbis" => { c.args(["-c:a","libvorbis","-q:a",&settings.vorbis_quality.to_string()]); },
                        _ => return Err("OGG: неподдерживаемый аудиокодек".into())
                    }
                }
                "ac3" => {
                    let tracks=delay_audio_streams(settings,folder.path(),&task.input)?;
                    if tracks.len()!=1 {return Err("AC3: требуется один аудиопоток".into());}
                    let bitrate=match tracks[0].1 {1=>192,2=>384,3..=6=>640,_=>return Err("AC3: не более 6 каналов; автоматическое сведение отключено".into())};
                    c.args(["-c:a","ac3","-dialnorm","-31","-b:a",&format!("{bitrate}k")]);
                }
                _ => return Err("Неподдерживаемый формат FFmpeg для задержки".into()),
            }
            c.arg(&temp);
            single(c, "FFmpeg", cancel, log)?;
        }
        Engine::RawAac => raw_aac_delay(task,&temp,settings,cancel,log)?,
        Engine::RawMp3 => raw_mp3_delay(task,&temp,settings,cancel,log)?,
        Engine::Qaac => pipe(task, &temp, settings, cancel, log)?,
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Отменено".into());
    }
    publish(&temp, &task.output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires installed FFmpeg and FFprobe"]
    fn batch_ffmpeg_formats_and_ac3(){
        let s=Settings::for_tool_tests();let d=tempfile::tempdir().unwrap();
        let log:Log=Arc::new(|_,_|{});
        for (src_ext,codec,out_ext) in [("aac","aac","aac"),("mka","flac","mka"),("ogg","libvorbis","ogg"),("ogg","libopus","ogg"),("opus","libopus","ac3")]{
            let src=d.path().join(format!("{codec}.{src_ext}"));let output=d.path().join(format!("{codec}-new.{out_ext}"));
            let mut c=cmd(&s.tools.ffmpeg,d.path()).unwrap();
            assert!(c.args(["-f","lavfi","-i","anoisesrc=r=48000","-t","1","-ac","2","-c:a",codec]).arg(&src).output().unwrap().status.success());
            let task=Task{input:src.clone(),output:output.clone(),folder:String::new(),name:String::new(),delay:-100,engine:Engine::Ffmpeg,warning:None};
            execute(&task,&s,&AtomicBool::new(false),&log).unwrap();
            assert!(output.metadata().unwrap().len()>0);
        }
    }
    #[test]
    #[ignore = "requires installed FFmpeg and FFprobe"]
    fn raw_aac_roundtrip_keeps_original_frames() {
        let s=Settings::for_tool_tests();
        let d=tempfile::tempdir().unwrap();
        let src=d.path().join("test ! +.aac");
        let mut c=cmd(&s.tools.ffmpeg,d.path()).unwrap();
        assert!(c.args(["-f","lavfi","-i","anoisesrc=r=48000","-t","1","-c:a","aac","-ac","2","-f","adts"]).arg(&src).output().unwrap().status.success());
        let original=fs::read(&src).unwrap();
        let mut input=original.as_slice();let mut frames=Vec::new();
        while let Some((_,f))=adts_frame(&mut input).unwrap(){frames.push(f);}
        let log:Log=Arc::new(|_,_|{});
        for delay in [-64,64] {
            let dest=d.path().join(format!("{delay}.aac"));
            let t=Task{input:src.clone(),output:dest.clone(),folder:String::new(),name:String::new(),delay,engine:Engine::RawAac,warning:None};
            execute(&t,&s,&AtomicBool::new(false),&log).unwrap();
            let b=fs::read(dest).unwrap();
            if delay<0{assert_eq!(b,frames[3..].concat());}
            else{assert!(b.ends_with(&original));}
        }
        assert_eq!(fs::read(src).unwrap(),original);
    }
    #[test]
    #[ignore = "requires FFmpeg"]
    fn raw_mp3_roundtrip_keeps_audio_frames() {
        let s=Settings::for_tool_tests();
        let d=tempfile::tempdir().unwrap();
        let src=d.path().join("test ! +.mp3");
        let mut c=cmd(&s.tools.ffmpeg,d.path()).unwrap();
        assert!(c.args(["-f","lavfi","-i","anoisesrc=r=48000","-t","1","-c:a","libmp3lame","-ac","2","-reservoir","0"]).arg(&src).output().unwrap().status.success());
        let original=fs::read(&src).unwrap();
        let mut r=io::Cursor::new(&original);let limit=mp3_bounds(&mut r).unwrap();let mut frames=Vec::new();
        while let Some(f)=mp3_frame(&mut r,limit).unwrap(){if !f.metadata{frames.push(f.bytes);}}
        let log:Log=Arc::new(|_,_|{});
        for delay in [-72,72] {
            let dest=d.path().join(format!("{delay}.mp3"));
            let t=Task{input:src.clone(),output:dest.clone(),folder:String::new(),name:String::new(),delay,engine:Engine::RawMp3,warning:None};
            execute(&t,&s,&AtomicBool::new(false),&log).unwrap();
            let b=fs::read(&dest).unwrap();
            if delay<0{assert_eq!(b,frames[3..].concat());}
            else{assert!(b.ends_with(&frames.concat()));}
            let mut probe=cmd(&s.tools.ffmpeg,d.path()).unwrap();
            assert!(probe.args(["-v","error","-xerror","-i"]).arg(&dest).args(["-f","null","-"]).output().unwrap().status.success());
        }
        assert_eq!(fs::read(src).unwrap(),original);
    }
    #[test]
    #[ignore = "requires installed FFmpeg and FFprobe"]
    fn batch_mp3_reservoir_stream_copy_fallback() {
        let s=Settings::for_tool_tests();
        let d=tempfile::tempdir().unwrap();
        let sub=d.path().join("-1025");fs::create_dir(&sub).unwrap();
        let src=sub.join("_[Тест] episode 01 ! +.mp3");
        let mut c=cmd(&s.tools.ffmpeg,d.path()).unwrap();
        assert!(c.args(["-f","lavfi","-i","anoisesrc=r=48000:seed=17","-t","5","-ac","2","-c:a","libmp3lame","-q:a","0"]).arg(&src).output().unwrap().status.success());
        let original=fs::read(&src).unwrap();
        let plan=crate::model::scan_with_mode(d.path(),"lossless").unwrap();
        assert_eq!(plan.tasks.len(),1);
        let task=&plan.tasks[0];assert_eq!(task.delay,-1025);assert!(task.warning.is_none());
        assert_eq!(task.output,d.path().join("_[Тест] episode 01 ! +-new.mp3"));
        let messages=Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let captured=messages.clone();let log:Log=Arc::new(move |m,_|captured.lock().unwrap().push(m));
        let cancel=AtomicBool::new(false);
        let strict=raw_mp3_strict_delay(task,&d.path().join("strict.mp3"),&s,&cancel,&log);
        assert!(strict.as_ref().is_err_and(|e|e.contains("no independent frame")),"{strict:?}");
        execute(task,&s,&cancel,&log).unwrap();
        assert!(messages.lock().unwrap().iter().any(|m|m.contains("FFmpeg stream copy fallback")));
        let result=fs::read(&task.output).unwrap();assert_eq!(fs::read(&src).unwrap(),original);
        // Verify exact compressed audio-frame bytes against the original suffix,
        // ignoring regenerated MP3 metadata. No lossy encoding has occurred.
        fn frames(bytes:&[u8])->Vec<Vec<u8>>{
            let mut r=io::Cursor::new(bytes);let limit=mp3_bounds(&mut r).unwrap();
            let mut packets=Vec::new();while let Some(f)=mp3_frame(&mut r,limit).unwrap(){if !f.metadata{packets.push(f.bytes);}}packets
        }
        let input_frames=frames(&original);let output_frames=frames(&result);
        assert!(!output_frames.is_empty() && input_frames.ends_with(&output_frames));
        let trimmed=(input_frames.len()-output_frames.len()) as i64*24;
        assert!((trimmed-1025).abs()<=48,"trimmed {trimmed} ms");
        assert!(execute(task,&s,&cancel,&log).is_err());
        assert_eq!(fs::read(&task.output).unwrap(),result);
    }
    #[test]
    fn copy_preserves_source_and_never_overwrites_result() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("source.flac");
        let output = root.path().join("source-new.flac");
        fs::write(&input, b"test audio payload").unwrap();
        let task = Task {
            input: input.clone(),
            output: output.clone(),
            folder: "0".into(),
            name: "source.flac".into(),
            delay: 0,
            engine: Engine::Copy,
            warning: None,
        };
        let log: Log = Arc::new(|_, _| {});
        let cancel = AtomicBool::new(false);
        execute(&task, &Settings::default(), &cancel, &log).unwrap();
        assert_eq!(fs::read(&output).unwrap(), fs::read(&input).unwrap());
        fs::write(&input, b"new source payload").unwrap();
        assert!(execute(&task, &Settings::default(), &cancel, &log).is_err());
        assert_eq!(fs::read(&output).unwrap(), b"test audio payload");
    }

    #[test]
    fn cancelled_copy_does_not_publish() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("source.flac");
        let output = root.path().join("source-new.flac");
        fs::write(&input, b"test audio payload").unwrap();
        let task = Task {
            input,
            output: output.clone(),
            folder: "0".into(),
            name: "source.flac".into(),
            delay: 0,
            engine: Engine::Copy,
            warning: None,
        };
        let log: Log = Arc::new(|_, _| {});
        assert!(execute(&task, &Settings::default(), &AtomicBool::new(true), &log).is_err());
        assert!(!output.exists());
    }

    #[test]
    #[ignore = "requires the locally installed FFmpeg executable"]
    fn ffmpeg_delay_smoke() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("source ! +.mp3");
        let mut settings = Settings::default();
        if let Ok(path) = std::env::var("DUB_TEST_FFMPEG") {
            settings.tools.ffmpeg = path;
        }
        let status = Command::new(&settings.tools.ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:a",
                "libmp3lame",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(status.success());
        for (delay, expected) in [(200, 1.2), (-100, 0.9)] {
            let output = root.path().join(format!("source ! +{delay}-new.mp3"));
            let task = Task {
                input: input.clone(),
                output: output.clone(),
                folder: format!("{delay:+}"),
                name: "source ! +.mp3".into(),
                delay,
                engine: Engine::Ffmpeg,
                warning: None,
            };
            let log: Log = Arc::new(|message, _| eprintln!("{message}"));
            execute(&task, &settings, &AtomicBool::new(false), &log).unwrap();
            assert!(fs::metadata(&output).unwrap().len() > 0);
            assert!(input.exists());
            let probe = Path::new(&settings.tools.ffmpeg).with_file_name(if cfg!(windows) {
                "ffprobe.exe"
            } else {
                "ffprobe"
            });
            let data = Command::new(probe)
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "format=duration",
                    "-of",
                    "default=noprint_wrappers=1:nokey=1",
                ])
                .arg(&output)
                .output()
                .unwrap();
            assert!(data.status.success());
            let duration: f64 = String::from_utf8(data.stdout)
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            assert!(
                (duration - expected).abs() < 0.08,
                "unexpected duration: {duration}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn pipeline_success_failure_and_cancel() {
        fn producer() -> Command {
            let mut c = Command::new("printf");
            c.arg("synthetic PCM")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            c
        }
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("payload");
        let log: Log = Arc::new(|_, _| {});
        let consumer = || {
            let mut c = Command::new("cat");
            c.stdout(fs::File::create(&output).unwrap())
                .stderr(Stdio::piped());
            c
        };
        let cancel = AtomicBool::new(false);
        run_pipeline(producer(), consumer(), "missing", &cancel, &log).unwrap();
        assert_eq!(fs::read(&output).unwrap(), b"synthetic PCM");
        assert!(run_pipeline(
            producer(),
            Command::new(dir.path().join("nonexistent")),
            "missing",
            &cancel,
            &log
        )
        .is_err());
        let mut missing = Command::new("true");
        missing.stdout(Stdio::null());
        assert_eq!(
            run_pipeline(missing, consumer(), "missing", &cancel, &log).unwrap_err(),
            "missing"
        );
        let mut fail = Command::new("false");
        fail.stdout(Stdio::piped()).stderr(Stdio::piped());
        assert!(run_pipeline(fail, consumer(), "missing", &cancel, &log)
            .unwrap_err()
            .contains("Код завершения"));
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            run_pipeline(producer(), consumer(), "missing", &cancel, &log).unwrap_err(),
            "Отменено"
        );
    }

    #[cfg(unix)]
    #[test]
    fn pipeline_early_consumer_exit_unblocks_producer() {
        let mut producer = Command::new("yes");
        producer.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut consumer = Command::new("head");
        consumer
            .args(["-c", "1"])
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&cancel);
        // Bound the test even if the pipe handle is accidentally retained again.
        let (finished, watchdog) = std::sync::mpsc::channel::<()>();
        let thread = thread::spawn(move || {
            if watchdog.recv_timeout(Duration::from_secs(3)).is_err() {
                stop.store(true, Ordering::Relaxed);
            }
        });
        let log: Log = Arc::new(|_, _| {});
        let result = run_pipeline(producer, consumer, "missing", &cancel, &log);
        let _ = finished.send(());
        thread.join().unwrap();
        assert!(result.unwrap_err().contains("Код завершения"));
        assert!(!cancel.load(Ordering::Relaxed), "pipeline did not unblock");
    }

    #[test]
    #[ignore = "requires locally installed FFmpeg and QAAC executables"]
    fn qaac_pipe_smoke() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("source ! +.m4a");
        let output = root.path().join("source ! +-new.m4a");
        let settings = Settings::for_tool_tests();
        let status = Command::new(&settings.tools.ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:a",
                "aac",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(status.success());
        let task = Task {
            input,
            output: output.clone(),
            folder: "-100".into(),
            name: "source ! +.m4a".into(),
            delay: -100,
            engine: Engine::Qaac,
            warning: None,
        };
        let log: Log = Arc::new(|message, _| eprintln!("{message}"));
        execute(&task, &settings, &AtomicBool::new(false), &log).unwrap();
        assert!(fs::metadata(&output).unwrap().len() > 0);
        let probe = Path::new(&settings.tools.ffmpeg).with_file_name("ffprobe.exe");
        let data = Command::new(probe)
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "default=noprint_wrappers=1:nokey=1",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(data.status.success());
        let duration: f64 = String::from_utf8(data.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(
            (duration - 0.9).abs() < 0.08,
            "unexpected duration: {duration}"
        );
    }
}
