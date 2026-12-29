"""Bake the original score and cue layers. Run with an FFmpeg executable."""
from pathlib import Path
from hashlib import sha256
import json
import subprocess
import sys
import uuid
import wave

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "authoring/audio/Resonance"
ASSETS = ROOT / "assets"
AUDIO = ASSETS / "audio"
MAGIC = AUDIO / "magician"


def bake(path, source, filters):
    pcm = subprocess.check_output([sys.argv[1], "-v", "error", "-i", source,
        "-af", filters, "-ac", "1", "-ar", "16000", "-f", "s16le", "pipe:1"])
    assert 8000 < len(pcm) < 2097152
    with wave.open(str(path), "wb") as stream:
        stream.setparams((1, 2, 16000, 0, "NONE", "not compressed"))
        stream.writeframes(pcm)


def write(path, doc):
    raw = json.dumps(doc, indent=2, ensure_ascii=False).encode()
    if not path.exists() or path.read_bytes().endswith(b"\n"):
        raw += b"\n"
    path.write_bytes(raw)


def main():
    bake(AUDIO/"first-light.wav", next(ART.glob("music-48s-*.wav")),
         "highpass=f=50,afade=in:d=0.38,afade=out:st=45.9:d=2.1,volume=1.6dB")
    write(AUDIO/"soundtrack.json", dict(schema_version=1, music="audio/first-light.wav"))
    swoop = next(ART.glob("music-9s-*.wav"))
    # Only the first impact on the source reel has useful signal.
    bake(MAGIC/"arc.wav", swoop,
         "atrim=start=1.12:end=2.54,asetpts=PTS-STARTPTS,afade=in:d=0.025,afade=out:st=1.1:d=0.31,volume=1.8dB")
    bake(MAGIC/"glass.wav", MAGIC/"audio-ah-14562559.wav",
         "atrim=end=1.85,areverse,highpass=f=460,afade=in:d=0.12,afade=out:st=1.77:d=0.08,volume=1dB")
    bake(MAGIC/"rush.wav", swoop,
         "atrim=start=1.16:end=2.33,asetpts=PTS-STARTPTS,asetrate=29500,lowpass=f=570,afade=in:d=0.03,afade=out:st=1.4:d=0.45,volume=2dB")
    path = ASSETS/"asset-catalog.json"
    data = json.loads(path.read_bytes())
    scenes = ["colorless-valley","forgotten-forest","hollow-mountains","chapel-of-light",
              "crystal-caverns","mirror-lake","eternal-city","heart-of-creation"]
    cues = {}
    for name, title, gain in [("arc","Cast / Pressure",.73),("glass","Reflection / Gather",.64),
                              ("rush","Encounter / Rush",.87)]:
        key = "audio-resonance-" + name
        uid = str(uuid.uuid5(uuid.NAMESPACE_URL, "magician/sound/" + key))
        raw = (MAGIC/(name+".wav")).read_bytes()
        record = dict(id=uid,path=f"audio/magician/{name}.wav",kind="audio_clip",
                      revision=1,fingerprint=sha256(raw).hexdigest(),bytes=len(raw))
        old = next((a for a in data["assets"] if a["id"]==uid),None)
        if old:
            record["revision"]=old["revision"]+(record["fingerprint"]!=old["fingerprint"])
            old.update(record)
        else:
            data["assets"].append(record)
        cues[name] = key, title, uid, gain
    write(path, data)
    for scene in scenes:
        p = ASSETS/f"scenes/{scene}.json"
        s = json.loads(p.read_bytes())
        for name in ["arc","glass","rush"]:
            if name=="glass" and scene not in scenes[5:]:
                continue
            if name=="rush" and scene not in scenes[4:]:
                continue
            key,title,uid,gain = cues[name]
            e = dict(key=key,name=title,transform=dict(position=[0,0,0],rotation=[0,0,0],scale=[1,1,1]),
                     components=[dict(id="source",schema_version=1,enabled=True,data=dict(kind="audio_source",
                     settings=dict(clip=dict(asset=uid),gain=gain,loop=False,playback="on_event",bus="effects")))])
            old = next((b for b in s["entities"] if b["key"]==key),None)
            if old:
                old.update(e)
            else:
                s["entities"].append(e)
            s["organization"]["root_membership"][key] = s["organization"]["root_membership"]["audio-local-23"]
        write(p,s)


if __name__ == "__main__":
    main()
