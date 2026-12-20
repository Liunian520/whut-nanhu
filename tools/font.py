"""Rebuild the game font or check its coverage offline with --check."""
import argparse
from io import BytesIO
from pathlib import Path
import re
import subprocess
from urllib.parse import quote

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
FONT = ROOT / "assets/campus.ttf"


def required():
    chars = set(map(chr, range(32, 127)))
    # Include nested modules, formatted literals, sign textures and map names.
    for path in (ROOT / "src").rglob("*.rs"):
        text = path.read_text(encoding="utf8")
        for literal in re.findall(r'"((?:[^"\\\r\n]|\\.)*)"', text):
            chars.update(c for c in literal if c.isprintable())
    return chars


def verify(font, chars):
    cmap = font.getBestCmap()
    missing = sorted(c for c in chars if cmap.get(ord(c), ".notdef") == ".notdef")
    if missing:
        raise SystemExit("内置字体缺字 " + "".join(missing))
    print(f"字体检查通过，所需 {len(chars)} 个字符，已收录 {len(cmap)} 个字符")


def fetch(url):
    return subprocess.check_output(["curl.exe", "--max-time", "60", "--retry", "2", "-fsSL", url])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="只检查本地字形")
    args = parser.parse_args()
    chars = required()
    if args.check:
        verify(TTFont(FONT), chars)
        return
    # Preserve existing glyphs for menus and signs. Only send the sorted
    # character set to the font service, never source strings.
    if FONT.exists():
        chars.update(map(chr, TTFont(FONT).getBestCmap()))
    css = fetch("https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@500&text="
                + quote("".join(sorted(chars)), safe="")).decode()
    url = re.search(r"url\((https://fonts\.gstatic\.com/[^)]+)\)", css)[1]
    font = TTFont(BytesIO(fetch(url)))
    font.flavor = None
    if "glyf" not in font or font["OS/2"].usWeightClass != 500:
        raise SystemExit("字体格式或字重不匹配")
    tmp = FONT.with_suffix(".tmp")
    font.save(tmp)
    with TTFont(tmp) as saved:
        verify(saved, chars)
    tmp.replace(FONT)


if __name__ == "__main__":
    main()
