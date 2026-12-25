#!/usr/bin/env python3
"""Generate the Flatpak Builder inputs from a committed release and Cargo.lock."""
import argparse
import json
from pathlib import Path
import subprocess
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("output", type=Path)
parser.add_argument("--repository", default="https://github.com/Shreeshim/Strada.git")
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
lock = subprocess.check_output(["git", "show", "HEAD:Cargo.lock"], cwd=root, text=True)
sources = [{"type": "git", "url": args.repository, "commit": commit}]
for package in tomllib.loads(lock)["package"]:
    if "source" not in package:
        continue
    if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
        raise ValueError(f"Unsupported Cargo source for {package['name']}")
    name = package["name"]
    stem = f"{name}-{package['version']}"
    dest = f"vendor/{stem}"
    sources.extend([
        {"type": "archive", "archive-type": "tar-gzip", "dest": dest,
         "url": f"https://static.crates.io/crates/{name}/{stem}.crate",
         "sha256": package["checksum"]},
        {"type": "inline", "dest": dest, "dest-filename": ".cargo-checksum.json",
         "contents": json.dumps({"package": package["checksum"], "files": {}})},
    ])
sources.append({"type": "inline", "dest": ".cargo", "dest-filename": "config.toml",
                "contents": '[source.crates-io]\nreplace-with = "vendored"\n[source.vendored]\ndirectory = "vendor"\n'})
app_id = "io.github.shreeshim.Strada"
manifest = {
    "app-id": app_id, "runtime": "org.gnome.Platform", "runtime-version": "51",
    "sdk": "org.gnome.Sdk", "sdk-extensions": ["org.freedesktop.Sdk.Extension.rust-stable"],
    "command": "strada",
    "finish-args": ["--share=ipc", "--share=network", "--socket=wayland",
                    "--socket=fallback-x11", "--socket=pulseaudio", "--device=dri",
                    "--filesystem=home", "--filesystem=/media", "--filesystem=/mnt",
                    "--filesystem=/run/media", "--filesystem=xdg-run/gvfs",
                    "--talk-name=org.gtk.vfs.*", "--talk-name=org.freedesktop.FileManager1"],
    "modules": [
        {"name": "poppler", "buildsystem": "simple", "build-commands": ["bash poppler.sh"],
         "sources": [
             {"type": "archive", "url": "https://poppler.freedesktop.org/poppler-26.12.0.tar.xz",
              "sha256": "1c15f3b4ce790e30bc3c4d32d98efb068a4d48701820ea377d257ced083be024"},
             {"type": "inline", "dest-filename": "poppler.sh",
              "contents": subprocess.check_output(["git", "show", "HEAD:packaging/strada/poppler.sh"],
                                                  cwd=root, text=True)}]},
        {"name": "strada", "buildsystem": "simple",
         "build-options": {"append-path": "/usr/lib/sdk/rust-stable/bin",
                           "env": {"STRATA_UPDATER": "disabled", "STRATA_INTEGRATIONS": "package",
                                   "STRATA_BUILD_COMMIT": commit, "CARGO_PROFILE_RELEASE_LTO": "false",
                                   "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "16"}},
         "build-commands": ["cargo build --frozen --release --bin strada",
                            "packaging/strada/assets.sh /app target/release/strada"],
         "sources": sources},
    ],
}
args.output.mkdir(parents=True, exist_ok=True)
(args.output / f"{app_id}.json").write_text(json.dumps(manifest, indent=2) + "\n")
