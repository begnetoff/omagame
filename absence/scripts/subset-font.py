#!/usr/bin/env python3
"""Regenerate the Latin/Cyrillic UI font. Requires fontTools in a development environment."""
from pathlib import Path
import sys
from fontTools import subset
from fontTools.ttLib import TTFont

source = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf')
target = Path(__file__).resolve().parent.parent / 'assets/Mono.ttf'
font = TTFont(source)
options = subset.Options()
options.name_IDs = ['*']
subsetter = subset.Subsetter(options=options)
subsetter.populate(unicodes=list(range(32, 127)) + list(range(0xA0, 0x100)) + list(range(0x400, 0x530)) + [0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x2192, 0x00D7])
subsetter.subset(font)
# A modified OFL font uses its own family name; original copyright/license remain.
for name_id, value in {1:'Absence Mono', 2:'Regular', 3:'AbsenceMono-Regular-1', 4:'Absence Mono Regular', 6:'AbsenceMono-Regular', 16:'Absence Mono', 17:'Regular'}.items():
    for platform, encoding, language in [(3,1,0x409),(1,0,0)]:
        font['name'].setName(value, name_id, platform, encoding, language)
font.save(target)
print(f'{target.name}: {target.stat().st_size} bytes')
