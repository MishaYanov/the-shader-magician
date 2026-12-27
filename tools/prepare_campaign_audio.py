"""Prepare scene-bound campaign effects from private WAV masters. Run at game root.

Place licensed originals in assets/SFX/AudioHero/<subject>/<track>.wav.
Use --allow-drafts only for local testing while masters are outstanding.
The draft substitutions are named in the Editor and in the build report.
"""
import argparse
from array import array
from dataclasses import dataclass
from hashlib import sha256
import io
from math import sqrt
import sys
from pathlib import Path
from uuid import uuid5
import wave

from prepare_movement_audio import (
    ASSETS, MASTERS, NAMESPACE, OUTPUT, RATE, envelope, pcm, read_clip,
    read_json, source_entity, write_json,
)

SCENES = {
    "V": "colorless-valley", "F": "forgotten-forest", "M": "hollow-mountains",
    "P": "chapel-of-light", "C": "crystal-caverns", "L": "mirror-lake",
    "E": "eternal-city", "H": "heart-of-creation", "T": "main", "R": "restored-title",
}
ALL = "VFMPCLEH"
# IDs are frozen from the original inventory. Adding a new master never renumbers them.
LOCAL = {
    0: "059_deep-spell_Nitro-HE", 5: "Burst MET01_46", 6: "CRYSTAL-SING_GEN-HDF-09030",
    16: "Horror-Spell_GEN-HD4-41716", 21: "Magic-Fantasy-Electrical-Zaps_FANT106",
    22: "Magic-Fantasy-Shimmer_FANT133", 23: "Magic-Fantasy-Swishing-Zap_FANT151",
    24: "Magic-Wand-Upward-Motion_TTX031607", 26: "Magical-Stepping-Stones_TTX031803",
    28: "MonsterGrowl MON01_72_4", 36: "Sci-Fi-Fantasy-Magic-Spell_GEN-HD4-43508",
    37: "Sci-Fi-Fantasy-Magic-Spell_GEN-HD4-43509", 40: "Sound-Design-Lightning-Thunder-Elec_B08-03146",
    42: "SynthVarious EC02_43_4", 47: "WindEerie BSZ01_93_2",
    48: "footsteps_concrete_path", 49: "footsteps_grass", 50: "footsteps_pavement",
    51: "footsteps_road", 52: "footsteps_rock", 53: "footsteps_wood",
    56: "staff_grass", 57: "staff_rock", 58: "staff_wood",
}


@dataclass(frozen=True)
class Cut:
    subject: str
    title: str
    scenes: str
    start: float
    duration: float
    gain: float
    # Optional substitute local number and position. Never substitute malformed files.
    draft: tuple[int, float] | None = None


