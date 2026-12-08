# Reflux Roulette

A pure-Rust 2D gothic bar-roulette survival strategy game inspired by high-stakes shot-glass roulette, dynamic rule breakdowns, asymmetric tavern tricks, and branching endings.

Set inside **The Pandemonium Tavern**, you sit across the mahogany counter from **Lady Vesper**, the Tavern Warden, in an escalating duel of wits where both players try to force the other to reach `12/12` Intoxication first. This adaptation focuses cleanly on supernatural tavern strategy, psychological tension, and dark humor without suggestive themes.

---

## Key Features

- **Claudius (Clockwork AI Bartender & Rival Boss):** Consult **Claudius** at any time (`[C]`) for live Bayesian risk odds and a free glass scan—or face him directly in **Claudius Protocol** mode with AI-themed deceptions (`Context Wipe`, `Token Limit`, `Temperature Spike`).
- **60 FPS Animations & Game Juice:** Staggered glass deal animations, shuffle flourishes, Trick Card projectile beams, expanding shockwave rings, opponent recoil, dizzy stars, frost shard flashes, and center-screen Rule Breakdown banner slams.
- **High Replayability (3 Modes, 6 Relics, 3 Difficulties & Daily Seed):** Draft 1 of 3 roguelite **Tavern Relics** (`Brass Coaster`, `Frost Flask`, `Sommelier Monocle`, `Loaded Dice`, `Charcoal Filter`, `Claudius Chip`), pick `Standard` / `High Stakes` / `Chaos Cellar`, toggle a deterministic **Daily Bar Seed**, or climb alternating opponents in **Endless Tab**.
- **MIDI Tavern Soundtrack & 18 Layered SFX:** Includes a 16-bar `3/4` D harmonic minor dark-waltz (`assets/pandemonium_waltz.mid`) synthesized in pure Rust, 18 layered Foley/UI/animation sound effects, and voice synthesis for Claudius.
- **Fish Audio (`fish.audio`) Voiced Dialogue:** All 23 Lady Vesper dialogue lines are generated via Fish Audio (`s3-pro-free`) and embedded directly into `reflux-roulette.exe` as metadata-stripped Ogg Vorbis clips (`assets/voices/*.ogg`). Includes `tools/generate_fish_voices.py` if you ever want to regenerate custom voice packs.
- **High-Contrast Typography & Layout:** Uses embedded SIL OFL TrueType fonts (**Cinzel Decorative** & **Lato**), non-overlapping typewriter dialogue panels, color-coded Tray Chips, tapered crystal shot glasses with animated pours, and a visual Drink Legend.
- **Shot-Glass Roulette:** Each round deals a tray of mystery shot glasses. The Tray Chips reveal what pours exist in the pool, leaving you to deduce, peek, dilute, or swap before choosing your glass.
- **Dynamic Rule Breakdowns:** As combined intoxication rises, house rules fracture mid-match:
  - **Triple Tab:** All Skull Coin gains *and* Trick Card costs are multiplied by `3x`!
  - **Inverted Pour:** Mild pours (`Ghost Water`, `Amber Bitter`) hit for `+3` while heavy pours (`Brimstone Absinthe`, `Spiritum`) drop to `+1`.
  - **Double Shot:** Both drinkers consume 2 glasses per round.
  - **Blind Tray:** Conceals one drink from the tray preview.
  - **Heavy Pour:** All positive-proof drinks inflict `+1` extra Intoxication.
  - **Taxed Tricks:** Playing a second or subsequent Trick Card in the same turn costs `+1` extra Skull Coin.
- **6 Tactical Trick Cards:**
  1. **Glass Peek (`1c`)** — Reveal one mystery glass.
  2. **Sleight Swap (`2c`)** — Secretly mark a glass so your opponent is forced to drink it on their turn.
  3. **Spiritum Inject (`3c`)** — Transmute a glass into 196-proof `Spiritum (+5)`.
  4. **Dilute Pour (`2c`)** — Halve a glass's proof.
  5. **Pass the Tray (`2c`)** — Force your opponent to drink first this round.
  6. **Palate Cleanser (`3c`)** — Safely purge `-2` Intoxication (`-3` with `Charcoal Filter`).
- **Ice-Shard Shock & Soul Stability:** Snap yourself sober for `-3` Intoxication at no coin cost—but using it **3 consecutive rounds/turns** shatters Soul Stability (`0/3`) and ends the duel immediately. Skip one full round without shocking to restore Stability to `3/3`.
- **8 Unlockable Endings & Persistent Ledger:** Track all 8 outcomes (`Dawn at the Door`, `Iron Constitution`, `High Roller's Triumph`, `Last Call in Limbo`, `Mutual Collapse`, `The Void Blackout`, `Sovereign's Cocktail`, and `The Claudius Protocol`), win streaks, and Endless records.

