//! Pure-Rust MIDI sequence and Standard MIDI File (SMF Type 1) builder
//! for the Pandemonium Tavern's 16-bar gothic dark-waltz (3/4 in D harmonic minor).

/// Beats per minute for the Pandemonium Tavern Waltz.
pub const WALTZ_BPM: f32 = 108.0;
/// Total length in beats (16 bars * 3 beats per bar).
pub const WALTZ_TOTAL_BEATS: f32 = 48.0;
/// Ticks per quarter note for SMF export.
#[allow(dead_code)]
const TICKS_PER_QUARTER: u16 = 480;

/// Single scheduled note event in the tavern soundtrack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MidiNote {
    pub start_beat: f32,
    pub duration_beats: f32,
    pub note: u8,
    pub velocity: f32,
    pub channel: u8,
}

/// Converts a MIDI note number (`69` = A4 = `440 Hz`) into Hz.
pub fn midi_note_to_hz(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

/// Builds the full 16-bar `3/4` D harmonic minor dark-waltz note list.
pub fn tavern_waltz_notes() -> Vec<MidiNote> {
    let mut notes = Vec::with_capacity(256);

    // 16-bar chord progression (D harmonic minor waltz):
    // Bar 0..3: Dm - Gm - A7 - Dm
    // Bar 4..7: Bbmaj7 - Gm7 - Edim7 - A7
    // Bar 8..11: Dm - C - Bbmaj7 - A7
    // Bar 12..15: Gm - Dm/F - A7 - Dm
    let roots: [u8; 16] = [
        38, 43, 45, 38, // D2, G2, A2, D2
        46, 43, 40, 45, // Bb2, G2, E2, A2
        38, 36, 46, 45, // D2, C2, Bb2, A2
        43, 41, 45, 38, // G2, F2, A2, D2
    ];

    let chords: [[u8; 3]; 16] = [
        [50, 53, 57], // Dm
        [55, 58, 62], // Gm
        [52, 55, 61], // A7 (no root, C#5)
        [50, 53, 57], // Dm
        [53, 57, 62], // Bbmaj7 upper
        [53, 58, 62], // Gm7
        [52, 55, 58], // Edim
        [52, 55, 61], // A7
        [50, 53, 57], // Dm
        [48, 52, 55], // C
        [50, 53, 57], // Bbmaj7 (Dm over Bb)
        [52, 55, 61], // A7
        [55, 58, 62], // Gm
        [50, 53, 57], // Dm/F
        [52, 55, 61], // A7
        [50, 53, 57], // Dm
    ];

    for bar in 0..16 {
        let b0 = (bar * 3) as f32;
        let root = roots[bar];
        let triad = chords[bar];

        // Channel 0: Upright bass on beat 1, subtle fifth pickup on beat 3
        notes.push(MidiNote {
            start_beat: b0,
            duration_beats: 1.85,
            note: root,
            velocity: 0.80,
            channel: 0,
        });
        notes.push(MidiNote {
            start_beat: b0 + 2.0,
            duration_beats: 0.85,
            note: root + 7,
            velocity: 0.50,
            channel: 0,
        });

        // Channel 1: Waltz "oom-pah-pah" harpsichord/Rhodes chords on beats 2 & 3
        for &beat in &[b0 + 1.0, b0 + 2.0] {
            for &tone in &triad {
                notes.push(MidiNote {
                    start_beat: beat,
                    duration_beats: 0.72,
                    note: tone,
                    velocity: if beat == b0 + 1.0 { 0.44 } else { 0.36 },
                    channel: 1,
                });
            }
        }

        // Channel 9: Soft brushed percussion (kick beat 1, brush beats 2 & 3)
        notes.push(MidiNote {
            start_beat: b0,
            duration_beats: 0.25,
            note: 36,
            velocity: 0.55,
            channel: 9,
        });
        notes.push(MidiNote {
            start_beat: b0 + 1.0,
            duration_beats: 0.18,
            note: 42,
            velocity: 0.32,
            channel: 9,
        });
        notes.push(MidiNote {
            start_beat: b0 + 2.0,
            duration_beats: 0.18,
            note: 42,
            velocity: 0.28,
            channel: 9,
        });
    }

    // Channel 2: Melancholy gothic celesta / muted-reed melody (48 beats)
    let melody: &[(f32, f32, u8, f32)] = &[
        // Phrase 1 (bars 0..3)
        (0.0, 1.5, 69, 0.65), // A4
        (1.5, 0.5, 70, 0.55), // Bb4
        (2.0, 1.0, 69, 0.62), // A4
        (3.0, 1.5, 67, 0.65), // G4
        (4.5, 0.5, 65, 0.55), // F4
        (5.0, 1.0, 64, 0.58), // E4
        (6.0, 2.0, 61, 0.68), // C#4
        (8.0, 1.0, 64, 0.58), // E4
        (9.0, 2.5, 62, 0.66), // D4
        // Phrase 2 (bars 4..7)
        (12.0, 1.5, 70, 0.66), // Bb4
        (13.5, 0.5, 69, 0.55), // A4
        (14.0, 1.0, 67, 0.60), // G4
        (15.0, 1.5, 65, 0.62), // F4
        (16.5, 0.5, 67, 0.56), // G4
        (17.0, 1.0, 69, 0.62), // A4
        (18.0, 1.5, 67, 0.64), // G4
        (19.5, 0.5, 65, 0.56), // F4
        (20.0, 1.0, 64, 0.58), // E4
        (21.0, 2.5, 61, 0.68), // C#4
        // Phrase 3 (bars 8..11)
        (24.0, 1.0, 62, 0.65), // D4
        (25.0, 1.0, 65, 0.62), // F4
        (26.0, 1.0, 69, 0.68), // A4
        (27.0, 1.5, 72, 0.70), // C5
        (28.5, 0.5, 70, 0.58), // Bb4
        (29.0, 1.0, 69, 0.62), // A4
        (30.0, 1.5, 65, 0.64), // F4
        (31.5, 0.5, 67, 0.56), // G4
        (32.0, 1.0, 69, 0.62), // A4
        (33.0, 2.5, 64, 0.65), // E4
        // Phrase 4 (bars 12..15)
        (36.0, 1.5, 67, 0.65), // G4
        (37.5, 0.5, 70, 0.60), // Bb4
        (38.0, 1.0, 69, 0.65), // A4
        (39.0, 1.5, 65, 0.62), // F4
        (40.5, 0.5, 64, 0.55), // E4
        (41.0, 1.0, 62, 0.60), // D4
        (42.0, 1.5, 61, 0.66), // C#4
        (43.5, 0.5, 64, 0.58), // E4
        (44.0, 1.0, 67, 0.60), // G4
        (45.0, 2.6, 62, 0.70), // D4
    ];

    for &(start_beat, duration_beats, note, velocity) in melody {
        notes.push(MidiNote {
            start_beat,
            duration_beats,
            note,
            velocity,
            channel: 2,
        });
    }

    notes
}

/// Serializes the Pandemonium Tavern Waltz as a valid Standard MIDI File (SMF Type 1).
#[allow(dead_code)]
pub fn build_standard_midi_file() -> Vec<u8> {
    let notes = tavern_waltz_notes();
    let channels: [(u8, u8); 4] = [
        (0, 32), // Acoustic Bass
        (1, 6),  // Harpsichord
        (2, 8),  // Celesta
        (9, 0),  // Standard Drums
    ];

    let mut out = Vec::with_capacity(4096);
    // Header chunk: MThd, length=6, format=1, ntrks=5 (tempo + 4 tracks), division=480
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&(1 + channels.len() as u16).to_be_bytes());
    out.extend_from_slice(&TICKS_PER_QUARTER.to_be_bytes());

    // Track 0: Tempo + 3/4 Time Signature
    let mut tempo_track = Vec::new();
    let us_per_quarter = (60_000_000.0 / WALTZ_BPM).round() as u32;
    write_vlq(&mut tempo_track, 0);
    tempo_track.extend_from_slice(&[0xFF, 0x51, 0x03]);
    tempo_track.push(((us_per_quarter >> 16) & 0xFF) as u8);
    tempo_track.push(((us_per_quarter >> 8) & 0xFF) as u8);
    tempo_track.push((us_per_quarter & 0xFF) as u8);
    // 3/4 time signature: nn=3, dd=2 (quarter), cc=24, bb=8
    write_vlq(&mut tempo_track, 0);
    tempo_track.extend_from_slice(&[0xFF, 0x58, 0x04, 0x03, 0x02, 0x18, 0x08]);
    // End of track
    write_vlq(&mut tempo_track, 0);
    tempo_track.extend_from_slice(&[0xFF, 0x2F, 0x00]);
    push_track_chunk(&mut out, &tempo_track);

    for (ch, program) in channels {
        let mut events: Vec<(u32, u8, u8, u8)> = Vec::new();
        for n in notes.iter().filter(|n| n.channel == ch) {
            let on_tick = (n.start_beat * TICKS_PER_QUARTER as f32).round() as u32;
            let dur_ticks = ((n.duration_beats * TICKS_PER_QUARTER as f32).round() as u32).max(1);
            let vel = (n.velocity * 127.0).clamp(1.0, 127.0).round() as u8;
            events.push((on_tick, 0x90 | (ch & 0x0F), n.note, vel));
            events.push((on_tick + dur_ticks, 0x80 | (ch & 0x0F), n.note, 0));
        }
        events.sort_by_key(|e| (e.0, e.1));

        let mut trk = Vec::new();
        if ch != 9 {
            write_vlq(&mut trk, 0);
            trk.push(0xC0 | (ch & 0x0F));
            trk.push(program);
        }

        let mut last_tick = 0u32;
        for (tick, status, d1, d2) in events {
            let delta = tick.saturating_sub(last_tick);
            last_tick = tick;
            write_vlq(&mut trk, delta);
            trk.push(status);
            trk.push(d1);
            trk.push(d2);
        }
        write_vlq(&mut trk, 0);
        trk.extend_from_slice(&[0xFF, 0x2F, 0x00]);
        push_track_chunk(&mut out, &trk);
    }

    out
}

#[allow(dead_code)]
fn push_track_chunk(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(data);
}

#[allow(dead_code)]
fn write_vlq(out: &mut Vec<u8>, mut value: u32) {
    let mut buf = [0u8; 4];
    let mut idx = 0;
    buf[idx] = (value & 0x7F) as u8;
    value >>= 7;
    while value > 0 {
        idx += 1;
        buf[idx] = ((value & 0x7F) as u8) | 0x80;
        value >>= 7;
    }
    for i in (0..=idx).rev() {
        out.push(buf[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_standard_midi_header_and_tracks() {
        let smf = build_standard_midi_file();
        assert!(smf.len() > 200);
        assert_eq!(&smf[0..4], b"MThd");
        let track_count = smf.windows(4).filter(|w| *w == b"MTrk").count();
        assert_eq!(track_count, 5);
    }
}
