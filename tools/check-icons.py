#!/usr/bin/env python3
"""Checks that every code point in Icons.qml exists in the bundled Material Icons Round font.
Usage: tools/check-icons.py [Icons.qml]"""
import re, subprocess, sys

qml = sys.argv[1] if len(sys.argv) > 1 else "crates/ascii-app/qml/Icons.qml"
font = "crates/ascii-app/assets/MaterialIconsRound-Regular.otf"
charset = subprocess.run(["fc-query", "--format=%{charset}", font], capture_output=True, text=True).stdout
have = set()
for part in charset.split():
    lo, _, hi = part.partition("-")
    have.update(range(int(lo, 16), int(hi or lo, 16) + 1))
missing = 0
icons = re.findall(r'property string (\w+): "(.)"', open(qml, encoding="utf-8").read())
if not icons:
    sys.exit(f"{qml}: found no icons to check")
for name, char in icons:
    if ord(char) not in have:
        print(f"MISSING {name} U+{ord(char):04X}")
        missing += 1
print(f"{font}: {'all ' + str(len(icons)) + ' icons present' if not missing else str(missing) + ' missing'}")
sys.exit(1 if missing else 0)
