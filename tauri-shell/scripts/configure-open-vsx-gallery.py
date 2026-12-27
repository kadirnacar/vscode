#!/usr/bin/env python3
"""Apply the public Open VSX gallery to a generated Tauri REH server package.

This intentionally edits only the generated server package's product.json. It
never changes the repository's upstream root product.json or other build targets.
"""
from __future__ import annotations

import json
import os
import stat
import sys
import tempfile
from pathlib import Path


OPEN_VSX_GALLERY = {
    "serviceUrl": "https://open-vsx.org/vscode/gallery",
    "itemUrl": "https://open-vsx.org/vscode/item",
    "resourceUrlTemplate": (
        "https://open-vsx.org/vscode/unpkg/"
        "{publisher}/{name}/{version}/{path}"
    ),
    "extensionUrlTemplate": (
        "https://open-vsx.org/vscode/gallery/{publisher}/{name}/latest"
    ),
}


def fail(message: str) -> int:
    print(f"[FAIL] {message}", file=sys.stderr)
    return 1


def main() -> int:
    if len(sys.argv) != 2:
        print(
            "Usage: configure-open-vsx-gallery.py <generated-reh-server-directory>",
            file=sys.stderr,
        )
        return 2

    server_dir = Path(sys.argv[1]).expanduser().resolve()
    product_path = server_dir / "product.json"
    if not server_dir.is_dir():
        return fail(f"REH server directory does not exist: {server_dir}")
    if not product_path.is_file():
        return fail(f"REH package product.json is missing: {product_path}")

    try:
        product = json.loads(product_path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        return fail(f"Could not read valid REH product.json ({product_path}): {error}")

    if not isinstance(product, dict):
        return fail(f"REH product.json root must be a JSON object: {product_path}")

    existing_gallery = product.get("extensionsGallery")
    if existing_gallery is None:
        existing_gallery = {}
    if not isinstance(existing_gallery, dict):
        return fail("REH product.json extensionsGallery must be a JSON object.")

    # Preserve unrelated gallery metadata, while making the selected public
    # Open VSX endpoints deterministic for this Tauri-specific REH package.
    configured_gallery = {**existing_gallery, **OPEN_VSX_GALLERY}
    if configured_gallery == existing_gallery:
        print(f"[PASS] Open VSX extension gallery already configured: {product_path}")
        return 0

    product["extensionsGallery"] = configured_gallery
    original_mode = stat.S_IMODE(product_path.stat().st_mode)
    temporary_path: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(
            mode="w",
            encoding="utf-8",
            newline="\n",
            prefix=".product.json.",
            suffix=".tmp",
            dir=product_path.parent,
            delete=False,
        ) as output:
            temporary_path = Path(output.name)
            json.dump(product, output, ensure_ascii=False, indent="\t")
            output.write("\n")
            output.flush()
            os.fsync(output.fileno())
        os.chmod(temporary_path, original_mode)
        os.replace(temporary_path, product_path)
    except OSError as error:
        if temporary_path is not None:
            temporary_path.unlink(missing_ok=True)
        return fail(f"Could not update REH product.json atomically: {error}")

    print(f"[PASS] Configured the Tauri REH package to use Open VSX: {product_path}")
    for key, value in OPEN_VSX_GALLERY.items():
        print(f"  {key}: {value}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
