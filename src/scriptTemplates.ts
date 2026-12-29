import removeAudio from './bat/remove_audio.bat?raw';
// Reference recipes: the app executes validated Rust commands, never these BATs.
const recipes: Record<string,{source:string;lines:string}> = {
 delay:{source:'ea3to_new_all_symbol*.bat',lines:'rem Example: folder +120, file track.flac. Set signed delay in ms.\nrem WAV/FLAC/AC3/E-AC3/DTS: eac3to; AAC/MKA/MP3/OGG/Opus: FFmpeg; M4A: FFmpeg + QAAC.\neac3to.exe "%~1" "%~2" +120ms -progressnumbers\nrem AAC example (re-encode): ffmpeg.exe -n -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a aac -b:a 256k "%~2"\nrem OGG: ffmpeg.exe -n -i "%~1" -map 0:a:0 -af "atrim=start=0.550,asetpts=PTS-STARTPTS" -c:a libvorbis -q:a 8 "%~2"\nrem MKA: ffmpeg.exe -n -i "%~1" -map 0:a -af "adelay=120:all=1" -c:a flac "%~2"\nrem AC3 stereo: ffmpeg.exe -n -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a ac3 -b:a 384k "%~2"\nrem QAAC: ffmpeg.exe -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a pcm_s24le -f wav - ^| qaac64.exe --tvbr 91 --ignorelength - -o "%~2"\nrem ADTS packet mode is implemented in Rust, with frame and profile validation.'},
 delay_native:{source:'eac3to delay',lines:'rem WAV/W64/FLAC/AC3/E-AC3/DTS only; whole frames for compressed streams.\neac3to.exe "%~1" "%~2" +120ms -progressnumbers'},
 delay_lossless:{source:'Native eac3to + raw AAC/MP3',lines:'rem Automatic no-lossy-reencoding mode is implemented in Rust.\nrem For native formats see delay_native; for AAC-LC and MP3 see delay_packet.\nrem Use DUB Workbench for mixed folders, validation and safe publishing.\nexit /b 2'},
 delay_packet:{source:'AAC-LC ADTS and MP3 packet shifting',lines:'rem Frame validation and bit reservoir checks are implemented in Rust.\nrem Do not use -itsoffset for raw files. Use DUB Workbench to preserve source packets.\nexit /b 2'},
 delay_recode:{source:'FFmpeg delay re-encoding',lines:'rem Example AAC; for MP3 use libmp3lame, OGG libvorbis/libopus, MKA flac, M4A QAAC.\nffmpeg.exe -n -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a aac -b:a 256k "%~2"'},
 delay_qaac:{source:'FFmpeg + QAAC delay',lines:'ffmpeg.exe -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a pcm_s24le -f wav - ^| qaac64.exe --tvbr 91 --ignorelength - -o "%~2"'},
 delay_ac3:{source:'FFmpeg AC3 delay',lines:'rem Stereo example; mono 192k, 3-6 channels 640k.\nffmpeg.exe -n -i "%~1" -map 0:a:0 -af "adelay=120:all=1" -c:a ac3 -b:a 384k "%~2"'},
 manual_delay:{source:'eac3to_any+delay.bat',lines:'rem eac3to example +/-1000ms; zero delay is a copy.\neac3to.exe "%~1" "%~2" +1000ms -progressnumbers'},
 edit:{source:'ea3to_cute.bat',lines:'rem Positive inserts/loops; negative cuts at the chosen timestamp.\neac3to.exe "%~1" "%~2" -edit=0:00:01.000,+1000ms -progressnumbers'},
 folders:{source:'folders.bat',lines:'rem Usage: folders.bat "destination" "delays.txt"\nrem Each approved line should contain one signed integer (e.g. +120).\nrem Example of one directory; Rust validates/deduplicates entire TXT list.\nmkdir "%~1\\+120"'},
 collect:{source:'-new_move.bat',lines:'rem Copy first; delete original ONLY after verified copy (Rust uses no-overwrite publishing).\nrem This reference only copies and never deletes the source.\ncopy /-Y "%~1" "%~2"'},
 fps:{source:'23 to 24*.bat',lines:'eac3to.exe "%~1" "%~2" -changeTo24.000 -23.976 -progressnumbers'},
 convert:{source:'any_to_mkv.bat / any_to_mka_sound.bat / mkv_to_mp4.bat / QAAC / AAC / AC3 / ffmpeg_200Kbps.bat',lines:'rem Choose one matching command. MKV remux default:\nmkvmerge.exe -o "%~2" "%~1"\nrem MKA: mkvmerge.exe -o "%~2" --no-video --no-subtitles --no-attachments --no-buttons "%~1"\nrem MP4: ffmpeg.exe -n -i "%~1" -map 0:v? -map 0:a? -c copy -movflags +faststart "%~2"\nrem AAC (200 kbps example): ffmpeg.exe -n -i "%~1" -map 0:a:0 -vn -sn -dn -c:a aac -b:a 200k "%~2"\nrem AC3: ffmpeg.exe -n -i "%~1" -map 0:a:0 -vn -sn -dn -c:a ac3 -b:a 256k "%~2"\nrem QAAC TVBR: ffmpeg.exe -i "%~1" -map 0:a:0 -f wav -c:a pcm_s24le - ^| qaac64.exe --tvbr 91 --ignorelength - -o "%~2"'},
 tags:{source:'add_metadata.bat',lines:'rem Supply tags.xml with Encoding settings to apply; copy source first.\ncopy /-Y "%~1" "%~2" || exit /b 1\nmkvpropedit.exe "%~2" --tags "track:v1:tags.xml"'},
 clear_tags:{source:'clear_metadata.bat',lines:'mkvmerge.exe -o "%~2" --no-global-tags --no-track-tags --disable-track-statistics-tags "%~1"'},
 attachments:{source:'del_attachments.bat',lines:'mkvmerge.exe -o "%~2" --no-attachments "%~1"'},
 crc:{source:'remove_crc.bat',lines:'ffmpeg.exe -n -i "%~1" -map 0 -c copy -f matroska -write_crc32 0 "%~2"'},
 rename:{source:'rename_bat_one.bat / rename_bat_multy_simple.bat',lines:'copy /-Y "%~1" "%~2" || exit /b 1\nmkvpropedit.exe "%~2" --edit track:a1 --set "name=Original"'},
 flags:{source:'Default_flag_mkv.bat',lines:'copy /-Y "%~1" "%~2" || exit /b 1\nmkvpropedit.exe "%~2" --edit track:2 --set flag-default=1'},
 tracks:{source:'Orders_mkv+dafault_sound_v*.bat',lines:'rem IDs from mkvmerge -J; adjust for your video.\nmkvmerge.exe -o "%~2" --track-order 0:0,0:1 --language 1:rus --default-track-flag 1:1 "%~1"'},
 import:{source:'importing audio to video folder v4.bat',lines:'rem Third argument is external audio. Rust matches by filename.\nmkvmerge.exe -o "%~2" "%~1" --no-video --no-subtitles --no-attachments --language 0:rus --default-track-flag 0:1 "%~3"'},
 encode:{source:'Hevc_nvec.bat',lines:'rem HEVC Main10 example; H264 and balanced presets also available in Rust.\nffmpeg.exe -n -i "%~1" -map 0 -c copy -c:v hevc_nvenc -preset p7 -tune hq -rc vbr -cq 15 -profile:v main10 -pix_fmt p010le -spatial-aq 1 -temporal-aq 1 "%~2"'},
 mux:{source:'MKV Merge (Rust implementation)',lines:'rem Export a prepared job as JSON in the MKV Merge queue.\nrem Usage: mux.bat "options.json"\nmkvmerge.exe "@%~1"'}
};
export function batFor(kind:string){
 if(kind==='remove_audio')return removeAudio.replace(/\r?\n/g,'\r\n');
 const recipe=recipes[kind];if(!recipe)throw new Error('Нет справочного скрипта');
 const checks=kind==='mux'?'if "%~1"=="" exit /b 2':kind==='folders'?'if "%~1"=="" exit /b 2\nif not exist "%~1" exit /b 2':'if "%~1"=="" exit /b 2\nif "%~2"=="" exit /b 2\nif exist "%~2" exit /b 2';
 return ['@echo off','setlocal DisableDelayedExpansion','rem DUB Workbench - reference recipe (not the original BAT).','rem Source: '+recipe.source,'rem App uses Rust, not this BAT. Edit tool paths and sample settings before running.','rem Usage: script.bat "input" "output" [extra]',checks,recipe.lines,'exit /b %errorlevel%',''].join('\n').replace(/\n/g,'\r\n');
}
