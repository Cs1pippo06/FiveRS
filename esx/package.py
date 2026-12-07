"""Builds the es_extended resource of FiveRS ESX.

Takes es_extended from a checkout of esx_core, keeps the Lua parts that
the Rust modules still use (the configuration, the locales, the shared
modules, the compatibility tables and the NUI), and adds the two modules,
the client bridge and the Lua files of resource/.

    python -I esx/package.py <esx_core checkout> <output folder>

The output folder gets an es_extended folder, ready for resources/.
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path

ESX = Path(__file__).resolve().parent
REPO = ESX.parent

# The esx_core release that the Rust modules follow.
ESX_VERSION = "1.16.4"

# What the Rust modules replace: these files of es_extended are left out.
REPLACED = [
    "fxmanifest.lua",
    "server",
    "shared/main.lua",
    "client/functions.lua",
    "client/modules",
]
# Kept from the replaced folders: the compatibility tables.
KEPT = ["server/compat.lua"]


def build():
    """Builds both modules, with the local paths left out of them."""
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    flags = [
        f"--remap-path-prefix={REPO}=/fivers",
        f"--remap-path-prefix={home}=/cargo",
    ]
    config = "target.wasm32-wasip1.rustflags=[" + ", ".join(f'"{f}"' for f in flags).replace("\\", "/") + "]"
    subprocess.run(
        [
            "cargo", "build", "--release", "--target", "wasm32-wasip1",
            "--config", config,
            "-p", "es_extended", "-p", "es_extended_client",
        ],
        cwd=REPO,
        check=True,
    )
    return REPO / "target" / "wasm32-wasip1" / "release"


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source = Path(sys.argv[1]) / "[core]" / "es_extended"
    if not (source / "fxmanifest.lua").is_file():
        sys.exit(f"no es_extended in {source}")
    out = Path(sys.argv[2]) / "es_extended"
    if out.exists():
        sys.exit(f"{out} exists already")

    release = build()

    skip = {source / p for p in REPLACED}

    def ignore(folder, names):
        return [n for n in names if Path(folder) / n in skip]

    shutil.copytree(source, out, ignore=ignore)
    for path in KEPT:
        (out / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / path, out / path)

    for path in (ESX / "resource").rglob("*"):
        if path.is_file():
            target = out / path.relative_to(ESX / "resource")
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, target)

    shutil.copy2(release / "es_extended.wasm", out / "es_extended.wasm")
    shutil.copy2(release / "es_extended_client.wasm", out / "client.wasm")
    shutil.copy2(REPO / "tools" / "cargo-fivers" / "client" / "fivers-client.js", out / "fivers-client.js")
    print(f"es_extended (esx_core {ESX_VERSION}) in {out}")


if __name__ == "__main__":
    main()
