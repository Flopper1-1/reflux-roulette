pub mod midi;
pub mod synth;

use std::collections::HashMap;
use std::path::Path;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

use crate::audio::synth::{
    render_sfx_wav, render_tavern_waltz_wav, render_voice_blip_wav, SfxKind,
};
use crate::game::types::WardenMood;

/// All Lady Vesper dialogue cue IDs recognized for optional Fish Audio voice clips.
pub const DIALOGUE_CUES: [&str; 23] = [
    "intro",
    "glass_peek",
    "sleight_swap",
    "spiritum_inject",
    "dilute_pour",
    "pass_tray",
    "palate_cleanser",
    "ice_shock",
    "ice_shock_warn",
    "triple_tab",
    "velvet_swap",
    "house_pour",
    "iron_stomach",
    "round_standard",
    "round_tipsy",
    "round_rattled",
    "ending_dawn",
    "ending_iron",
    "ending_high_roller",
    "ending_last_call",
    "ending_mutual",
    "ending_void",
    "ending_cocktail",
];

/// Complete audio controller for MIDI-rendered waltz music, 14 SFX, voice synth,
/// and optional Fish Audio (`assets/voices/<cue>.wav`) dialogue clips.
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
    /// Synthesizes all embedded audio and scans `assets/voices/` for Fish Audio WAV clips.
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
        for cue in DIALOGUE_CUES {
            let path = format!("assets/voices/{cue}.wav");
            if Path::new(&path).is_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    if let Ok(sound) = load_sound_from_bytes(&bytes).await {
                        voice_clips.insert(cue, sound);
                    }
                }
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
                    volume: 0.36,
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
                        volume: 0.36,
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

    /// Plays a pre-generated Fish Audio voice clip for `cue` if available.
    /// Returns `true` if a voice clip was played, `false` to fall back to typewriter blips.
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
                    volume: 0.85,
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
