# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools==4.60.1", "brotli==1.1.0"]
# ///
"""Cut the full fonts in fonts/ down to the WOFF2 files the site serves.

Run `uv run scripts/cut_fonts.py` in site/ after changing a font or a character list below. It writes
public/fonts/NAME.HASH.woff2, points each theme that uses them at the new addresses, and records in
src/data/fonts.json which characters each cut left out. The site build checks all three.
"""

import hashlib
import io
import json
import re
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

SITE = Path(__file__).resolve().parent.parent
SERVED = SITE / "public/fonts"
THEMES = sorted((SITE / "themes").glob("*/theme.css"))

# The logo font draws only the name, in the header and as the homepage's heading.
LOGO = "BioMCP"
# Ranges are inclusive. A font keeps the characters listed here that it has.
TEXT = [
    (0x20, 0x7E), (0xA0, 0x17F), (0x218, 0x21B),  # Latin
    (0x2BB, 0x2DD),  # separate accent signs; joining accents would add 8 KB to each code font
    (0x370, 0x3FF),  # Greek
    (0x2010, 0x205F),  # dashes, quotes, primes
    (0x2070, 0x209C),  # superscripts and subscripts
    (0x20AC, 0x20AC), (0x2116, 0x2116), (0x2122, 0x2122), (0x2126, 0x2126), (0x212B, 0x212B),  # € № ™ Ω Å
    (0x2190, 0x2195), (0x21D0, 0x21D4),  # arrows
    (0x2202, 0x2202), (0x2206, 0x2206), (0x2208, 0x2209), (0x2211, 0x2213), (0x2215, 0x221E),  # ∂ ∆ ∈ ∑ − ∓ √ ∞
    (0x2227, 0x222B), (0x223C, 0x223C), (0x2245, 0x2248), (0x2260, 0x2265), (0x226A, 0x226B),  # ∧ ∫ ~ ≅ ≈ ≠ ≤ ≥ ≪ ≫
    (0x2282, 0x2287), (0x22C5, 0x22C5),  # ⊂ ⊇ ⋅
    (0x2318, 0x2318), (0x25CF, 0x25CF), (0x2605, 0x2606), (0x2713, 0x2717),  # ⌘ ● ★ ☆ ✓ ✗
]


def ranges(codes: set[int]) -> list[list[int]]:
    found: list[list[int]] = []
    for code in sorted(codes):
        if found and code == found[-1][1] + 1:
            found[-1][1] = code
        else:
            found.append([code, code])
    return found


def cut(source: Path) -> tuple[bytes, set[int]]:
    logo = source.stem.startswith("Fraunces")
    wanted = set(map(ord, LOGO)) if logo else {c for low, high in TEXT for c in range(low, high + 1)}
    # The default layout features cover kerning and joining; the site turns on no others.
    # Every name record stays, because the font's copyright and license are there.
    options = subset.Options(flavor="woff2", name_IDs=["*"])
    font = subset.load_font(str(source), options)
    before = set(font.getBestCmap())
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=wanted)
    cutter.subset(font)
    out = io.BytesIO()
    subset.save_font(font, out, options)
    return out.getvalue(), before - set(TTFont(io.BytesIO(out.getvalue())).getBestCmap())


def main() -> None:
    css = {theme: theme.read_text(encoding="utf-8") for theme in THEMES}
    record = {}
    for old in SERVED.glob("*.woff2"):
        old.unlink()
    for source in sorted((SITE / "fonts").iterdir()):
        data, left_out = cut(source)
        name = f"{source.stem}.{hashlib.sha256(data).hexdigest()[:10]}.woff2"
        (SERVED / name).write_bytes(data)
        for theme, text in css.items():
            css[theme] = re.sub(
                rf"url\('/fonts/{re.escape(source.stem)}\.[^']+'\) format\('[^']+'\)",
                f"url('/fonts/{name}') format('woff2')",
                text,
            )
        record[source.stem] = {
            "source": source.name,
            "sourceSha256": hashlib.sha256(source.read_bytes()).hexdigest(),
            "file": name,
            "leftOut": ranges(left_out),
        }
        print(f"{source.name}: {source.stat().st_size:,} bytes, served as {name}: {len(data):,}")
    for theme, text in css.items():
        theme.write_text(text, encoding="utf-8")
    text = json.dumps(record, indent=2)
    text = re.sub(r"\[\s+(\d+),\s+(\d+)\s+\]", r"[\1, \2]", text)
    (SITE / "src/data/fonts.json").write_text(text + "\n", encoding="utf-8")


main()