CUTS = {
    "local-0": Cut("spells", "Terra resonance", "M", .2, .9, .27),
    "local-6": Cut("spells", "Blue crystal", "C", .6, .72, .22),
    "local-16": Cut("caverns", "Falling grit", "C", 1.9, 1.1, .34),
    "local-21": Cut("spells", "Returning bolt", "LH", .69, .65, .28),
    "local-22": Cut("spells", "Shimmer", ALL, .04, .85, .26),
    "local-23": Cut("spells", "Staff swish", ALL, .23, .5, .29),
    "local-24": Cut("spells", "Relay", "P", 0, .64, .22),
    "local-28": Cut("caverns", "Capture growl", "C", .03, 1.1, .35),
    "local-36": Cut("spells", "Passage", ALL, .86, 1.3, .26),
    "local-37": Cut("spells", "Air lift", "PC", .04, .49, .24),
    "local-42": Cut("spells", "Ward contact", "VFMPLEH", 0, .23, .32),
    "local-47": Cut("restored", "Cavern air", "C", .15, 8., .13),
    "local-50": Cut("animals", "Skid", "VFH", 1.94, .44, .29),
    "local-52": Cut("player", "Settle", ALL, .7, .23, .29),
    "local-53": Cut("player", "Hard landing", ALL, 0, .32, .29),
    "local-56": Cut("forest", "Leaves", "VFH", .38, .57, .23),
    "local-57": Cut("player", "Selection", ALL+"TR", .23, .15, .21),
    "local-58": Cut("player", "Wood contact", ALL, 1.42, .39, .31),

    "ah-14683903": Cut("animals", "Hoof stamp", "VFH", 0, .53, .43, (53, 0)),
    "ah-58005895": Cut("animals", "Passing charge", "VF", 2.65, 1.7, .37, (51, 0)),
    "ah-14558218": Cut("animals", "Horse toss", "F", 0, 1.2, .34, (28, .14)),
    "ah-14619712": Cut("animals", "Goat scrape", "M", 0, .69, .4, (57, .21)),
    "ah-14661962": Cut("animals", "Goat alert", "M", 0, 1.1, .32, (28, .48)),
    "ah-14492124": Cut("spells", "Slab movement", "M", .68, .3, .34, (16, 2.17)),
    "ah-14564915": Cut("caverns", "Giant step", "C", 0, .82, .42, (53, 1.8)),
    "ah-14672735": Cut("caverns", "Claw scrape", "C", 0, .67, .39, (5, .12)),
    "ah-14513833": Cut("caverns", "Rock fracture", "CE", 0, .72, .42, (40, .51)),
    "ah-14490258": Cut("spells", "Specula catch", "LE", 0, .64, .33, (26, .19)),
    "ah-14490258-release": Cut("spells", "Specula release", "LE", .85, .88, .32, (42, .32)),
    "ah-14490258-pickup": Cut("player", "Glass pickup", "VFMPLE", 0, .23, .24, (26, .57)),
    "ah-14562559": Cut("spells", "Bell", "PL", 0, 2.3, .37, (26, .56)),
    "ah-14683816": Cut("city", "Bull breath", "E", 0, .77, .45, (28, .08)),
    "ah-14662633": Cut("city", "Iron diversion", "E", 0, .9, .39, (42, 0)),
    "ah-14507004": Cut("city", "Pressure", "E", 0, .8, .34, (5, .29)),
    "ah-14520844": Cut("city", "Flame jet", "E", 0, .6, .37, (16, 1.24)),
    "ah-14582001": Cut("spells", "Ignis launch", "EH", 0, 1.1, .4, (40, .47)),
    "ah-14588441": Cut("awakening", "First tick", "H", 0, .39, .41, (58, .02)),
    "ah-14639725": Cut("awakening", "Wing flutter", "FH", 1.29, .48, .29, (49, .21)),
    "ah-14685929": Cut("awakening", "Swallow", "FH", 0, .38, .26, (26, .22)),
    "ah-14584458": Cut("awakening", "River ripple", "FH", 1.64, .65, .27, (48, .29)),
    "ah-14633503": Cut("restored", "Painted river", "FH", 1., 8., .15, (47, .3)),
    "ah-14652757": Cut("restored", "Canopy", "PHF", .4, 8., .16, (47, .2)),
    "ah-14591755": Cut("restored", "Mountain air", "MCH", .5, 8., .15, (47, 1.)),
    "ah-14591755-glide": Cut("spells", "Velora glide", "C", 1., .35, .19, (47, .8)),
    "ah-14509218": Cut("restored", "Garden birds", "VFHTR", .5, 8., .15, (47, .33)),
    "ah-19899949": Cut("restored", "Pier water", "L", .05, 8., .15, (47, .51)),
    "ah-14543328": Cut("restored", "Embers", "E", .38, 8., .16, (16, 2.35)),
    "ah-30014971": Cut("player", "Damage", ALL, 0, .38, .4, (53, 1.86)),
    "ah-14642341": Cut("spells", "Sample", "VH", 0, .48, .31, (48, .32)),
    "ah-14663489": Cut("spells", "Paint splash", "VH", 0, .69, .31, (21, .7)),
    "ah-14620520": Cut("spells", "Unfold barrier", "VFMPLE", 0, .83, .35, (49, .21)),
    "ah-29984852": Cut("spells", "Mirror strike", "CL", 0, .62, .36, (42, .02)),
    "ah-29984852-break": Cut("caverns", "Crystal fragments", "C", .318, .42, .33, (5, .8)),
    "ah-30002843": Cut("player", "Robe", ALL, 6.12, .62, .24, (49, .22)),
    "ah-14619571": Cut("player", "Next page", ALL, 0, .51, .27, (56, .47)),
    "ah-14619571-back": Cut("player", "Previous page", ALL, .64, .51, .27, (56, 2.1)),
    "ah-14648400": Cut("player", "Uncork", "VFMPLE", 0, .42, .31, (48, 1.71)),
}


def resolve(allow_drafts):
    sources = {}
    missing = []
    for name, cut in CUTS.items():
        kind, number, *_ = name.split("-")
        if kind == "local":
            sources[name] = (Path(LOCAL[int(number)] + ".wav"), cut.start, False)
            continue
        files = list((MASTERS / "AudioHero").glob(f"*/{number}.wav"))
        if len(files) > 1:
            raise ValueError(f"Multiple originals for {number}: {files}")
        if files:
            sources[name] = (files[0].relative_to(MASTERS), cut.start, False)
        else:
            missing.append(number)
            local, offset = cut.draft
            sources[name] = (Path(LOCAL[local] + ".wav"), offset, True)
    if missing and not allow_drafts:
        raise SystemExit("Missing AudioHero masters: " + ", ".join(sorted(set(missing))))
    return sources


