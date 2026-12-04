#!/usr/bin/env python3
"""Fail when the built UI's Home page is too big to load (spec 0013, SC-1).

Follows the scripts and styles the Home page loads (its tags, then the imports
of each script), adds their gzip sizes (the server's compressed transfer) and
checks two limits: the total, and the largest single script. Fonts are left
out, because a browser downloads only the subsets a page uses and gzip does
not shrink them.

Usage: check-static-size.py <dist-dir> [--total-kb N] [--largest-js-kb N]
"""
import argparse
import gzip
import re
import sys
from pathlib import Path

ASSET = re.compile(r'/_astro/([A-Za-z0-9._-]+\.(?:js|css))')
IMPORT = re.compile(r'(?:from|import)\s*\(?\s*["\']\./([A-Za-z0-9._-]+\.js)["\']')
KB = 1024
GZIP_LEVEL = 6


def gzip_size(path: Path) -> int:
    return len(gzip.compress(path.read_bytes(), compresslevel=GZIP_LEVEL))


def home_assets(dist: Path) -> dict[str, int]:
    """Gzip size of every file Home loads, keyed by file name."""
    astro = dist / "_astro"
    pending = ASSET.findall((dist / "index.html").read_text())
    sizes: dict[str, int] = {}
    while pending:
        name = pending.pop()
        if name in sizes:
            continue
        if not (astro / name).exists():
            # A silent skip would let the gate pass without measuring the file.
            sys.exit(f"check-static-size: {name} is referenced but missing from {astro}")
        sizes[name] = gzip_size(astro / name)
        if name.endswith(".js"):
            pending += IMPORT.findall((astro / name).read_text())
    return sizes


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("dist", type=Path)
    parser.add_argument("--total-kb", type=int, default=350)
    parser.add_argument("--largest-js-kb", type=int, default=150)
    args = parser.parse_args()

    html = gzip_size(args.dist / "index.html")
    assets = home_assets(args.dist)
    total = (html + sum(assets.values())) / KB
    scripts = {n: s for n, s in assets.items() if n.endswith(".js")}
    largest_name, largest = max(scripts.items(), key=lambda item: item[1])
    largest /= KB

    print(f"Home transfer (gzip): {total:.1f} KB, limit {args.total_kb} KB")
    print(f"Largest script (gzip): {largest:.1f} KB ({largest_name}), limit {args.largest_js_kb} KB")
    failed = False
    if total > args.total_kb:
        print(f"FAIL home-transfer: {total:.1f} KB is over {args.total_kb} KB", file=sys.stderr)
        failed = True
    if largest > args.largest_js_kb:
        print(f"FAIL largest-js: {largest_name} is {largest:.1f} KB, over {args.largest_js_kb} KB", file=sys.stderr)
        failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
