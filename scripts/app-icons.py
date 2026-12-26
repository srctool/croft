#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright (C) 2026 Croft contributors
"""Renders Croft's own icon in every shape and style (crates/croft-host/icons/appearance/).

Run from the repository root after `pnpm install`, when the art or a shape changes.
"""

import pathlib
import re
import shutil
import subprocess
import tempfile

ICONS = pathlib.Path("crates/croft-host/icons")

# The same shapes as packages/shell/src/icons/shape.ts, in a 0 0 100 100 box.
SHAPES = {
    "squircle": '<path d="M50 0C10 0 0 10 0 50S10 100 50 100 100 90 100 50 90 0 50 0Z"/>',
    "circle": '<circle cx="50" cy="50" r="50"/>',
    "rounded": '<rect width="100" height="100" rx="22.6"/>',
}

# The tinted and one-color tiles can't follow a field's theme in the Dock, so these are One Dark's.
FLAT = {"tinted": ("#61afef", "#ffffff"), "mono": ("#282c34", "#d7dae0")}


def inside(name: str) -> str:
    """An art layer without its outer <svg>."""
    text = (ICONS / "art" / f"croft-{name}.svg").read_text()
    return re.search(r"<svg[^>]*>(.*)</svg>", text, re.S).group(1)


def body(style: str) -> str:
    if style == "color":
        return inside("background") + inside("foreground")
    ground, mark = FLAT[style]
    glyph = inside("glyph").replace("currentColor", mark)
    # 60% of the tile, centered; the glyph is drawn in a 24 box.
    return (
        f'<rect width="512" height="512" fill="{ground}"/>'
        f'<g transform="translate(102.4 102.4) scale(12.8)" fill="none" stroke="{mark}" '
        f'stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{glyph}</g>'
    )


def svg(shape: str, style: str) -> str:
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">'
        f'<clipPath id="tile" transform="scale(5.12)">{SHAPES[shape]}</clipPath>'
        f'<g clip-path="url(#tile)">{body(style)}</g></svg>'
    )


def main() -> None:
    out = ICONS / "appearance"
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        for shape in SHAPES:
            for style in ("color", "tinted", "mono"):
                source = pathlib.Path(work) / f"{shape}-{style}.svg"
                source.write_text(svg(shape, style))
                rendered = pathlib.Path(work) / f"{shape}-{style}"
                subprocess.run(
                    ["pnpm", "tauri", "icon", str(source), "-p", "512", "-o", str(rendered)],
                    check=True,
                )
                shutil.copy(rendered / "512x512.png", out / f"{shape}-{style}.png")


if __name__ == "__main__":
    main()
