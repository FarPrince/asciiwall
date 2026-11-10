#!/usr/bin/env python3
"""Checks that every code point in Icons.qml exists in the installed Material Icons Round font.
Usage: tools/check-icons.py [Icons.qml]"""
import re, subprocess, sys

qml = sys.argv[1] if len(sys.argv) > 1 else "crates/ascii-app/qml/Icons.qml"
font = subprocess.run(["fc-match", "--format=%{file}", "Material Icons Round"], capture_output=True, text=True).stdout
charset = subprocess.run(["fc-query", "--format=%{charset}", font], capture_output=True, text=True).stdout
have = set()
for part in charset.split():
    lo, _, hi = part.partition("-")
    have.update(range(int(lo, 16), int(hi or lo, 16) + 1))
missing = 0
for name, code in re.findall(r'property string (\w+): "\\u([0-9a-fA-F]{4})"', open(qml).read()):
    if int(code, 16) not in have:
        print(f"MISSING {name} \\u{code}")
        missing += 1
print(f"{font}: {'all icons present' if not missing else str(missing) + ' missing'}")
sys.exit(1 if missing else 0)