def render(cut, source, start, details=None):
    bed = cut.subject == "restored"
    # Keep sparse leading room tone in beds. For one-shots, crop the quiet lead
    # to within 12 ms of the first strong transient for immediate input response.
    with wave.open(str(MASTERS / source), "rb") as master:
        width, channels, rate = master.getsampwidth(), master.getnchannels(), master.getframerate()
        if width not in (2, 3) or channels not in (1, 2) or rate <= 0:
            raise ValueError(f"Expected 16/24-bit mono/stereo PCM for {source}, got {master.getparams()}")
        if round(start * rate) >= master.getnframes():
            raise ValueError(f"Crop begins past the end of {source} at {start}s")
    samples = read_clip(str(source), start, cut.duration + (0 if bed else 2.4))
    if not samples or max(map(abs, samples)) < 2:
        raise ValueError(f"No audible samples in {source} at {start}")
    if not bed:
        threshold = max(map(abs, samples)) * .115
        first = next(i for i, v in enumerate(samples) if abs(v) >= threshold)
        skip = max(0, first - round(.012 * RATE))
        samples = samples[skip:]
        start += skip / RATE
    size = round(cut.duration * RATE)
    samples = samples[:size]
    fade = min(.5 if bed else .085, len(samples) / RATE * .23)
    envelope(samples, .45 if bed else .003, fade)
    peak = max(map(abs, samples))
    if peak < 2:
        raise ValueError(f"Silent cut for {cut.title} from {source} at {start}s")
    # Give transients headroom. Peak matching alone makes sustained tones and
    # overlapping ambience much louder than footfalls and short warning sounds.
    rms = sqrt(sum(x*x for x in samples) / len(samples))
    target = min(.72, (.12 if bed else .17) * peak / rms)
    data = pcm(samples, target)
    if details is not None:
        details.update(trim_start_seconds=round(start, 5), duration_seconds=len(data) / RATE,
                       source_bits=width * 8, source_channels=channels, source_hz=rate,
                       peak=round(target, 4), rms=round(target * rms / peak, 4))
    if bed:
        data.extend(array("h", [0]) * (size - len(data)))
    buffer = io.BytesIO()
    with wave.open(buffer, "wb") as audio:
        audio.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        audio.writeframes(data.tobytes())
    return buffer.getvalue()


def bind_scene(code, scene, records, drafts):
    members = scene["organization"]["root_membership"]
    folders = scene["organization"]["folders"]
    if not any(folder["id"] == "audio" for folder in folders):
        folders.append({"id": "audio", "name": "Audio"})
    owned = {f"audio-{name}" for name in CUTS}
    entities = [e for e in scene["entities"] if e["key"] not in owned]
    for key in owned:
        members.pop(key, None)
    for name, cut in CUTS.items():
        if code not in cut.scenes:
            continue
        key = "audio-" + name
        source = source_entity(key, records[name], cut.gain)
        prefix = "Local draft / " if name in drafts else ""
        source["name"] = prefix + cut.subject.title() + " / " + cut.title
        members[key] = "audio"
        entities.append(source)
    if code == "L":
        pier = next(e for e in entities if e["key"] == "audio-pier")
        pier["components"][0]["data"]["settings"]["clip"]["asset"] = records["ah-14562559"]["id"]
    scene["entities"] = entities


def prepare(allow_drafts):
    sources = resolve(allow_drafts)
    # The Editor keeps an empty lock file on disk even after closing. Take
    # the advisory lock for the whole read/modify/write pass, never remove it.
    with (ASSETS / ".engine-asset-catalog.lock").open("a+b") as lock:
        try:
            if sys.platform == "win32":
                import msvcrt
                lock.seek(0)
                msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as exc:
            raise SystemExit("Asset catalog is currently locked by the Editor") from exc
        publish(sources)


def publish(sources):
    catalog_file = ASSETS / "asset-catalog.json"
    catalog = read_json(catalog_file)
    existing = {r["path"]: r for r in catalog["assets"]}
    records, clips, report = {}, {}, {}
    drafts = {name for name, (_, _, draft) in sources.items() if draft}
    for name, (source, start, draft) in sources.items():
        key = "audio-" + name
        dest = OUTPUT / (key + ".wav")
        path = dest.relative_to(ASSETS).as_posix()
        details = {}
        content = render(CUTS[name], source, start, details)
        clips[dest] = content
        digest = sha256(content).hexdigest()
        record = existing.get(path, {"id": str(uuid5(NAMESPACE, path)), "path": path,
                                     "kind": "audio_clip", "revision": 0})
        record["revision"] += int(record.get("fingerprint") != digest)
        record.update(fingerprint=digest, bytes=len(content))
        records[name] = existing[path] = record
        report[key] = {**details, "source": (MASTERS / source).as_posix(), "start": start,
                       "local_draft": draft, "output": path, "sha256": digest,
                       "scenes": [SCENES[c] for c in CUTS[name].scenes]}
    scenes = {}
    for code, title in SCENES.items():
        path = ASSETS / "scenes" / (title + ".json")
        scene = read_json(path)
        bind_scene(code, scene, records, drafts)
        scenes[path] = scene
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for dest, data in clips.items():
        if not dest.exists() or dest.read_bytes() != data:
            dest.write_bytes(data)
    write_json(catalog_file, dict(catalog, assets=list(existing.values())))
    for path, scene in scenes.items():
        write_json(path, scene)
    Path("build").mkdir(exist_ok=True)
    write_json(Path("build/campaign-audio.json"), report)
    print(f"Prepared {len(clips)} clips for {len(scenes)} scenes, {len(drafts)} local drafts.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--allow-drafts", action="store_true",
                        help="Use labeled local substitutes for missing AudioHero masters")
    prepare(parser.parse_args().allow_drafts)

