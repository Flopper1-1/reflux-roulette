//! Pure-Rust PCM WAV synthesis for the MIDI-sequenced tavern waltz,
//! 14 layered Foley/UI sound effects, and dual-formant dialogue voice blips.

use std::f32::consts::TAU;

use crate::audio::midi::{
    midi_note_to_hz, tavern_waltz_notes, WALTZ_BPM, WALTZ_TOTAL_BEATS,
};
use crate::game::types::WardenMood;

pub const SAMPLE_RATE: u32 = 22_050;

/// All 18 sound effects synthesized for Reflux Roulette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SfxKind {
    UiHover,
    UiClick,
    CardHover,
    CardPlay,
    GlassHover,
    DrinkMild,
    DrinkHeavy,
    DrinkSpiritum,
    CoinClink,
    IceShock,
    RuleBreakdown,
    DeceptionSting,
    EndingVictory,
    EndingDefeat,
    ClaudiusScan,
    ClaudiusBlip,
    BannerSlam,
    GlassSplash,
}

impl SfxKind {
    pub const ALL: [SfxKind; 18] = [
        SfxKind::UiHover,
        SfxKind::UiClick,
        SfxKind::CardHover,
        SfxKind::CardPlay,
        SfxKind::GlassHover,
        SfxKind::DrinkMild,
        SfxKind::DrinkHeavy,
        SfxKind::DrinkSpiritum,
        SfxKind::CoinClink,
        SfxKind::IceShock,
        SfxKind::RuleBreakdown,
        SfxKind::DeceptionSting,
        SfxKind::EndingVictory,
        SfxKind::EndingDefeat,
        SfxKind::ClaudiusScan,
        SfxKind::ClaudiusBlip,
        SfxKind::BannerSlam,
        SfxKind::GlassSplash,
    ];
}

/// Encodes normalized mono samples (`[-1.0, 1.0]`) into a 16-bit PCM WAV byte buffer.
pub fn encode_wav_mono_i16(sample_rate: u32, samples: &[f32]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let byte_rate = sample_rate * 2;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // Block align
    out.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        let clamped = s.clamp(-0.99, 0.99);
        let pcm = (clamped * i16::MAX as f32).round() as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }
    out
}

/// Renders the 16-bar MIDI tavern waltz into a seamless looping WAV buffer.
pub fn render_tavern_waltz_wav() -> Vec<u8> {
    let sr = SAMPLE_RATE as f32;
    let sec_per_beat = 60.0 / WALTZ_BPM;
    let total_secs = WALTZ_TOTAL_BEATS * sec_per_beat;
    let loop_len = (total_secs * sr).round() as usize;
    let tail_extra = (0.85 * sr) as usize;
    let mut mix = vec![0.0_f32; loop_len + tail_extra];

    let notes = tavern_waltz_notes();
    for note in notes {
        let start_idx = (note.start_beat * sec_per_beat * sr).round() as usize;
        let dur_sec = note.duration_beats * sec_per_beat;
        let release_sec = match note.channel {
            0 => 0.16,
            1 => 0.22,
            2 => 0.28,
            _ => 0.08,
        };
        let total_note_len = ((dur_sec + release_sec) * sr).round() as usize;
        let hz = midi_note_to_hz(note.note);

        for i in 0..total_note_len {
            let t = i as f32 / sr;
            let env = adsr_env(t, 0.012, dur_sec, release_sec);
            let sample = match note.channel {
                0 => {
                    // Warm plucked upright bass
                    let body = (TAU * hz * t).sin() * 0.72 + (TAU * hz * 2.0 * t).sin() * 0.24;
                    let pluck = (-t * 14.0).exp() * (TAU * hz * 3.0 * t).sin() * 0.16;
                    (body + pluck) * 0.28
                }
                1 => {
                    // Warm gothic parlor harpsichord / Rhodes blend
                    let f1 = (TAU * hz * t).sin();
                    let f2 = (TAU * hz * 2.0 * t).sin() * (-t * 4.5).exp() * 0.42;
                    let f3 = (TAU * hz * 3.0 * t).sin() * (-t * 8.0).exp() * 0.18;
                    (f1 + f2 + f3) * 0.12
                }
                2 => {
                    // Melancholy celesta / muted-reed lead with gentle vibrato
                    let vib = 1.0 + 0.0028 * (TAU * 5.2 * t).sin();
                    let f = hz * vib;
                    let tone = (TAU * f * t).sin() * 0.72
                        + (TAU * f * 2.0 * t).sin() * 0.20
                        + (TAU * f * 3.0 * t).sin() * (-t * 6.0).exp() * 0.14;
                    tone * 0.20
                }
                _ => {
                    // Channel 9 brushed percussion
                    if note.note == 36 {
                        let sweep_hz = 48.0 + 75.0 * (-t * 26.0).exp();
                        (TAU * sweep_hz * t).sin() * (-t * 18.0).exp() * 0.22
                    } else {
                        noise_at(i as u32 + start_idx as u32) * (-t * 28.0).exp() * 0.10
                    }
                }
            };
            let idx = start_idx + i;
            if idx < mix.len() {
                mix[idx] += sample * env * note.velocity;
            }
        }
    }

    // Subtle tavern room echo + wrap tail cleanly back into start for seamless loop
    let delay1 = (0.145 * sr) as usize;
    let delay2 = (0.290 * sr) as usize;
    let mut wet = vec![0.0_f32; loop_len];
    for i in 0..mix.len() {
        let mut s = mix[i];
        if i >= delay1 {
            s += mix[i - delay1] * 0.16;
        }
        if i >= delay2 {
            s += mix[i - delay2] * 0.09;
        }
        wet[i % loop_len] += s * 0.74;
    }

    // Soft-clip limiter to prevent any chord peak clipping
    for s in &mut wet {
        *s = (*s * 1.15).tanh() * 0.68;
    }

    encode_wav_mono_i16(SAMPLE_RATE, &wet)
}

