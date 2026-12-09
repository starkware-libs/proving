#!/usr/bin/env python3
"""
Prints the Rust version that the repository pins for a toolchain, read from the `channel` of the
toolchain file that pins it.
"""

import argparse
import tomllib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]

# The toolchain file that pins each toolchain, relative to the repository root.
TOOLCHAIN_FILES = {
    "nightly": "rust-toolchain.toml",
    "stable": "ensure-verifier-no_std/rust-toolchain.toml",
}


def main():
    """
    Prints the pinned version of the toolchain that `--toolchain` names.
    """
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain", required=True, choices=TOOLCHAIN_FILES)
    args = parser.parse_args()
    with open(REPO_ROOT / TOOLCHAIN_FILES[args.toolchain], "rb") as f:
        print(tomllib.load(f)["toolchain"]["channel"])


if __name__ == "__main__":
    main()
