use crate::config::{AppConfig, BuiltInSound, CustomSoundEntry, SoundChoice};
use rodio::{Decoder, Source};
use std::fs::{self, File};
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread;
use uuid::Uuid;

const DEFAULT_SOUND_MP3: &[u8] = include_bytes!("../assets/default_notify.mp3");
const SUNHOP_SOUND_MP3: &[u8] = include_bytes!("../assets/sunhop.mp3");

fn builtin_bytes(sound: BuiltInSound) -> &'static [u8] {
    match sound {
        BuiltInSound::DefaultChime => DEFAULT_SOUND_MP3,
        BuiltInSound::SunHop => SUNHOP_SOUND_MP3,
    }
}

enum AudioCmd {
    PlayBuiltIn { sound: BuiltInSound, volume: f32 },
    PlayFile { path: PathBuf, volume: f32 },
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: Sender<AudioCmd>,
}

/// Encodes interleaved f32 samples in [-1.0, 1.0] into a standard 16-bit PCM WAV byte buffer.
fn encode_wav_i16(samples: &[f32], channels: u16, sample_rate: u32, volume: f32) -> Vec<u8> {
    let vol = volume.clamp(0.0, 1.0);
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let byte_rate = sample_rate * (channels as u32) * 2;
    let block_align = channels * 2;

    let mut buf = Vec::with_capacity(44 + samples.len() * 2);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        let scaled = (s * vol).clamp(-1.0, 1.0);
        let i = (scaled * 32767.0) as i16;
        buf.extend_from_slice(&i.to_le_bytes());
    }
    buf
}

fn decode_bytes_to_wav(bytes: &'static [u8], volume: f32) -> Option<Vec<u8>> {
    let decoder = Decoder::new(Cursor::new(bytes)).ok()?;
    let channels = decoder.channels().max(1);
    let sample_rate = decoder.sample_rate().max(8000);
    let max_samples = (sample_rate as usize) * (channels as usize) * 20;
    let pcm: Vec<f32> = decoder.convert_samples::<f32>().take(max_samples).collect();
    if pcm.is_empty() {
        return None;
    }
    Some(encode_wav_i16(&pcm, channels, sample_rate, volume))
}

fn decode_custom_file_to_wav(path: &Path, volume: f32) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let decoder = Decoder::new(BufReader::new(file)).ok()?;
    let channels = decoder.channels().max(1);
    let sample_rate = decoder.sample_rate().max(8000);
    let max_samples = (sample_rate as usize) * (channels as usize) * 20;
    let pcm: Vec<f32> = decoder.convert_samples::<f32>().take(max_samples).collect();
    if pcm.is_empty() {
        return None;
    }
    Some(encode_wav_i16(&pcm, channels, sample_rate, volume))
}

