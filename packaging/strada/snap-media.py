#!/usr/bin/env python3
"""Stage Ubuntu's media tools and their runtime dependencies for the local core26 build."""
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(sys.argv[1])
triplet = "x86_64-linux-gnu"
lib = root / "usr/lib/strada-media"
lib.mkdir(parents=True)
base = Path("/snap/core26/current/usr/lib") / triplet
platform = Path("/snap/gnome-core26/current/usr/lib") / triplet
if not base.is_dir() or not platform.is_dir():
    sys.exit("The core26 and gnome-core26 runtimes are required")
staged_sources = set()


def stage(source, destination):
    source = source.resolve(strict=True)
    if not source.is_relative_to("/usr"):
        sys.exit(f"Unexpected dependency outside /usr: {source}")
    staged_sources.add(str(source))
    shutil.copyfile(source, destination)
    destination.chmod(0o755 if destination.parent.name == "bin" else 0o644)


def patch(binary, path):
    subprocess.run(["patchelf", "--force-rpath", "--set-rpath", path, binary], check=True)


(root / "gnome-platform/usr/lib" / triplet).mkdir(parents=True, exist_ok=True)
stage(Path("/usr/bin/bwrap"), root / "usr/bin/bwrap")
for name in ("ffmpeg", "ffprobe", "strada"):
    binary = root / "usr/bin" / name
    tool = binary if name == "strada" else Path("/usr/bin") / name
    if name != "strada":
        stage(tool, binary)
    listing = subprocess.check_output(["ldd", tool], env={"PATH": "/usr/bin", "LC_ALL": "C"}, text=True)
    for line in listing.splitlines():
        if " => " not in line:
            continue
        soname, _, filename, *_ = line.split()
        if (base / soname).exists() or (lib / soname).exists():
            continue
        if name == "strada" and (platform / soname).exists():
            continue
        stage(Path(filename), lib / soname)
    if name != "strada":
        patch(binary, "/usr/lib/strada-media")

# PulseAudio loads its private library through a distro-specific search path.
for pulse in lib.glob("libpulse.so.*"):
    patch(pulse, "/usr/lib/strada-media")

owners = subprocess.check_output(["dpkg-query", "-S", *sorted(staged_sources)], text=True)
packages = {line.split(":")[0] for line in owners.splitlines()}
for package in sorted(packages):
    copyright_file = Path("/usr/share/doc") / package / "copyright"
    output = root / "usr/share/doc" / package
    output.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(copyright_file, output / "copyright")

# Bubblewrap starts the renderer with a clean environment and a read-only /usr.
patch(root / "usr/bin/strada", "/usr/lib/strada-gnome:/usr/lib/strada-media")
