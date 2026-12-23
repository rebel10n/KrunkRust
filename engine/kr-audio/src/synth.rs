// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real Krunker MP3 SFX decoder (symphonia) + cpal mixer with procedural fallback only for missing files
// and silent no-op fallback when no audio output device is present.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use kr_assets::tex_loader::native_assets_dir;
use kr_entity::world_types::SimSoundEvent;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::fs::File;
use std::path::Path;
use std::sync::{Arc, Mutex};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

const MAX_ACTIVE_VOICES: usize = 32;
const DEFAULT_SAMPLE_RATE: f32 = 44_100.0;

#[derive(Debug, Clone)]
struct DecodedSfx {
    samples: Arc<[f32]>,
    sample_rate: f32,
}

#[derive(Debug, Clone)]
enum VoiceKind {
    /// Real decoded Krunker MP3 sample playback.
    Sample {
        samples: Arc<[f32]>,
        cursor: f64,
        step: f64,
    },
    /// Fallback procedural gunshot when a weapon MP3 is absent.
    Gunshot {
        base_freq: f32,
        end_freq: f32,
        tone_mix: f32,
        noise_mix: f32,
        lp_alpha: f32,
    },
    /// Fallback dual-harmonic tone chime (e.g. kill chime).
    Tone {
        freq_start: f32,
        freq_end: f32,
        harmonic_ratio: f32,
        harmonic_gain: f32,
    },
}

#[derive(Debug, Clone)]
struct ActiveVoice {
    kind: VoiceKind,
    age_s: f32,
    duration_s: f32,
    gain: f32,
    phase: f32,
    phase2: f32,
    lp_state: f32,
}

impl ActiveVoice {
    fn next_sample(&mut self, dt: f32, noise: f32) -> f32 {
        match &mut self.kind {
            VoiceKind::Sample {
                samples,
                cursor,
                step,
            } => {
                let idx = *cursor as usize;
                if idx >= samples.len() {
                    self.age_s = self.duration_s;
                    return 0.0;
                }
                let s0 = samples[idx];
                let s1 = samples.get(idx + 1).copied().unwrap_or(s0);
                let frac = (*cursor - idx as f64) as f32;
                *cursor += *step;
                self.age_s += dt;
                (s0 + (s1 - s0) * frac) * self.gain
            }
            VoiceKind::Gunshot {
                base_freq,
                end_freq,
                tone_mix,
                noise_mix,
                lp_alpha,
            } => {
                let t = (self.age_s / self.duration_s.max(1e-4)).clamp(0.0, 1.0);
                self.age_s += dt;
                let freq = *base_freq + (*end_freq - *base_freq) * t.powf(0.45);
                self.phase = (self.phase + freq * dt) % 1.0;
                let tone = (self.phase * TAU).sin();
                self.lp_state += *lp_alpha * (noise - self.lp_state);
                let env_tone = (1.0 - t).powf(2.6);
                let env_noise = (1.0 - t).powf(1.9);
                (tone * *tone_mix * env_tone + self.lp_state * *noise_mix * env_noise) * self.gain
            }
            VoiceKind::Tone {
                freq_start,
                freq_end,
                harmonic_ratio,
                harmonic_gain,
            } => {
                let t = (self.age_s / self.duration_s.max(1e-4)).clamp(0.0, 1.0);
                self.age_s += dt;
                let freq = *freq_start + (*freq_end - *freq_start) * t;
                self.phase = (self.phase + freq * dt) % 1.0;
                self.phase2 = (self.phase2 + (freq * *harmonic_ratio) * dt) % 1.0;
                let attack = (t / 0.04).min(1.0);
                let decay = (1.0 - t).powf(2.0);
                let sig = (self.phase * TAU).sin() + (self.phase2 * TAU).sin() * *harmonic_gain;
                sig * attack * decay * self.gain
            }
        }
    }

    fn is_finished(&self) -> bool {
        match &self.kind {
            VoiceKind::Sample {
                samples, cursor, ..
            } => *cursor >= samples.len() as f64,
            _ => self.age_s >= self.duration_s,
        }
    }
}

