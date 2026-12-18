"""Build a review inventory, not a redistribution clearance or a license bundle."""
import argparse
import csv
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def inventory(target, include_folder=False):
    data = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
        cwd=ROOT,
    )
    packages = sorted(json.loads(data)["packages"], key=lambda p: (p["name"], p["version"]))
    for package in packages:
        if not package["source"]:
            continue
        folder = Path(package["manifest_path"]).parent
        # Include vendored notices and fonts in subdirectories, keeping paths
        # relative to the crate. The report itself never needs local paths.
        files = set()
        for f in folder.rglob("*"):
            if not f.is_file() or f.is_symlink():
                continue
            name = f.name.lower()
            if (name.startswith(("license", "licence", "notice", "copyright", "copying", "unlicense"))
                    or name in {"ofl.txt", "ufl.txt"}
                    or name.endswith(("-license.txt", "-license.md"))
                    or (f.suffix == ".txt" and f.with_suffix(".ttf").is_file())):
                files.add(f.relative_to(folder).as_posix())
        declared = package["license_file"]
        if declared and (folder / declared).is_file():
            files.add(declared)
        row = (package["name"], package["version"], package["license"] or "",
               package["repository"] or "", " | ".join(sorted(files)))
        yield (*row, folder) if include_folder else row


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
