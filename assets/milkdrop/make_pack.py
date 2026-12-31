"""Build assets/milkdrop/presets.bin, the MilkDrop presets built into the app, from projectM's
"Cream of the Crop" pack (https://github.com/projectM-visualizer/presets-cream-of-the-crop):

    git clone --depth 1 https://github.com/projectM-visualizer/presets-cream-of-the-crop.git cream
    python assets/milkdrop/make_pack.py cream

Keeps the presets that need no picture files (projectM makes its noise and blur textures
itself; the rest would come from the MilkDrop texture pack, which isn't built in), leaves out
the transition presets ("! Transition") and any listed in skip.txt, and packs them, sorted by
path, into ~1 MB runs, each compressed with xz on its own, so one preset reads by unpacking
~1 MB.

Layout, little-endian:
    b"MILKPAK1", u32 presets, u32 runs, u32 index bytes, the index (xz), then for each run
    u32 offset and u32 length (from the file's start), then the runs.
The index, unpacked: for each preset, u16 name length, its name (UTF-8: its path in the pack
without ".milk", "/" between folders), u16 run, u32 offset and u32 length in the unpacked run.
"""

import lzma
import pathlib
import re
import struct
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
RUN = 1_000_000
BUILT_IN = {"main", "blur1", "blur2", "blur3", "noise_lq", "noise_lq_lite", "noise_mq", "noise_hq", "noisevol_lq", "noisevol_hq"}
SAMPLER = re.compile(rb"sampler_([A-Za-z0-9_]+)")


def needs_pictures(text: bytes) -> bool:
    for m in SAMPLER.finditer(text):
        name = m.group(1).decode().lower()
        if name[:3] in ("fw_", "fc_", "pw_", "pc_"):
            name = name[3:]
        if name not in BUILT_IN:
            return True
    return False


def main(cream: pathlib.Path):
    skip = set()
    if (HERE / "skip.txt").exists():
        skip = {line.strip() for line in (HERE / "skip.txt").read_text(encoding="utf-8").splitlines() if line.strip() and not line.startswith("#")}
    presets = []
    # Straight from git's objects: some names in the pack aren't allowed in a Windows path,
    # so a checkout there leaves those files out.
    listing = subprocess.run(["git", "-C", str(cream), "ls-tree", "-r", "-z", "HEAD"], capture_output=True, check=True).stdout
    entries = []
    for item in listing.split(b"\0"):
        if not item:
            continue
        meta, path = item.split(b"\t", 1)
        path = path.decode("utf-8")
        if meta.split()[1] == b"blob" and path.endswith(".milk") and not path.startswith(("!", ".")):
            entries.append((path[: -len(".milk")], meta.split()[2]))
    cat = subprocess.Popen(["git", "-C", str(cream), "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    for name, sha in entries:
        cat.stdin.write(sha + b"\n")
        cat.stdin.flush()
        size = int(cat.stdout.readline().split()[2])
        text = cat.stdout.read(size)
        cat.stdout.read(1)
        if name in skip or needs_pictures(text) or b"\0" in text or len(text) > 96_000:
            continue
        presets.append((name, text))
    cat.stdin.close()
    cat.wait()
    presets.sort()

    runs, index, cur = [], b"", b""
    for name, text in presets:
        if len(cur) >= RUN:
            runs.append(cur)
            cur = b""
        n = name.encode("utf-8")
        index += struct.pack("<H", len(n)) + n + struct.pack("<HII", len(runs), len(cur), len(text))
        cur += text
    if cur:
        runs.append(cur)
    pack = lambda b: lzma.compress(b, preset=9 | lzma.PRESET_EXTREME)
    index_xz = pack(index)
    packed = [pack(r) for r in runs]
    head = b"MILKPAK1" + struct.pack("<III", len(presets), len(packed), len(index_xz)) + index_xz
    offset = len(head) + 8 * len(packed)
    table = b""
    for p in packed:
        table += struct.pack("<II", offset, len(p))
        offset += len(p)
    out = HERE / "presets.bin"
    out.write_bytes(head + table + b"".join(packed))
    print(f"{len(presets)} presets in {len(packed)} runs: {out.stat().st_size / 1e6:.2f} MB")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]).resolve())
