"""Build a review inventory, not a redistribution clearance or a license bundle."""
import argparse
import csv
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def inventory(target):
    data = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
        cwd=ROOT,
    )
    packages = sorted(json.loads(data)["packages"], key=lambda p: (p["name"], p["version"]))
    for package in packages:
        if not package["source"]:
            continue
        folder = Path(package["manifest_path"]).parent
        files = {
            f.name for f in folder.iterdir()
            if f.is_file() and f.name.lower().startswith(
                ("license", "licence", "notice", "copyright", "copying", "unlicense")
            )
        }
        declared = package["license_file"]
        if declared and (folder / declared).is_file():
            files.add(declared)
        yield (package["name"], package["version"], package["license"] or "",
               package["repository"] or "", " | ".join(sorted(files)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=["x86_64-pc-windows-msvc", "aarch64-apple-darwin"])
    target = parser.parse_args().target
    rows = list(inventory(target))
    out = ROOT / "target" / f"rust-licenses-{target}.csv"
    out.parent.mkdir(exist_ok=True)
    with out.open("w", encoding="utf-8", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(("crate", "version", "expression", "repository", "candidate notices"))
        writer.writerows(rows)
    print(f"{out.name}: {len(rows)} dependencies, {sum(not row[-1] for row in rows)} without candidate notices")


if __name__ == "__main__":
    main()
