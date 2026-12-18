"""Check tracked public-facing files locally, without uploading file contents."""
import posixpath
import re
import subprocess
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
FILES = set(subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
            .decode("utf-8").rstrip("\0").split("\0"))
REQUIRED = {"LICENSE", "THIRD_PARTY.md", "HDF5-LICENSE.txt", "Cargo.lock",
            "README.md", "README.ko.md", "CODE_SIGNING.md", "PRIVACY.md", "docs/BUILD.md", "docs/FORMATS.md"}
PRIVATE = re.compile(r"(^|/)(?:\.env(?:\..*)?|settings\.json|target|Codecs|dist)(?:/|$)"
                     r"|\.(?:pfx|pem|key|pdb|exe|dll|dylib|log|dmp|dmg)$", re.I)
LINK = re.compile(r'\]\(([^ )]+)\)|(?:src|href)="([^"]+)"')
EXAMPLES = {"docs/examples/spiral.mat", "docs/examples/orbit-rgb.ome.tif",
            "docs/examples/profile.csv"}
errors = [f"Missing {p}" for p in sorted((REQUIRED | EXAMPLES) - FILES)]
for readme in ("README.md", "README.ko.md"):
    body = (ROOT / readme).read_text(encoding="utf-8")
    if "[Code signing policy](CODE_SIGNING.md)" not in body or "](PRIVACY.md)" not in body:
        errors.append(f"Missing signing or privacy policy link in {readme}")
for name in sorted(FILES):
    path = ROOT / name
    if PRIVATE.search(name) or (name.startswith("docs/examples/") and name not in EXAMPLES):
        errors.append(f"Review before publication: {name}")
    if not path.is_file():
        errors.append(f"Missing tracked file: {name}")
        continue
    if name in EXAMPLES or name.startswith("docs/images/"):
        with path.open("rb") as sample:
            header = sample.read(128)
        if not header or header.startswith(b"version https://git-lfs"):
            errors.append(f"Missing asset contents: {name}")
    if name.endswith(".md"):
        for match in LINK.finditer(path.read_text(encoding="utf-8")):
            url = urlsplit(match.group(1) or match.group(2))
            if url.scheme or url.netloc or not url.path:
                continue
            link = posixpath.normpath(posixpath.join(posixpath.dirname(name), unquote(url.path)))
            if link not in FILES and not any(f.startswith(link + "/") for f in FILES):
                errors.append(f"{name} has an unresolved link to {link}")
if errors:
    raise SystemExit("\n".join(errors))
print(f"Checked {len(FILES)} tracked files, example assets and local documentation links.")
