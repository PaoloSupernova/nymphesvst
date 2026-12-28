"""Turns the built plugins and launchers into release files.

usage: release.py TAG BUILDS OUT
BUILDS holds plugins-Windows.zip, plugins-macOS.zip, Supernova-Synths-Setup.exe and
Supernova-Synths-macOS.zip. OUT gets one zip per synth and system, the panel pictures,
SHA256SUMS.txt and the catalog.json that the launcher reads.
"""
import hashlib
import json
import pathlib
import shutil
import sys
import tomllib
import zipfile

root = pathlib.Path(__file__).parent.parent
tag, builds, out = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)


def version(crate):
    return tomllib.loads((root / crate / "Cargo.toml").read_text())["package"]["version"]


def entry(path):
    data = path.read_bytes()
    return {"file": path.name, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data)}


def keep(name):
    return entry(pathlib.Path(shutil.copy(builds / name, out / name)))


def package(source, synth, v, system):
    """One synth's VST3 bundle, entry by entry so that Mac permissions and signatures survive"""
    path, prefix = out / f"{synth}-{v}-{system}.zip", f"{synth}.vst3/"
    with zipfile.ZipFile(source) as src, zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as dst:
        found = [i for i in src.infolist() if i.filename.replace("\\", "/").startswith(prefix) and not i.is_dir()]
        if not found:
            sys.exit(f"{synth} is missing from {source}")
        for i in found:
            data = src.read(i)
            i.filename = i.filename.replace("\\", "/")
            dst.writestr(i, data, zipfile.ZIP_DEFLATED)
        dst.write(root / "LICENSE", "LICENSE")
    return entry(path)


synths = []
for s in tomllib.loads((root / "packaging/synths.toml").read_text())["synth"]:
    v = version(f"instruments/{s['id']}")
    picture = shutil.copy(root / f"docs/{s['id']}.png", out / f"{s['name']}-panel.png")
    synths.append({
        **s,
        "version": v,
        "picture": entry(pathlib.Path(picture)),
        "windows": package(builds / "plugins-Windows.zip", s["name"], v, "Windows"),
        "macos": package(builds / "plugins-macOS.zip", s["name"], v, "macOS"),
    })
launcher = {
    "version": version("apps/launcher"),
    "windows": keep("Supernova-Synths-Setup.exe"),
    "macos": keep("Supernova-Synths-macOS.zip"),
}
catalog = {"schema": 1, "tag": tag, "launcher": launcher, "synths": synths}
(out / "catalog.json").write_text(json.dumps(catalog, indent=1))
sums = [f"{entry(p)['sha256']}  {p.name}\n" for p in sorted(out.iterdir()) if p.name != "SHA256SUMS.txt"]
(out / "SHA256SUMS.txt").write_text("".join(sums))
print("".join(sums))
