"""Build the Noto Sans SC subset fonts embedded by src/ui/theme.rs.

Usage:
    python make_fonts.py [path/to/NotoSansSC-VF.ttf] [output_dir]

Defaults: C:\\Windows\\Fonts\\NotoSansSC-VF.ttf and ../src/assets/fonts.
Requires fontTools (pip install fonttools). Needs the variable font from Windows 11
(Noto Sans SC, SIL Open Font License 1.1).

It instances wght=400 (Regular) and wght=700 (Bold), then subsets to ASCII, Latin-1,
common punctuation, CJK symbols and punctuation, fullwidth forms, arrows, geometric
shapes / dingbats and all GB2312 hanzi (6763 characters).
"""
import os
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

SRC = sys.argv[1] if len(sys.argv) > 1 else r"C:\Windows\Fonts\NotoSansSC-VF.ttf"
HERE = os.path.dirname(os.path.abspath(__file__))
DST = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(os.path.join(HERE, "..", "src", "assets", "fonts"))

chars = set(chr(c) for c in range(0x20, 0x7F))
chars |= set(chr(c) for c in range(0xA0, 0x100))
chars |= set(chr(c) for c in range(0x2000, 0x2070))
chars |= set(chr(c) for c in range(0x3000, 0x3040))
chars |= set(chr(c) for c in range(0xFF00, 0xFFF0))
chars |= set(chr(c) for c in range(0x2190, 0x2200))  # arrows (→, ↗)
chars |= set(chr(c) for c in range(0x25A0, 0x27C0))  # geometric shapes, dingbats
for b1 in range(0xB0, 0xF8):
    for b2 in range(0xA1, 0xFF):
        try:
            chars.add(bytes([b1, b2]).decode("gb2312"))
        except Exception:
            pass
for c in "\n\r\t":
    chars.discard(c)
unicodes = sorted(ord(c) for c in chars)
print("characters:", len(chars))

os.makedirs(DST, exist_ok=True)
for wght, name in [(400, "NotoSansSC-Regular.ttf"), (700, "NotoSansSC-Bold.ttf")]:
    font = TTFont(SRC)
    inst = instancer.instantiateVariableFont(font, {"wght": wght}, inplace=False)
    opts = subset.Options()
    opts.layout_features = ["*"]
    opts.name_IDs = ["*"]
    opts.notdef_outline = True
    opts.recalc_bounds = True
    opts.drop_tables += ["DSIG"]
    subsetter = subset.Subsetter(opts)
    subsetter.populate(unicodes=unicodes)
    subsetter.subset(inst)
    out = os.path.join(DST, name)
    inst.save(out)
    print(name, os.path.getsize(out), "bytes")
