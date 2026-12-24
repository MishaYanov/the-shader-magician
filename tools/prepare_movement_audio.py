"""Prepare private, canonical game audio from the supplied SFX masters.

Run from the game root. Existing source audio is read-only. Stable asset IDs
and source entities are reused on subsequent imports.
"""
from array import array
from hashlib import sha256
import json
from pathlib import Path
from uuid import UUID, uuid5
import wave

ASSETS = Path("assets")
MASTERS = ASSETS / "SFX"
OUTPUT = ASSETS / "audio/magician"
RATE = 16000
NAMESPACE = UUID("49c280f8-ce3c-4558-8bd5-74e3073e09c2")
# Isolated transient peaks measured from the ten-second original recordings.
FOOTSTEPS = {
    "grass": [0.34, 2.30, 5.08],
    "road": [1.24, 3.28, 7.00],
    "pavement": [0.88, 3.32, 6.84],
    "concrete": [1.02, 3.38, 6.66],
    "wood": [0.94, 3.42, 6.60],
    "rock": [0.74, 3.92, 7.66],
}
STAFF = {
    "grass": [1.12, 3.08, 7.62],
    "rock": [1.68, 5.04, 8.02],
    "wood": [1.52, 5.60, 7.96],
}
MAPS = ("colorless-valley", "forgotten-forest", "hollow-mountains", "chapel-of-light")
TITLES = ("main", "restored-title")


def read_clip(name, start, seconds):
    """Box-filter source samples to mono at the project sample rate."""
    with wave.open(str(MASTERS / name), "rb") as source:
        rate = source.getframerate()
        width = source.getsampwidth()
        channels = source.getnchannels()
        source.setpos(round(start * rate))
        raw = source.readframes(round(seconds * rate))
    if width == 2:
        samples = array("h", raw)
    elif width == 3:
        samples = [int.from_bytes(raw[i:i + 3], "little", signed=True) / 256
                   for i in range(0, len(raw), 3)]
    else:
        raise ValueError(f"Unsupported master format: {name}")
    frames = len(samples) // channels
    mono = [sum(samples[i:i + channels]) / channels
            for i in range(0, frames * channels, channels)]
    ratio = rate / RATE
    result = []
    for index in range(int(frames / ratio)):
        left = int(index * ratio)
        right = min(frames, max(left + 1, int((index + 1) * ratio)))
        result.append(sum(mono[left:right]) / (right-left))
    return result


def envelope(samples, fade_in, fade_out):
    for i in range(len(samples)):
        samples[i] *= min(1., i / (fade_in * RATE), (len(samples)-1-i) / (fade_out * RATE))
    return samples


def pcm(samples, target_peak):
    peak = max(abs(v) for v in samples)
    gain = target_peak * 32767 / max(peak, 1.)
    return array("h", (round(max(-32768, min(32767, v*gain))) for v in samples))


def read_json(file):
    return json.loads(file.read_bytes())


def write_json(file, value):
    file.write_text(json.dumps(value, indent=2, ensure_ascii=False)+"\n",
                    encoding="utf8", newline="\n")


def write_wave(key, data):
    path = OUTPUT / (key + ".wav")
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        output.writeframes(data.tobytes())
    content = path.read_bytes()
    assert content[36:40] == b"data"
    relative = path.relative_to(ASSETS).as_posix()
    return {"id": str(uuid5(NAMESPACE, relative)), "path": relative,
            "kind": "audio_clip", "revision": 1,
            "fingerprint": sha256(content).hexdigest(), "bytes": len(content)}


def source_entity(key, record, gain):
    settings = {
        "clip": {"asset": record["id"]}, "gain": gain, "loop": False,
        "playback": "on_event", "bus": "effects",
    }
    # The standalone game submits committed contacts; no editor state machine is bound.
    return {"key": key, "name": key.replace("audio-", "").replace("-", " ").title(),
            "transform": {"position": [0,0,0], "rotation": [0,0,0], "scale": [1,1,1]},
            "components": [{"id": "source", "schema_version": 1, "enabled": True,
                            "data": {"kind": "audio_source", "settings": settings}}]}


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    records = []
    effects = []
    for category, choices in (("foot", FOOTSTEPS), ("staff", STAFF)):
        for surface, peaks in choices.items():
            master = f"{'footsteps' if category == 'foot' else 'staff'}_{'concrete_path' if surface == 'concrete' else surface}.wav"
            for variant, peak in enumerate(peaks):
                samples = read_clip(master, max(0., peak-.10), .36 if category=="foot" else .38)
                data = pcm(envelope(samples, .018, .075), .66 if category=="foot" else .56)
                key = f"audio-{category}-{surface}-{variant}"
                record = write_wave(key, data)
                records.append(record)
                effects.append(source_entity(key, record, .34 if category=="foot" else .25))
    hill = []
    for key, master, length, gain in [
        ("audio-lumina", "Magic-Fantasy-Shimmer_FANT133.wav", 1.8, .3),
        ("audio-transfer", "Magic-Wand-Upward-Motion_TTX031607.wav", .74, .19),
        ("audio-dawn", "OrchestraBellsMagi MA030103.wav", 4.2, .32),
    ]:
        record = write_wave(key, pcm(envelope(read_clip(master, 0, length), .015, length*.28), .63))
        records.append(record)
        hill.append(source_entity(key, record, gain))
    catalog_path = ASSETS / "asset-catalog.json"
    catalog = read_json(catalog_path)
    existing = {r["path"]:r for r in catalog["assets"]}
    # The exploration score is on hold. Remove its former catalog binding.
    existing.pop("audio/magician/exploration.wav", None)
    for record in records:
        old = existing.get(record["path"])
        if old:
            record["id"] = old["id"]
            record["revision"] = old["revision"] + (old["fingerprint"] != record["fingerprint"])
        existing[record["path"]] = record
    write_json(catalog_path, dict(catalog, assets=list(existing.values())))
    by_path = {record["path"]: record["id"] for record in records}
    for entity in effects:
        key = entity["key"]
        path = "audio/magician/" + key + ".wav"
        entity["components"][0]["data"]["settings"]["clip"]["asset"] = by_path[path]
    for name in MAPS + TITLES:
        file = ASSETS / "scenes" / (name + ".json")
        scene = read_json(file)
        cues = effects if name in MAPS else []
        if name == "chapel-of-light":
            cues = effects + hill
        keys = {cue["key"] for cue in cues} | {"audio-exploration"}
        order = {e["key"]: i for i, e in enumerate(scene["entities"])}
        scene["entities"] = [e for e in scene["entities"] if e["key"] not in keys] + cues
        scene["entities"].sort(key=lambda e: order.get(e["key"], len(order)))
        organization = scene.get("organization")
        if organization is not None:
            folders = organization.setdefault("folders", [])
            membership = organization.setdefault("root_membership", {})
            membership.pop("audio-exploration", None)
            if cues:
                if not any(folder.get("id") == "audio" for folder in folders):
                    folders.append({"id": "audio", "name": "Audio"})
                membership.update({entity["key"]: "audio" for entity in cues})
            elif "audio" not in membership.values():
                # These two title scenes no longer have an audio folder.
                organization["folders"] = [
                    folder for folder in folders
                    if folder.get("id") != "audio" or
                    any(child.get("parent") == "audio" for child in folders)
                ]
        write_json(file, scene)
    print(f"Prepared {len(records)} private runtime audio clips for {len(MAPS)+len(TITLES)} scenes.")


if __name__ == "__main__":
    main()