/// Renders one of the 14 Foley / UI sound effects as a WAV byte buffer.
pub fn render_sfx_wav(kind: SfxKind) -> Vec<u8> {
    let sr = SAMPLE_RATE as f32;
    let dur = match kind {
        SfxKind::UiHover | SfxKind::CardHover | SfxKind::GlassHover => 0.07,
        SfxKind::ClaudiusBlip => 0.075,
        SfxKind::UiClick => 0.09,
        SfxKind::CardPlay => 0.22,
        SfxKind::GlassSplash => 0.28,
        SfxKind::DrinkMild => 0.30,
        SfxKind::CoinClink => 0.34,
        SfxKind::ClaudiusScan => 0.40,
        SfxKind::DrinkHeavy => 0.42,
        SfxKind::DeceptionSting => 0.46,
        SfxKind::BannerSlam => 0.46,
        SfxKind::IceShock => 0.48,
        SfxKind::RuleBreakdown => 0.52,
        SfxKind::DrinkSpiritum => 0.56,
        SfxKind::EndingVictory => 1.15,
        SfxKind::EndingDefeat => 1.20,
    };
    let len = (dur * sr).round() as usize;
    let mut buf = vec![0.0_f32; len];

    for (i, out) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let s = match kind {
            SfxKind::UiHover => {
                (TAU * 620.0 * t).sin() * (-t * 48.0).exp() * 0.16
            }
            SfxKind::UiClick => {
                let wood = (TAU * 220.0 * t).sin() * (-t * 42.0).exp() * 0.35;
                let tick = (TAU * 940.0 * t).sin() * (-t * 68.0).exp() * 0.24;
                wood + tick
            }
            SfxKind::CardHover => {
                noise_at(i as u32) * (-t * 44.0).exp() * 0.15
                    + (TAU * 420.0 * t).sin() * (-t * 40.0).exp() * 0.12
            }
            SfxKind::CardPlay => {
                let snap = noise_at(i as u32 + 17) * (-t * 26.0).exp() * 0.28;
                let chime = (TAU * 523.25 * t).sin() * (-t * 14.0).exp() * 0.25
                    + (TAU * 783.99 * (t - 0.03).max(0.0)).sin()
                        * (-(t - 0.03).max(0.0) * 14.0).exp()
                        * 0.22;
                snap + chime
            }
            SfxKind::GlassHover => {
                (TAU * 1560.0 * t).sin() * (-t * 36.0).exp() * 0.14
                    + (TAU * 2340.0 * t).sin() * (-t * 45.0).exp() * 0.08
            }
            SfxKind::DrinkMild => {
                let clink = (TAU * 1480.0 * t).sin() * (-t * 24.0).exp() * 0.24;
                let pour = noise_at(i as u32 + 99) * ((t * 18.0).sin().abs()) * (-t * 9.0).exp() * 0.22;
                clink + pour
            }
            SfxKind::DrinkHeavy => {
                let thud = (TAU * (92.0 - t * 45.0) * t).sin() * (-t * 9.0).exp() * 0.36;
                let clink = (TAU * 1180.0 * t).sin() * (-t * 16.0).exp() * 0.26;
                let fizz = noise_at(i as u32 + 303) * (-t * 7.5).exp() * 0.18;
                thud + clink + fizz
            }
            SfxKind::DrinkSpiritum => {
                let sweep = 240.0 + 480.0 * (-t * 4.5).exp();
                let flame = (TAU * sweep * t).sin() * 0.28
                    + (TAU * sweep * 1.5 * t).sin() * 0.16;
                let shimmer = (TAU * 1760.0 * t).sin() * (-t * 6.5).exp() * 0.22;
                let whoosh = noise_at(i as u32 + 701) * (-t * 5.0).exp() * 0.22;
                (flame + shimmer) * (-t * 4.0).exp() + whoosh
            }
            SfxKind::CoinClink => {
                let c1 = ((TAU * 2217.0 * t).sin() + (TAU * 3320.0 * t).sin() * 0.5)
                    * (-t * 14.0).exp()
                    * 0.26;
                let t2 = (t - 0.08).max(0.0);
                let c2 = if t > 0.08 {
                    ((TAU * 2637.0 * t2).sin() + (TAU * 3951.0 * t2).sin() * 0.45)
                        * (-t2 * 14.0).exp()
                        * 0.24
                } else {
                    0.0
                };
                c1 + c2
            }
            SfxKind::IceShock => {
                let crack = noise_at(i as u32 + 511) * (-t * 18.0).exp() * 0.36;
                let crystal = ((TAU * 2960.0 * t).sin()
                    + (TAU * 4186.0 * t).sin() * 0.6
                    + (TAU * 1480.0 * t).sin() * 0.4)
                    * (-t * 7.5).exp()
                    * 0.22;
                let chill_sub = (TAU * 110.0 * t).sin() * (-t * 6.0).exp() * 0.24;
                crack + crystal + chill_sub
            }
            SfxKind::RuleBreakdown => {
                // Tavern brass bell + dissonant low rumble
                let bell = (TAU * 660.0 * t).sin() * 0.26
                    + (TAU * 1320.0 * t).sin() * 0.14
                    + (TAU * 933.0 * t).sin() * 0.14;
                let sub = (TAU * 110.0 * t).sin() * (-t * 5.0).exp() * 0.24;
                bell * (-t * 4.5).exp() + sub
            }
            SfxKind::DeceptionSting => {
                // Sharp bowed minor-second sting
                let f1 = (TAU * 440.0 * t).sin() * 0.22;
                let f2 = (TAU * 466.16 * t).sin() * 0.20;
                let hi = (TAU * 880.0 * t).sin() * (-t * 9.0).exp() * 0.14;
                (f1 + f2) * (-t * 5.5).exp() + hi
            }
            SfxKind::EndingVictory => {
                // Warm D-major resolution arpeggio (D4 - F#4 - A4 - D5)
                let notes = [(0.0, 293.66), (0.14, 369.99), (0.28, 440.0), (0.42, 587.33)];
                let mut acc = 0.0;
                for (st, hz) in notes {
                    if t >= st {
                        let dt = t - st;
                        acc += ((TAU * hz * dt).sin() * 0.7 + (TAU * hz * 2.0 * dt).sin() * 0.25)
                            * (-dt * 3.4).exp()
                            * 0.22;
                    }
                }
                acc
            }
            SfxKind::EndingDefeat => {
                // Descending D harmonic minor toll (A3 - F3 - E3 - D3)
                let notes = [(0.0, 220.0), (0.20, 174.61), (0.40, 164.81), (0.60, 146.83)];
                let mut acc = 0.0;
                for (st, hz) in notes {
                    if t >= st {
                        let dt = t - st;
                        acc += ((TAU * hz * dt).sin() * 0.75 + (TAU * hz * 1.5 * dt).sin() * 0.25)
                            * (-dt * 3.0).exp()
                            * 0.25;
                    }
                }
                acc
            }
            SfxKind::ClaudiusScan => {
                // Warm terracotta ascending 3-note chime (A4 - C#5 - E5)
                let notes = [(0.0, 440.0), (0.08, 554.37), (0.16, 659.25)];
                let mut acc = 0.0;
                for (st, hz) in notes {
                    if t >= st {
                        let dt = t - st;
                        acc += ((TAU * hz * dt).sin() * 0.72 + (TAU * hz * 2.0 * dt).sin() * 0.25)
                            * (-dt * 8.5).exp()
                            * 0.22;
                    }
                }
                acc
            }
            SfxKind::ClaudiusBlip => {
                // Friendly warm marimba/clockwork-AI syllable
                let norm = t / dur;
                let env = (norm * std::f32::consts::PI).sin();
                let f0 = 330.0 + 35.0 * norm;
                ((TAU * f0 * t).sin() * 0.65 + (TAU * f0 * 2.0 * t).sin() * 0.25) * env * 0.28
            }
            SfxKind::BannerSlam => {
                let impact = (TAU * (120.0 - t * 90.0).max(48.0) * t).sin()
                    * (-t * 10.0).exp()
                    * 0.38;
                let brass = ((TAU * 293.66 * t).sin() + (TAU * 440.0 * t).sin() * 0.65)
                    * (-t * 5.0).exp()
                    * 0.22;
                impact + brass
            }
            SfxKind::GlassSplash => {
                let drop = (TAU * (420.0 + t * 520.0) * t).sin() * (-t * 18.0).exp() * 0.22;
                let fizz = noise_at(i as u32 + 881) * ((t * 24.0).sin().abs()) * (-t * 11.0).exp() * 0.24;
                drop + fizz
            }
        };
        *out = s.tanh();
    }

    encode_wav_mono_i16(SAMPLE_RATE, &buf)
}