---

## Controls

| Input | Action |
| --- | --- |
| **Left-Click** | Pick a shot glass, play a Trick Card, replay voice, or press UI buttons |
| **`Q` / `W` / `E` / `R` / `T`** | Pick shot glass `#1` – `#5` |
| **`1` – `6`** | Select Trick Card `1` through `6` |
| **`C`** | Ask **Claudius** for live Bayesian odds & scan |
| **`S`** | Trigger **Ice-Shard Shock** (`-3` Intoxication) |
| **`M` / `V`** | Toggle Background Music / SFX & Voice |
| **`Space` / `Enter`** | Deal next round during interlude |
| **Right-Click / `Esc`** | Cancel glass targeting or return to menu |

---

## Quick Start

### Download & Play (Windows)
1. Download the repository ZIP (**Code -> Download ZIP**) or grab `reflux-roulette.exe` from the [Releases](https://github.com/Flopper1-1/reflux-roulette/releases).
2. Double-click `reflux-roulette.exe` to play immediately—no Rust installation required.

### Optional: Regenerate Custom Voices with Fish Audio (`fish.audio`)
`reflux-roulette.exe` already embeds all 23 Fish Audio AI voice lines out of the box. To regenerate them with a different Fish Audio voice ID using your own API key:

```bash
set FISH_API_KEY=your_fish_audio_key
python tools/generate_fish_voices.py
```

Place `assets/voices/` alongside `reflux-roulette.exe` (or rebuild from source) to use the updated clips.

### Build from Source

#### Prerequisites
- **Rust** (`stable` toolchain via [rustup](https://rustup.rs/))
- **Windows (MSVC):** Visual Studio C++ Build Tools (default `x86_64-pc-windows-msvc` target)
- **Windows (GNU):** MinGW-w64 (e.g., WinLibs / MSYS2 providing `libimm32.a` and `gcc`)
- **Linux:** Standard OpenGL / X11 / ALSA dev packages required by `macroquad`
- **macOS:** Xcode Command Line Tools

```bash
cargo run --release
cargo test
cargo clippy --all-targets -- -D warnings
```

---

## Project Structure

```text
reflux-roulette/
├── Cargo.toml
├── LICENSE
├── README.md
├── assets/
│   ├── pandemonium_waltz.mid    # 16-bar 3/4 D harmonic minor tavern waltz
│   └── fonts/                   # SIL OFL fonts (Cinzel Decorative & Lato)
├── tools/
│   └── generate_fish_voices.py  # Optional Fish Audio TTS voice-pack generator
└── src/
    ├── main.rs                  # Macroquad window & async game loop
    ├── audio/
    │   ├── mod.rs               # AudioEngine & Fish Audio voice loader
    │   ├── midi.rs              # MIDI waltz sequencer & SMF exporter
    │   └── synth.rs             # Pure-Rust PCM WAV synth (BGM, 14 SFX, voice blips)
    ├── game/
    │   ├── mod.rs               # Engine module exports
    │   ├── rng.rs               # Deterministic xorshift64* PRNG
    │   ├── types.rs             # Drinks, cards, rule breakdowns, endings, events
    │   ├── ai.rs                # Lady Vesper glass selection & deception AI
    │   ├── ledger.rs            # Persistent JSON Endings Ledger
    │   └── engine.rs            # Pure state machine + deterministic unit tests
    └── ui/
        ├── mod.rs               # Screen routing, animations, particles, FX
        ├── anim.rs              # Glass spring anims, CardBeams, BannerSlam, rings
        ├── claudius.rs          # Claudius Clockwork AI portrait & rival boss UI
        ├── theme.rs             # Embedded fonts, palette, viewport scaling, chaos FX
        ├── character.rs         # Lady Vesper portrait & typewriter dialogue box
        ├── table.rs             # Bar counter, scoreboard, glasses, Trick Card fan
        └── screens.rs           # Title, Run Setup, How-to-Play, Ledger, Ending screen
```

---

## Credits & License

- **Typography:** [Cinzel Decorative](assets/fonts/OFL-CinzelDecorative.txt) and [Lato](assets/fonts/OFL-Lato.txt) licensed under the SIL Open Font License 1.1.
- **Code:** Released under the [MIT License](LICENSE).
