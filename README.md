# Reflux Roulette

A pure-Rust 2D gothic bar-roulette survival strategy game inspired by high-stakes shot-glass roulette, dynamic rule breakdowns, asymmetric tavern tricks, and branching endings.

Set inside **The Pandemonium Tavern**, you sit across the mahogany counter from **Lady Vesper**, the Tavern Warden, in an escalating duel of wits where both players try to force the other to reach `12/12` Intoxication first. This adaptation focuses cleanly on supernatural tavern strategy, psychological tension, and dark humor without suggestive themes.

---

## Key Features

- **Shot-Glass Roulette:** Each round deals a tray of mystery shot glasses. The Tray Banner reveals what pours exist in the pool, leaving you to deduce, peek, dilute, or swap before choosing your glass.
- **Dynamic Rule Breakdowns:** As combined intoxication rises, the house rules fracture mid-match:
  - **Triple Tab:** All Skull Coin gains *and* Trick Card costs are multiplied by `3x`!
  - **Inverted Pour:** Mild pours (`Ghost Water`, `Amber Bitter`) hit for `+3` while heavy pours (`Brimstone Absinthe`, `Spiritum`) drop to `+1`.
  - **Double Shot:** Both drinkers consume 2 glasses per round.
  - **Blind Tray:** Conceals one drink from the tray preview.
  - **Heavy Pour:** All positive-proof drinks inflict `+1` extra Intoxication.
  - **Taxed Tricks:** Playing a second or subsequent Trick Card in the same turn costs `+1` extra Skull Coin.
- **6 Tactical Trick Cards:**
  1. **Glass Peek (`1c`)** — Reveal one mystery glass.
  2. **Sleight Swap (`2c`)** — Secretly mark a glass so Lady Vesper is forced to drink it on her turn.
  3. **Spiritum Inject (`3c`)** — Transmute a glass into 196-proof `Spiritum (+5)`.
  4. **Dilute Pour (`2c`)** — Halve a glass's proof.
  5. **Pass the Tray (`2c`)** — Force Lady Vesper to drink first this round.
  6. **Palate Cleanser (`3c`)** — Safely purge `-2` Intoxication (2-round cooldown).
- **Ice-Shard Shock & Soul Stability:** Snap yourself sober for `-3` Intoxication at no coin cost—but using it **3 consecutive rounds/turns** shatters Soul Stability (`0/3`) and ends the duel immediately. Skip one full round without shocking to restore Stability to `3/3`.
- **Lady Vesper's Asymmetric Deceptions:** Watch the corner announcement for `Velvet Swap`, `House Pour`, `Iron Stomach`, `Triple Tab Order`, and `False Tell`.
- **7 Unlockable Endings & Persistent Ledger:** Track every discovered outcome in the **Endings Ledger** (`Dawn at the Door`, `Iron Constitution`, `High Roller's Triumph`, `Last Call in Limbo`, `Mutual Collapse`, `The Void Blackout`, and `Sovereign's Cocktail`).
- **Intoxication Visual Distortion:** Smooth camera sway, chromatic text drift, and danger vignettes intensify dynamically as your Intoxication climbs.

---

## Controls

| Input | Action |
| --- | --- |
| **Left-Click** | Pick a shot glass, play a Trick Card, or press UI buttons |
| **`1` – `6`** | Select Trick Card `1` through `6` |
| **`S`** | Trigger **Ice-Shard Shock** (`-3` Intoxication) |
| **`Space` / `Enter`** | Deal next round during interlude |
| **Right-Click / `Esc`** | Cancel glass targeting or return to menu |

---

## Quick Start

### Download & Play (Windows)
1. Download the repository ZIP (**Code -> Download ZIP**) or grab `reflux-roulette.exe` from the [v0.1.0 Release](https://github.com/Flopper1-1/reflux-roulette/releases/tag/v0.1.0).
2. Double-click `reflux-roulette.exe` to play immediately—no Rust installation required.

### Build from Source

#### Prerequisites
- **Rust** (`stable` toolchain via [rustup](https://rustup.rs/))
- **Windows (MSVC):** Visual Studio C++ Build Tools (default `x86_64-pc-windows-msvc` target)
- **Windows (GNU):** MinGW-w64 (e.g., WinLibs / MSYS2 providing `libimm32.a` and `gcc`)
- **Linux:** Standard OpenGL / X11 / ALSA dev packages required by `macroquad`
- **macOS:** Xcode Command Line Tools

### Build & Run

```bash
cargo run --release
```

### Run Unit Tests & Lints

```bash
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
└── src/
    ├── main.rs          # Macroquad window & async game loop
    ├── game/
    │   ├── mod.rs       # Engine module exports
    │   ├── rng.rs       # Deterministic xorshift64* PRNG
    │   ├── types.rs     # Drinks, cards, rule breakdowns, endings, events
    │   ├── ai.rs        # Lady Vesper glass selection & deception AI
    │   ├── ledger.rs    # Persistent JSON Endings Ledger
    │   └── engine.rs    # Pure state machine + deterministic unit tests
    └── ui/
        ├── mod.rs       # Screen routing, particles, floating popups, shortcuts
        ├── theme.rs     # Gothic tavern palette, viewport scaling, chaos FX
        ├── character.rs # Procedural 2D portrait & expressions for Lady Vesper
        ├── table.rs     # Bar counter, scoreboard, glasses, Trick Card fan
        └── screens.rs   # Title, How-to-Play, Endings Ledger, Ending screen
```

---

## License

Released under the [MIT License](LICENSE).