/// Real MP3 SFX + fallback procedural sound mixer driven by `SimSoundEvent`.
pub struct SynthEngine {
    sample_rate: f32,
    voices: Vec<ActiveVoice>,
    sfx_cache: HashMap<String, Option<DecodedSfx>>,
    rng: u32,
}

impl SynthEngine {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(8_000.0),
            voices: Vec::with_capacity(MAX_ACTIVE_VOICES),
            sfx_cache: HashMap::new(),
            rng: 0x9E37_79B9,
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.len()
    }

    pub fn cached_sfx_count(&self) -> usize {
        self.sfx_cache.values().filter(|v| v.is_some()).count()
    }

    fn next_noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    fn push_voice(&mut self, voice: ActiveVoice) {
        if self.voices.len() >= MAX_ACTIVE_VOICES {
            self.voices.remove(0);
        }
        self.voices.push(voice);
    }

    fn load_mp3_cached(&mut self, filename: &str) -> Option<DecodedSfx> {
        if let Some(cached) = self.sfx_cache.get(filename) {
            return cached.clone();
        }
        let path = native_assets_dir().join("sound").join(filename);
        let decoded = if path.is_file() {
            decode_mp3_mono(&path)
        } else {
            None
        };
        self.sfx_cache.insert(filename.to_string(), decoded.clone());
        decoded
    }

    fn trigger_sample(&mut self, sfx: &DecodedSfx, gain: f32) {
        let step = (sfx.sample_rate as f64) / (self.sample_rate as f64);
        let duration_s = (sfx.samples.len() as f32) / sfx.sample_rate.max(1.0);
        self.push_voice(ActiveVoice {
            kind: VoiceKind::Sample {
                samples: Arc::clone(&sfx.samples),
                cursor: 0.0,
                step,
            },
            age_s: 0.0,
            duration_s,
            gain,
            phase: 0.0,
            phase2: 0.0,
            lp_state: 0.0,
        });
    }

    /// Trigger a real Krunker `.mp3` sound effect for `event`, falling back to synth only if absent.
    pub fn trigger(&mut self, event: SimSoundEvent) {
        match event {
            SimSoundEvent::Shot {
                weapon_id,
                is_local,
            } => {
                let gain = if is_local { 0.55 } else { 0.22 };
                let primary = format!("weapon_{weapon_id}.mp3");
                let alt = format!("weapon_{}.mp3", weapon_id + 1);
                if let Some(sfx) = self
                    .load_mp3_cached(&primary)
                    .or_else(|| self.load_mp3_cached(&alt))
                {
                    self.trigger_sample(&sfx, gain);
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Gunshot {
                            base_freq: 260.0,
                            end_freq: 64.0,
                            tone_mix: 0.55,
                            noise_mix: 0.85,
                            lp_alpha: 0.42,
                        },
                        age_s: 0.0,
                        duration_s: 0.14,
                        gain: gain * 0.7,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::Reload => {
                if let Some(sfx) = self
                    .load_mp3_cached("reload_1.mp3")
                    .or_else(|| self.load_mp3_cached("reload_2.mp3"))
                {
                    self.trigger_sample(&sfx, 0.48);
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Tone {
                            freq_start: 1_200.0,
                            freq_end: 880.0,
                            harmonic_ratio: 1.5,
                            harmonic_gain: 0.2,
                        },
                        age_s: 0.0,
                        duration_s: 0.12,
                        gain: 0.22,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::Hit { headshot } => {
                let file = if headshot {
                    "headshot_0.mp3"
                } else {
                    "hit_0.mp3"
                };
                if let Some(sfx) = self.load_mp3_cached(file) {
                    self.trigger_sample(&sfx, if headshot { 0.55 } else { 0.42 });
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Tone {
                            freq_start: if headshot { 1_860.0 } else { 1_320.0 },
                            freq_end: if headshot { 1_860.0 } else { 1_050.0 },
                            harmonic_ratio: 1.5,
                            harmonic_gain: 0.35,
                        },
                        age_s: 0.0,
                        duration_s: if headshot { 0.14 } else { 0.06 },
                        gain: 0.28,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::Kill => {
                if let Some(sfx) = self.load_mp3_cached("headshot_0.mp3") {
                    self.trigger_sample(&sfx, 0.48);
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Tone {
                            freq_start: 660.0,
                            freq_end: 990.0,
                            harmonic_ratio: 1.5,
                            harmonic_gain: 0.35,
                        },
                        age_s: 0.0,
                        duration_s: 0.20,
                        gain: 0.28,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::Jump => {
                if let Some(sfx) = self.load_mp3_cached("jump_0.mp3") {
                    self.trigger_sample(&sfx, 0.34);
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Tone {
                            freq_start: 170.0,
                            freq_end: 390.0,
                            harmonic_ratio: 2.0,
                            harmonic_gain: 0.1,
                        },
                        age_s: 0.0,
                        duration_s: 0.08,
                        gain: 0.14,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::Slide => {
                if let Some(sfx) = self.load_mp3_cached("slide_0.mp3") {
                    self.trigger_sample(&sfx, 0.36);
                } else {
                    self.push_voice(ActiveVoice {
                        kind: VoiceKind::Tone {
                            freq_start: 240.0,
                            freq_end: 180.0,
                            harmonic_ratio: 1.5,
                            harmonic_gain: 0.15,
                        },
                        age_s: 0.0,
                        duration_s: 0.16,
                        gain: 0.12,
                        phase: 0.0,
                        phase2: 0.0,
                        lp_state: 0.0,
                    });
                }
            }
            SimSoundEvent::SwitchWeapon => {
                self.push_voice(ActiveVoice {
                    kind: VoiceKind::Tone {
                        freq_start: 920.0,
                        freq_end: 640.0,
                        harmonic_ratio: 1.75,
                        harmonic_gain: 0.2,
                    },
                    age_s: 0.0,
                    duration_s: 0.045,
                    gain: 0.18,
                    phase: 0.0,
                    phase2: 0.0,
                    lp_state: 0.0,
                });
            }
        }
    }

    pub fn render_sample(&mut self) -> f32 {
        if self.voices.is_empty() {
            return 0.0;
        }
        let dt = 1.0 / self.sample_rate;
        let noise = self.next_noise();
        let mut mix = 0.0f32;
        for voice in &mut self.voices {
            mix += voice.next_sample(dt, noise);
        }
        self.voices.retain(|v| !v.is_finished());
        mix.tanh().clamp(-1.0, 1.0)
    }

    pub fn render_buffer(&mut self, out: &mut [f32]) {
        for slot in out.iter_mut() {
            *slot = self.render_sample();
        }
    }
}

fn decode_mp3_mono(path: &Path) -> Option<DecodedSfx> {
    let file = File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;
    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)?;
    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44_100) as f32;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .ok()?;

    let mut mono: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(_) => break,
        };
        let spec = *decoded.spec();
        let channels = spec.channels.count().max(1);
        let frames = decoded.frames();
        let mut sbuf = SampleBuffer::<f32>::new(frames as u64, spec);
        sbuf.copy_interleaved_ref(decoded);
        let interleaved = sbuf.samples();
        for frame in interleaved.chunks_exact(channels) {
            let sum: f32 = frame.iter().copied().sum();
            mono.push(sum / channels as f32);
        }
        if mono.len() >= 44_100 * 4 {
            break;
        }
    }

    if mono.is_empty() {
        return None;
    }
    Some(DecodedSfx {
        samples: Arc::from(mono),
        sample_rate,
    })
}

/// Real-time `cpal` audio output wrapper with automatic silent no-op fallback
/// when no audio output device is present.
pub struct AudioSynth {
    engine: Arc<Mutex<SynthEngine>>,
    _stream: Option<cpal::Stream>,
}

impl Default for AudioSynth {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSynth {
    pub fn new() -> Self {
        let engine = Arc::new(Mutex::new(SynthEngine::new(DEFAULT_SAMPLE_RATE)));
        let stream = try_open_stream(&engine);
        Self {
            engine,
            _stream: stream,
        }
    }

    pub fn is_active(&self) -> bool {
        self._stream.is_some()
    }

    pub fn play(&self, event: SimSoundEvent) {
        if let Ok(mut guard) = self.engine.lock() {
            guard.trigger(event);
        }
    }

    pub fn play_all(&self, events: &[SimSoundEvent]) {
        if events.is_empty() {
            return;
        }
        if let Ok(mut guard) = self.engine.lock() {
            for &ev in events {
                guard.trigger(ev);
            }
        }
    }
}

fn try_open_stream(engine: &Arc<Mutex<SynthEngine>>) -> Option<cpal::Stream> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let sample_rate = supported.sample_rate().0 as f32;
    let channels = supported.channels() as usize;
    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();

    if let Ok(mut guard) = engine.lock() {
        guard.sample_rate = sample_rate.max(8_000.0);
    }

    let engine_cb = Arc::clone(engine);
    let err_fn = |_err: cpal::StreamError| {};

    let stream = match sample_format {
        SampleFormat::F32 => device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _| {
                    write_frames_f32(&engine_cb, data, channels);
                },
                err_fn,
                None,
            )
            .ok()?,
        SampleFormat::I16 => device
            .build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    write_frames_i16(&engine_cb, data, channels);
                },
                err_fn,
                None,
            )
            .ok()?,
        SampleFormat::U16 => device
            .build_output_stream(
                &config,
                move |data: &mut [u16], _| {
                    write_frames_u16(&engine_cb, data, channels);
                },
                err_fn,
                None,
            )
            .ok()?,
        _ => return None,
    };

    if stream.play().is_err() {
        return None;
    }
    Some(stream)
}

fn write_frames_f32(engine: &Arc<Mutex<SynthEngine>>, data: &mut [f32], channels: usize) {
    let ch = channels.max(1);
    if let Ok(mut guard) = engine.try_lock() {
        for frame in data.chunks_mut(ch) {
            let s = guard.render_sample();
            for sample in frame.iter_mut() {
                *sample = s;
            }
        }
    } else {
        data.fill(0.0);
    }
}

fn write_frames_i16(engine: &Arc<Mutex<SynthEngine>>, data: &mut [i16], channels: usize) {
    let ch = channels.max(1);
    if let Ok(mut guard) = engine.try_lock() {
        for frame in data.chunks_mut(ch) {
            let s = (guard.render_sample() * (i16::MAX as f32)) as i16;
            for sample in frame.iter_mut() {
                *sample = s;
            }
        }
    } else {
        data.fill(0);
    }
}

fn write_frames_u16(engine: &Arc<Mutex<SynthEngine>>, data: &mut [u16], channels: usize) {
    let ch = channels.max(1);
    if let Ok(mut guard) = engine.try_lock() {
        for frame in data.chunks_mut(ch) {
            let norm = (guard.render_sample() * 0.5 + 0.5).clamp(0.0, 1.0);
            let s = (norm * (u16::MAX as f32)) as u16;
            for sample in frame.iter_mut() {
                *sample = s;
            }
        }
    } else {
        data.fill(u16::MAX / 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synth_engine_decodes_real_krunker_mp3s_and_renders_bounded_audio() {
        let mut engine = SynthEngine::new(44_100.0);
        let events = [
            SimSoundEvent::Shot {
                weapon_id: 1,
                is_local: true,
            },
            SimSoundEvent::Shot {
                weapon_id: 2,
                is_local: true,
            },
            SimSoundEvent::Reload,
            SimSoundEvent::Hit { headshot: false },
            SimSoundEvent::Hit { headshot: true },
            SimSoundEvent::Jump,
            SimSoundEvent::Slide,
        ];

        for ev in events {
            engine.trigger(ev);
            assert!(engine.active_voices() >= 1);
            let mut buf = vec![0.0f32; 8_192];
            engine.render_buffer(&mut buf);
            let peak = buf.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
            assert!(
                peak > 0.005 && peak <= 1.0,
                "expected non-zero bounded peak for {:?}, got {}",
                ev,
                peak
            );
            assert!(buf.iter().all(|s| s.is_finite()));
        }

        assert!(
            engine.cached_sfx_count() >= 5,
            "expected real MP3 SFX to be decoded & cached, got {}",
            engine.cached_sfx_count()
        );
    }

    #[test]
    fn audio_synth_initializes_without_panicking_headless() {
        let synth = AudioSynth::new();
        synth.play(SimSoundEvent::Shot {
            weapon_id: 2,
            is_local: true,
        });
        synth.play_all(&[
            SimSoundEvent::Hit { headshot: true },
            SimSoundEvent::Reload,
        ]);
        let _ = synth.is_active();
    }
}