#[cfg(windows)]
unsafe fn play_wav_memory_win(wav_holder: &mut Vec<u8>, new_wav: Vec<u8>) {
    use windows_sys::Win32::Media::Audio::{
        PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, SND_PURGE,
    };
    PlaySoundW(std::ptr::null(), std::ptr::null_mut(), SND_PURGE);
    *wav_holder = new_wav;
    if !wav_holder.is_empty() {
        PlaySoundW(
            wav_holder.as_ptr() as *const u16,
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        thread::spawn(move || {
            #[cfg(windows)]
            let mut active_wav: Vec<u8> = Vec::new();

            #[cfg(not(windows))]
            let mut stream_bundle = rodio::OutputStream::try_default().ok();
            #[cfg(not(windows))]
            let mut active_sink: Option<rodio::Sink> = None;

            while let Ok(cmd) = rx.recv() {
                #[cfg(windows)]
                {
                    let wav = match cmd {
                        AudioCmd::PlayBuiltIn { sound, volume } => {
                            decode_bytes_to_wav(builtin_bytes(sound), volume).unwrap_or_default()
                        }
                        AudioCmd::PlayFile { path, volume } => {
                            decode_custom_file_to_wav(&path, volume)
                                .or_else(|| decode_bytes_to_wav(DEFAULT_SOUND_MP3, volume))
                                .unwrap_or_default()
                        }
                    };
                    unsafe {
                        play_wav_memory_win(&mut active_wav, wav);
                    }
                }

                #[cfg(not(windows))]
                {
                    if stream_bundle.is_none() {
                        stream_bundle = rodio::OutputStream::try_default().ok();
                    }
                    let Some((_, ref handle)) = stream_bundle else {
                        continue;
                    };
                    if let Some(prev) = active_sink.take() {
                        prev.stop();
                    }
                    let Ok(sink) = rodio::Sink::try_new(handle) else {
                        stream_bundle = None;
                        continue;
                    };
                    match cmd {
                        AudioCmd::PlayBuiltIn { sound, volume } => {
                            if let Ok(src) = Decoder::new(Cursor::new(builtin_bytes(sound))) {
                                sink.set_volume(volume.clamp(0.0, 1.0));
                                sink.append(src);
                                sink.play();
                                active_sink = Some(sink);
                            }
                        }
                        AudioCmd::PlayFile { path, volume } => {
                            if let Ok(file) = File::open(&path) {
                                if let Ok(src) = Decoder::new(BufReader::new(file)) {
                                    sink.set_volume(volume.clamp(0.0, 1.0));
                                    sink.append(src);
                                    sink.play();
                                    active_sink = Some(sink);
                                    continue;
                                }
                            }
                            if let Ok(src) = Decoder::new(Cursor::new(DEFAULT_SOUND_MP3)) {
                                sink.set_volume(volume.clamp(0.0, 1.0));
                                sink.append(src);
                                sink.play();
                                active_sink = Some(sink);
                            }
                        }
                    }
                }
            }
        });

        Self { tx }
    }

    pub fn play_choice(&self, choice: &SoundChoice, config: &AppConfig) {
        if config.muted || config.volume <= 0.001 {
            return;
        }
        self.play_choice_force(choice, config, config.volume);
    }

    pub fn play_choice_force(&self, choice: &SoundChoice, config: &AppConfig, volume: f32) {
        match choice {
            SoundChoice::Silent => {}
            SoundChoice::BuiltIn(sound) => {
                let _ = self.tx.send(AudioCmd::PlayBuiltIn {
                    sound: *sound,
                    volume,
                });
            }
            SoundChoice::Custom { id } => {
                if let Some(path) = config.resolve_sound_path(id) {
                    let _ = self.tx.send(AudioCmd::PlayFile { path, volume });
                } else {
                    let _ = self.tx.send(AudioCmd::PlayBuiltIn {
                        sound: BuiltInSound::DefaultChime,
                        volume,
                    });
                }
            }
        }
    }

    pub fn play_break_finished(&self, config: &AppConfig) {
        self.play_choice(&config.sound, config);
    }
}

pub fn pick_and_import_custom_sound(
    lang: crate::i18n::Language,
) -> Result<Option<CustomSoundEntry>, String> {
    let s = crate::i18n::t(lang);
    let picked = rfd::FileDialog::new()
        .set_title(s.audio_dialog_title)
        .add_filter(s.audio_dialog_filter, &["wav", "mp3", "ogg", "flac"])
        .pick_file();

    let Some(src_path) = picked else {
        return Ok(None);
    };

    // Validate decodability before saving
    let file = File::open(&src_path).map_err(|e| format!("{}: {e}", s.audio_err_open))?;
    Decoder::new(BufReader::new(file))
        .map_err(|e| format!("{}: {e}", s.audio_err_decode))?;

    let display_name = src_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(s.audio_default_name)
        .to_string();

    let ext = src_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("wav");

    let id = Uuid::new_v4().to_string();
    let sounds_dir = AppConfig::sounds_dir();
    fs::create_dir_all(&sounds_dir).map_err(|e| format!("{}: {e}", s.audio_err_mkdir))?;
    let dest_path = sounds_dir.join(format!("{}.{}", id, ext));

    fs::copy(&src_path, &dest_path).map_err(|e| format!("{}: {e}", s.audio_err_copy))?;

    Ok(Some(CustomSoundEntry {
        id,
        name: display_name,
        path: dest_path,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_builtin_sounds_decode_to_valid_wav() {
        for sound in BuiltInSound::ALL {
            let wav = decode_bytes_to_wav(builtin_bytes(sound), 0.85)
                .expect("embedded sound should decode cleanly");
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert!(wav.len() > 20_000, "decoded WAV for {:?} should contain audio data", sound);
        }
    }
}
