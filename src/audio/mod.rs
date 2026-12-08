pub mod midi;
pub mod synth;

use std::collections::HashMap;
use std::path::Path;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

use crate::audio::synth::{
    render_sfx_wav, render_tavern_waltz_wav, render_voice_blip_wav, SfxKind,
};
use crate::game::types::WardenMood;

/// All 23 Lady Vesper dialogue clips generated via Fish Audio (`s3-pro-free`)
/// and embedded directly into the standalone binary.
const EMBEDDED_VOICE_CLIPS: [(&str, &[u8]); 23] = [
    ("intro", include_bytes!("../../assets/voices/intro.ogg")),
    ("glass_peek", include_bytes!("../../assets/voices/glass_peek.ogg")),
    ("sleight_swap", include_bytes!("../../assets/voices/sleight_swap.ogg")),
    ("spiritum_inject", include_bytes!("../../assets/voices/spiritum_inject.ogg")),
    ("dilute_pour", include_bytes!("../../assets/voices/dilute_pour.ogg")),
    ("pass_tray", include_bytes!("../../assets/voices/pass_tray.ogg")),
    ("palate_cleanser", include_bytes!("../../assets/voices/palate_cleanser.ogg")),
    ("ice_shock", include_bytes!("../../assets/voices/ice_shock.ogg")),
    ("ice_shock_warn", include_bytes!("../../assets/voices/ice_shock_warn.ogg")),
    ("triple_tab", include_bytes!("../../assets/voices/triple_tab.ogg")),
    ("velvet_swap", include_bytes!("../../assets/voices/velvet_swap.ogg")),
    ("house_pour", include_bytes!("../../assets/voices/house_pour.ogg")),
    ("iron_stomach", include_bytes!("../../assets/voices/iron_stomach.ogg")),
    ("round_standard", include_bytes!("../../assets/voices/round_standard.ogg")),
    ("round_tipsy", include_bytes!("../../assets/voices/round_tipsy.ogg")),
    ("round_rattled", include_bytes!("../../assets/voices/round_rattled.ogg")),
    ("ending_dawn", include_bytes!("../../assets/voices/ending_dawn.ogg")),
    ("ending_iron", include_bytes!("../../assets/voices/ending_iron.ogg")),
    ("ending_high_roller", include_bytes!("../../assets/voices/ending_high_roller.ogg")),
    ("ending_last_call", include_bytes!("../../assets/voices/ending_last_call.ogg")),
    ("ending_mutual", include_bytes!("../../assets/voices/ending_mutual.ogg")),
    ("ending_void", include_bytes!("../../assets/voices/ending_void.ogg")),
    ("ending_cocktail", include_bytes!("../../assets/voices/ending_cocktail.ogg")),
];

/// Complete audio controller for MIDI-rendered waltz music, 14 SFX, voice synth,
/// and embedded/override Fish Audio dialogue clips.
pub struct AudioEngine {
    bgm: Option<Sound>,
    sfx: HashMap<SfxKind, Sound>,
    voice_blips: HashMap<WardenMood, Sound>,
    voice_clips: HashMap<&'static str, Sound>,
    bgm_enabled: bool,
    sfx_enabled: bool,
    bgm_playing: bool,
    active_voice_cue: Option<&'static str>,
}

