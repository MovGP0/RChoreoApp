"""Assemble the Pages project from the artifacts of one workflow run (Python 3.11+)."""
import hashlib
import os
from pathlib import Path
import shutil
import struct
import sys
import tomllib
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]


def verify_executable(path, expected_machine):
    with path.open("rb") as binary:
        if binary.read(2) != b"MZ":
            raise ValueError(f"{path} is not a Windows executable")
        binary.seek(0x3C)
        binary.seek(int.from_bytes(binary.read(4), "little"))
        if binary.read(6) != struct.pack("<4sH", b"PE\0\0", expected_machine):
            raise ValueError(f"Incorrect Windows architecture for {path}")


def package(artifacts, output):
    shutil.copytree(ROOT / "website", output)
    downloads = output / "downloads"
    downloads.mkdir()
    with ZipFile(artifacts / "rchoreo_wasm-web.zip") as web:
        web.extractall(output / "app")
    for item in ("index.html", "app_icon.svg", "pkg/rchoreo_wasm.js", "pkg/rchoreo_wasm_bg.wasm"):
        if not (output / "app" / item).stat().st_size:
            raise ValueError(f"Empty web asset {item}")

    for arch, machine in (("x64", 0x8664), ("arm64", 0xAA64)):
        path = downloads / f"ChoreoApp-windows-{arch}.exe"
        with ZipFile(artifacts / f"rchoreo_desktop-windows-{arch}.zip") as archive:
            with archive.open("rchoreo_desktop.exe") as binary, path.open("wb") as target:
                shutil.copyfileobj(binary, target)
        verify_executable(path, machine)

    apk = downloads / "ChoreoApp-android.apk"
    shutil.copyfile(artifacts / "rchoreo_android.apk", apk)
    with ZipFile(apk) as android:
        for abi in ("arm64-v8a", "x86_64"):
            if not android.getinfo(f"lib/{abi}/librchoreo_android.so").file_size:
                raise ValueError(f"Empty Android library for {abi}")

    html = output / "index.html"
    page = html.read_text(encoding="utf-8")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8-sig"))["workspace"]["package"]["version"]
    page = page.replace("{{version}}", version).replace("{{revision}}", os.environ["GITHUB_SHA"][:8])
    checksums = []
    for path in sorted(downloads.iterdir()):
        if f'href="./downloads/{path.name}"' not in page:
            raise ValueError(f"Missing download link for {path.name}")
        with path.open("rb") as binary:
            digest = hashlib.file_digest(binary, "sha256").hexdigest()
        checksums.append(f"{digest}  {path.name}\n")
        page = page.replace("{{" + path.name + "}}", f"{path.stat().st_size / 1_000_000:.1f} MB")
    if "{{" in page:
        raise ValueError("Unresolved homepage placeholders")
    (downloads / "SHA256SUMS").write_bytes("".join(checksums).encode())
    html.write_text(page, encoding="utf-8")
    icons = ROOT / "crates/material3/assets/icons"
    for icon in ("Android", "MicrosoftWindows", "Github", "DownloadOutline", "ArrowTopRight"):
        shutil.copyfile(icons / f"{icon}.svg", output / f"{icon}.svg")


if __name__ == "__main__":
    package(Path(sys.argv[1]), Path(sys.argv[2]))
