"""Derive both app versions and the public download page from the same release."""
import os
from pathlib import Path
import re
import sys

version = os.environ["VERSION"]
assert re.fullmatch(r"\d+\.\d{1,2}\.\d{1,2}", version)
base = "2.0.61"


def update(filename, before, after):
    path = Path(filename)
    text = path.read_text(encoding="utf-8")
    if before not in text:
        raise ValueError(f"Missing {before} in {filename}")
    path.write_text(text.replace(before, after), encoding="utf-8", newline="\n")


if sys.argv[1:] == ["site"]:
    sums = Path("dist/SHA256SUMS.txt").read_text()
    Path("docs/SHA256SUMS.txt").write_text(sums)
    page = "docs/index.html"
    update(page, base, version)
    for line in sums.splitlines():
        digest, name = line.split()
        platform = "Windows" if name.endswith(".exe") else "Android"
        assert re.fullmatch("[a-f0-9]{64}", digest)
        size = round((Path("dist") / name).stat().st_size / 1048576, 1)
        update(page, f"{{{{{platform}_SIZE}}}}", str(size).replace(".", ","))
        update(page, f"{{{{{platform}_HASH}}}}", digest)
else:
    for path in ("android/gradle/libs.versions.toml", "desktop/native/Cargo.toml",
                 "android/installer/windows/Vyse.iss", "desktop/native/packaging/windows/vyse-native.rc"):
        update(path, base, version)
    update("desktop/native/Cargo.lock", f'name = "vyse-native"\nversion = "{base}"',
           f'name = "vyse-native"\nversion = "{version}"')
    update("desktop/native/packaging/windows/vyse-native.rc", base.replace(".", ",") + ",0",
           version.replace(".", ",") + ",0")
