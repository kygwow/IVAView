"""Assemble installed notices from the locked target graph, including vendored fonts."""
import argparse
from pathlib import Path
from license_inventory import ROOT, inventory

EXTRA = ROOT / "packaging" / "licenses"


def read(file):
    raw = file.read_bytes()
    if b"\0" in raw:
        raise ValueError(f"Review non-text license {file.name}")
    try:
        return raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        return raw.decode("latin-1")


def supplement(name, expression):
    if name == "drm-fourcc":
        # The 2.2.0 crate declares MIT and names the author but omits the text.
        yield read(EXTRA / "objc-old.txt").replace("Steven Sheldon", "Daniel Franklin")
    elif name == "malloc_buf":
        yield read(EXTRA / "malloc.txt")
    elif name in {"block", "dispatch"}:
        yield read(EXTRA / "objc-old.txt")
    elif name.startswith(("block2", "objc")):
        yield read(EXTRA / "objc-old.txt")
        yield read(EXTRA / "objc2.txt")
    elif name == "npyz":
        attribution = "Copyright 2021 Michael Lamparski (npyz)\nCopyright 2018 Pavel Potoček (npy)"
        yield read(EXTRA / "objc-old.txt").replace("Copyright (c) Steven Sheldon", attribution)
    elif expression in {"BSL-1.0", "CC0-1.0"}:
        yield read(EXTRA / (expression + ".txt"))
    elif "Apache-2.0" in expression:
        yield read(ROOT / "LICENSE")
    else:
        raise ValueError(f"Missing notice for {name} ({expression})")


def bundle(target, output):
    licenses = {}
    lines = [
        "IVA View — Rust dependency notices",
        f"Target: {target}. Includes build and test dependencies.",
        "Sources for each unchanged crate are linked below. See Cargo.lock for hashes.",
        "License texts are grouped by number at the end of this document.",
        "For alternatives without packaged terms we use Apache-2.0 where offered.",
        "",
    ]
    for name, version, terms, repo, names, folder in inventory(target, include_folder=True):
        files = names.split(" | ") if names else []
        texts = [read(folder / file) for file in files]
        if not texts or name == "epaint_default_fonts":
            texts.extend(supplement(name, terms))
        refs = [licenses.setdefault(text.strip(), len(licenses) + 1) for text in texts if text.strip()]
        if not refs:
            raise ValueError(f"Empty notice for {name}")
        lines.extend([f"{name} {version}  |  {terms or names}  |  texts {refs}",
                      f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                      repo, names, ""])
    for text, i in licenses.items():
        lines.extend([f"========== {i} ==========", text, ""])
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines), encoding="utf-8")
    print(f"Included {len(licenses)} distinct texts for {target}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("target")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    bundle(args.target, args.output)
