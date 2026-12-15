#!/usr/bin/env python3
"""Package HollowX module/ directory into a flashable Magisk/KernelSU ZIP."""
import datetime
import os
import zipfile


def ensure_lf(file_path: str) -> None:
    with open(file_path, "rb") as f:
        data = f.read()
    if b"\r\n" in data:
        with open(file_path, "wb") as f:
            f.write(data.replace(b"\r\n", b"\n"))


def main() -> None:
    root = os.path.dirname(os.path.abspath(__file__))
    module_dir = os.path.join(root, "module")
    output_dir = os.path.join(root, "output")
    os.makedirs(output_dir, exist_ok=True)

    for r, _, files in os.walk(module_dir):
        for fn in files:
            if fn.endswith(".sh"):
                ensure_lf(os.path.join(r, fn))

    ts = datetime.datetime.now().strftime("%Y%m%d_%H%M%S")
    zip_path = os.path.join(output_dir, f"HollowX_{ts}.zip")
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as zf:
        for r, _, files in os.walk(module_dir):
            for fn in files:
                if fn == ".gitignore":
                    continue
                fp = os.path.join(r, fn)
                zf.write(fp, os.path.relpath(fp, module_dir))
    print(f"Created {zip_path} ({os.path.getsize(zip_path) / (1024 * 1024):.2f} MB)")


if __name__ == "__main__":
    main()
