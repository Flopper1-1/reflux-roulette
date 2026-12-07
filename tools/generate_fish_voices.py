"""Optional Fish Audio (fish.audio) voice-pack generator for Reflux Roulette.

Reads `FISH_API_KEY` from the environment (plus optional `FISH_VOICE_ID` and
`FISH_MODEL`, defaulting to the free `s3-pro-free` model) and generates WAV
dialogue files inside `assets/voices/<cue>.wav`.

When present, the game automatically loads and plays those Fish Audio clips
whenever Lady Vesper speaks; otherwise it uses its built-in mood voice synth.
"""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.request
from pathlib import Path

API_URL = "https://api.fish.audio/v1/tts"

CUES: dict[str, str] = {
    "intro": "Step up to the mahogany, challenger. Let us see whose resolve breaks first.",
    "glass_peek": "Peeking under the rim? Careful—knowledge rarely softens the pour.",
    "sleight_swap": "Quick fingers. Let us see whether your sleight hits its mark.",
    "spiritum_inject": "Violet fire in a shot glass... bold play, challenger.",
    "dilute_pour": "Softening the edge of a dark pour? Wise—or hesitant.",
    "pass_tray": "Turning etiquette against the house? Very well—watch me drink.",
    "palate_cleanser": "Mint and salt water? Keeping a cool head only delays the inevitable.",
    "ice_shock": "Cold underworld ice to steady the pulse. Desperate, yet effective.",
    "ice_shock_warn": "One more frost shock and your Soul Stability fractures completely.",
    "triple_tab": "Bartender, ring the bell—Triple Tab! Let's see how heavy those coins feel now.",
    "velvet_swap": "A flick of the fan, a shift of the wood. Are you certain where the dark pour sits?",
    "house_pour": "Compliments of the cellar: one of those glasses now carries an extra kick.",
    "iron_stomach": "Even underworld liquor bends to discipline. My next pour hits half as hard.",
    "round_standard": "Fresh tray on the counter. Pick your poison.",
    "round_tipsy": "The candlelight's warming up nicely... your move, challenger.",
    "round_rattled": "Don't mistake a steady coat for surrender. Choose your glass.",
    "ending_dawn": "Well poured, challenger. The tavern doors are unlocked—till we meet again.",
    "ending_iron": "Not a tremble, not a shard of ice. You outmatched the house cleanly.",
    "ending_high_roller": "196-proof Spiritum... slipped right into my glass. Well played.",
    "ending_last_call": "Last call, challenger. Settle onto the stool—Pandemonium keeps its debtors.",
    "ending_mutual": "Neither of us... kept our footing. A stalemate in Pandemonium.",
    "ending_void": "Three frost shocks in a row?! Stop—your Soul Stability just shattered!",
    "ending_cocktail": "196-proof Spiritum at the brink?! That glass just ignited!",
}


def synthesize_line(api_key: str, model: str, voice_id: str | None, text: str) -> bytes:
    payload: dict[str, object] = {
        "text": text,
        "format": "wav",
    }
    if voice_id:
        payload["reference_id"] = voice_id

    req = urllib.request.Request(
        API_URL,
        data=json.dumps(payload).encode("utf-8"),
        headers={
            "Authorization": f"Bearer {api_key}",
            "Content-Type": "application/json",
            "model": model,
        },
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=45) as resp:
        return resp.read()


def main() -> int:
    api_key = os.environ.get("FISH_API_KEY") or os.environ.get("FISH_AUDIO_API_KEY")
    if not api_key:
        print(
            "Missing FISH_API_KEY (or FISH_AUDIO_API_KEY) environment variable.\n"
            "Sign up at https://fish.audio to obtain a key, then run:\n"
            "  set FISH_API_KEY=your_key_here\n"
            "  python tools/generate_fish_voices.py",
            file=sys.stderr,
        )
        return 1

    model = os.environ.get("FISH_MODEL", "s3-pro-free")
    voice_id = os.environ.get("FISH_VOICE_ID")
    out_dir = Path(__file__).resolve().parent.parent / "assets" / "voices"
    out_dir.mkdir(parents=True, exist_ok=True)

    print(f"Generating {len(CUES)} Lady Vesper voice clips via Fish Audio ({model})...")
    for cue, text in CUES.items():
        dest = out_dir / f"{cue}.wav"
        try:
            audio_bytes = synthesize_line(api_key, model, voice_id, text)
            dest.write_bytes(audio_bytes)
            print(f"  [OK] {dest.name} ({len(audio_bytes)} bytes)")
        except urllib.error.HTTPError as err:
            body = err.read().decode("utf-8", errors="replace")
            print(f"  [ERR] {cue}: HTTP {err.code} - {body}", file=sys.stderr)
            return 1
        except urllib.error.URLError as err:
            print(f"  [ERR] {cue}: {err.reason}", file=sys.stderr)
            return 1

    print(f"Done! Voice pack saved to {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
