import sys, os
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from fontTools import subset

SRC = r"C:/Windows/Fonts/NotoSansSC-VF.ttf"
OUT = r"D:/Cache/WorkBuddy/2026-12-23-00-39-11/font-build"
DST = r"D:/Cache/WorkBuddy/2026-12-23-00-39-11/larp-src/apps/launcher/assets/fonts"

# Character set: ASCII, Latin-1 punctuation, general punctuation, CJK symbols,
# fullwidth forms, and all GB2312 hanzi (6763 common characters).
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
            chars.add(bytes([b1, b2]).decode('gb2312'))
        except Exception:
            pass
# extra chars used by the Chinese UI copy (extend after translation if needed)
extra_file = os.path.join(os.path.dirname(os.path.abspath(__file__)), "extra_chars.txt")
if os.path.exists(extra_file):
    chars |= set(open(extra_file, encoding='utf-8').read())
chars.discard('\n'); chars.discard('\r'); chars.discard('\t')
unicodes = sorted(ord(c) for c in chars)
print("chars:", len(chars))

for wght, name in [(400, "NotoSansSC-Regular.ttf"), (700, "NotoSansSC-Bold.ttf")]:
    f = TTFont(SRC)
    inst = instancer.instantiateVariableFont(f, {"wght": wght}, inplace=False)
    tmp = os.path.join(OUT, "full-" + name)
    inst.save(tmp)
    opts = subset.Options()
    opts.layout_features = ['*']
    opts.name_IDs = ['*']
    opts.notdef_outline = True
    opts.recalc_bounds = True
    opts.drop_tables += ['DSIG']
    font = subset.load_font(tmp, opts)
    s = subset.Subsetter(opts)
    s.populate(unicodes=unicodes)
    s.subset(font)
    out = os.path.join(DST, name)
    subset.save_font(font, out, opts)
    print(name, os.path.getsize(out), "bytes")
