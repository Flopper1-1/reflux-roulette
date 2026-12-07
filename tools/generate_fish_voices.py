"""Optional Fish Audio (fish.audio) voice-pack generator for Reflux Roulette.

Reads `FISH_API_KEY` from the environment (plus optional `FISH_VOICE_ID` and
`FISH_MODEL`, defaulting to the free `s3-pro-free` model), selects a consistent
English female voice if `FISH_VOICE_ID` is not set, and generates compact
metadata-stripped Ogg Vorbis files (`assets/voices/<cue>.ogg`) when `ffmpeg` is
installed (falling back to `.wav` otherwise).
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

TTS_URL = "https://api.fish.audio/v1/tts"
MODEL_LIST_URL = "https://api.fish.audio/model"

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

BLOCKED_KEYWORDS = ("nsfw", "sexy", "seductive", "erotic", "asmr", "waifu", "girlfriend", "mommy")


def pick_default_female_voice(api_key: str) -> tuple[str, str] | None:
    params = urllib.parse.urlencode(
        {
            "language": "en",
            "tag": "female",
            "page_size": 15,
            "sort_by": "task_count",
        }
    )
    req = urllib.request.Request(
        f"{MODEL_LIST_URL}?{params}",
        headers={
            "Authorization": f"Bearer {api_key}",
            "Accept": "application/json",
            "User-Agent": "RefluxRouletteVoiceGen/1.0",
        },
        method="GET",
    )
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            data = json.loads(resp.read().decode("utf-8"))
    except Exception as err:  # noqa: BLE001
        print(f"Warning: could not query Fish Audio voice catalog ({err}).", file=sys.stderr)
        return None

    items = data.get("items") or []
    for item in items:
        vid = item.get("_id") or item.get("id")
        title = str(item.get("title") or "Untitled")
        desc = str(item.get("description") or "")
        combined = f"{title} {desc}".lower()
        if not vid or any(bad in combined for bad in BLOCKED_KEYWORDS):
            continue
        return str(vid), title
    return None


def synthesize_line(api_key: str, model: str, voice_id: str | None, text: str) -> bytes:
    payload: dict[str, object] = {
        "text": text,
        "format": "wav",
    }
    if voice_id:
        payload["reference_id"] = voice_id

    for attempt in range(2):
        req = urllib.request.Request(
            TTS_URL,
            data=json.dumps(payload).encode("utf-8"),
            headers={
                "Authorization": f"Bearer {api_key}",
                "Content-Type": "application/json",
                "User-Agent": "RefluxRouletteVoiceGen/1.0",
                "model": model,
            },
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=45) as resp:
                return resp.read()
        except urllib.error.HTTPError as err:
            if err.code in (429, 500, 502, 503, 504) and attempt == 0:
                time.sleep(2.0)
                continue
            raise
    raise RuntimeError("Unreachable retry loop exit")


def transcode_to_ogg(ffmpeg_exe: str, wav_bytes: bytes, ogg_path: Path) -> None:
    tmp_wav = ogg_path.with_suffix(".tmp.wav")
    try:
        tmp_wav.write_bytes(wav_bytes)
        subprocess.run(
            [
                ffmpeg_exe,
                "-y",
                "-loglevel",
                "error",
                "-i",
                str(tmp_wav),
                "-map_metadata",
                "-1",
                "-ac",
                "1",
                "-ar",
                "22050",
                "-c:a",
                "libvorbis",
                "-q:a",
                "3",
                str(ogg_path),
            ],
            check=True,
        )
    finally:
        tmp_wav.unlink(missing_ok=True)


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
    if not voice_id:
        picked = pick_default_female_voice(api_key)
        if picked:
            voice_id, title = picked
            print(f"Selected Fish Audio voice: {title} ({voice_id})")
        else:
            print("Using default Fish Audio narrator voice.")

    ffmpeg_exe = shutil.which("ffmpeg")
    out_dir = Path(__file__).resolve().parent.parent / "assets" / "voices"
    out_dir.mkdir(parents=True, exist_ok=True)

    print(
        f"Generating {len(CUES)} Lady Vesper voice clips via Fish Audio "
        f"(model={model}, format={'ogg' if ffmpeg_exe else 'wav'})..."
    )
    for cue, text in CUES.items():
        try:
            wav_bytes = synthesize_line(api_key, model, voice_id, text)
            if ffmpeg_exe:
                dest = out_dir / f"{cue}.ogg"
                transcode_to_ogg(ffmpeg_exe, wav_bytes, dest)
            else:
                dest = out_dir / f"{cue}.wav"
                dest.write_bytes(wav_bytes)
            print(f"  [OK] {dest.name} ({dest.stat().st_size} bytes)")
            time.sleep(0.35)
        except urllib.error.HTTPError as err:
            body = err.read().decode("utf-8", errors="replace")
            print(f"  [ERR] {cue}: HTTP {err.code} - {body}", file=sys.stderr)
            return 1
        except (urllib.error.URLError, subprocess.CalledProcessError) as err:
            print(f"  [ERR] {cue}: {err}", file=sys.stderr)
            return 1

    print(f"Done! Voice pack saved to {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