/// Renders a warm dual-formant dialogue voice syllable matched to Lady Vesper's mood.
pub fn render_voice_blip_wav(mood: WardenMood) -> Vec<u8> {
    let sr = SAMPLE_RATE as f32;
    let dur = 0.082;
    let len = (dur * sr).round() as usize;
    let mut buf = vec![0.0_f32; len];

    let (base_f0, pitch_bend, formant1, formant2) = match mood {
        WardenMood::Smug => (235.0, 18.0, 620.0, 1480.0),
        WardenMood::Intrigued => (248.0, 32.0, 680.0, 1620.0),
        WardenMood::Tipsy => (222.0, -14.0, 560.0, 1340.0),
        WardenMood::Rattled => (262.0, -28.0, 720.0, 1720.0),
        WardenMood::Shocked => (284.0, 42.0, 780.0, 1880.0),
        WardenMood::Defeated => (196.0, -34.0, 500.0, 1180.0),
    };

    for (i, out) in buf.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let norm = t / dur;
        let env = (norm * std::f32::consts::PI).sin().powf(0.8);
        let f0 = base_f0 + pitch_bend * norm;
        // Soft glottal carrier + two vowel-like formant resonances
        let glottal = (TAU * f0 * t).sin() * 0.45 + (TAU * f0 * 2.0 * t).sin() * 0.22;
        let res1 = (TAU * formant1 * t).sin() * 0.24 * (TAU * f0 * t).sin().abs();
        let res2 = (TAU * formant2 * t).sin() * 0.10 * (TAU * f0 * t).sin().abs();
        *out = (glottal + res1 + res2) * env * 0.42;
    }

    encode_wav_mono_i16(SAMPLE_RATE, &buf)
}

fn adsr_env(t: f32, attack: f32, sustain_end: f32, release: f32) -> f32 {
    if t < attack {
        (t / attack).clamp(0.0, 1.0)
    } else if t < sustain_end {
        let decay = (t - attack) / (sustain_end - attack).max(0.01);
        1.0 - decay * 0.28
    } else {
        let rel = (t - sustain_end) / release.max(0.01);
        (0.72 * (1.0 - rel)).max(0.0)
    }
}

fn noise_at(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277_803_737);
    x = (x >> 22) ^ x;
    ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak_pcm(wav: &[u8]) -> i16 {
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| i16::from_le_bytes([c[0], c[1]]).abs())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn synthesized_bgm_sfx_and_voice_have_valid_wav_and_signal() {
        let bgm = render_tavern_waltz_wav();
        assert!(peak_pcm(&bgm) > 1000);

        for kind in SfxKind::ALL {
            let wav = render_sfx_wav(kind);
            assert!(peak_pcm(&wav) > 400, "SFX {:?} too quiet", kind);
        }

        let voice = render_voice_blip_wav(WardenMood::Smug);
        assert!(peak_pcm(&voice) > 500);
    }
}