impl AudioEngine {
    /// Synthesizes all embedded audio and loads embedded/override Fish Audio voice clips.
    pub async fn load() -> Self {
        let bgm_bytes = render_tavern_waltz_wav();
        let bgm = load_sound_from_bytes(&bgm_bytes).await.ok();

        let mut sfx = HashMap::new();
        for kind in SfxKind::ALL {
            let wav = render_sfx_wav(kind);
            if let Ok(sound) = load_sound_from_bytes(&wav).await {
                sfx.insert(kind, sound);
            }
        }

        let mut voice_blips = HashMap::new();
        for mood in [
            WardenMood::Smug,
            WardenMood::Intrigued,
            WardenMood::Tipsy,
            WardenMood::Rattled,
            WardenMood::Shocked,
            WardenMood::Defeated,
        ] {
            let wav = render_voice_blip_wav(mood);
            if let Ok(sound) = load_sound_from_bytes(&wav).await {
                voice_blips.insert(mood, sound);
            }
        }

        let mut voice_clips = HashMap::new();
        for (cue, embedded_ogg) in EMBEDDED_VOICE_CLIPS {
            let override_wav = format!("assets/voices/{cue}.wav");
            let override_ogg = format!("assets/voices/{cue}.ogg");
            let loaded = if Path::new(&override_wav).is_file() {
                if let Ok(bytes) = std::fs::read(&override_wav) {
                    load_sound_from_bytes(&bytes).await.ok()
                } else {
                    None
                }
            } else if Path::new(&override_ogg).is_file() {
                if let Ok(bytes) = std::fs::read(&override_ogg) {
                    load_sound_from_bytes(&bytes).await.ok()
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(sound) = loaded {
                voice_clips.insert(cue, sound);
            } else if let Ok(sound) = load_sound_from_bytes(embedded_ogg).await {
                voice_clips.insert(cue, sound);
            }
        }

        Self {
            bgm,
            sfx,
            voice_blips,
            voice_clips,
            bgm_enabled: true,
            sfx_enabled: true,
            bgm_playing: false,
            active_voice_cue: None,
        }
    }

    /// Starts looping the MIDI-sequenced tavern waltz if enabled.
    pub fn start_bgm(&mut self) {
        if !self.bgm_enabled || self.bgm_playing {
            return;
        }
        if let Some(bgm) = &self.bgm {
            play_sound(
                bgm,
                PlaySoundParams {
                    looped: true,
                    volume: 0.34,
                },
            );
            self.bgm_playing = true;
        }
    }

    /// Toggles background waltz music on or off.
    pub fn toggle_bgm(&mut self) {
        self.bgm_enabled = !self.bgm_enabled;
        if let Some(bgm) = &self.bgm {
            if self.bgm_enabled {
                play_sound(
                    bgm,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.34,
                    },
                );
                self.bgm_playing = true;
            } else {
                stop_sound(bgm);
                self.bgm_playing = false;
            }
        }
    }

    /// Toggles sound effects and dialogue voice playback on or off.
    pub fn toggle_sfx(&mut self) {
        self.sfx_enabled = !self.sfx_enabled;
        if !self.sfx_enabled {
            self.stop_active_voice_clip();
        }
    }

    pub fn bgm_enabled(&self) -> bool {
        self.bgm_enabled
    }

    pub fn sfx_enabled(&self) -> bool {
        self.sfx_enabled
    }

    pub fn has_fish_voices(&self) -> bool {
        !self.voice_clips.is_empty()
    }

    /// Plays one of the 14 layered sound effects.
    pub fn play_sfx(&self, kind: SfxKind) {
        if !self.sfx_enabled {
            return;
        }
        if let Some(sound) = self.sfx.get(&kind) {
            let volume = match kind {
                SfxKind::UiHover | SfxKind::CardHover | SfxKind::GlassHover => 0.35,
                SfxKind::ClaudiusBlip => 0.34,
                SfxKind::EndingVictory | SfxKind::EndingDefeat => 0.72,
                _ => 0.58,
            };
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    /// Plays a dual-formant vocal blip matching Lady Vesper's mood.
    pub fn play_voice_blip(&self, mood: WardenMood) {
        if !self.sfx_enabled {
            return;
        }
        if let Some(sound) = self.voice_blips.get(&mood) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: 0.36,
                },
            );
        }
    }

    /// Plays the voiced dialogue clip for `cue` if loaded.
    /// Returns `true` if a clip played, `false` to fall back to typewriter blips.
    pub fn play_dialogue_cue(&mut self, cue: &'static str) -> bool {
        self.stop_active_voice_clip();
        if !self.sfx_enabled {
            return false;
        }
        if let Some(clip) = self.voice_clips.get(cue) {
            play_sound(
                clip,
                PlaySoundParams {
                    looped: false,
                    volume: 0.88,
                },
            );
            self.active_voice_cue = Some(cue);
            return true;
        }
        false
    }

    fn stop_active_voice_clip(&mut self) {
        if let Some(prev) = self.active_voice_cue.take() {
            if let Some(clip) = self.voice_clips.get(prev) {
                stop_sound(clip);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_fish_audio_ogg_clips_are_valid() {
        assert_eq!(EMBEDDED_VOICE_CLIPS.len(), 23);
        for (cue, bytes) in EMBEDDED_VOICE_CLIPS {
            assert!(bytes.len() > 2000, "Clip {} unexpectedly small", cue);
            assert_eq!(&bytes[0..4], b"OggS", "Clip {} missing OggS header", cue);
        }
    }
}
