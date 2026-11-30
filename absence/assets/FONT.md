# Absence Mono

`Mono.ttf` is an Latin/Cyrillic UI subset of JetBrains Mono Nerd Font Regular 3.5.1, renamed **Absence Mono**. Original copyright and SIL Open Font License notices are retained in the font and in `OFL.txt`.

The game draws icons procedurally, so the thousands of patched icon glyphs are unnecessary. The subset retains ASCII, Latin-1, Cyrillic U+0400–U+052F, common typography, the multiplication sign and a right arrow.

To reproduce with [fontTools](https://fonttools.readthedocs.io/en/latest/subset/), run `python scripts/subset-font.py /path/to/JetBrainsMonoNerdFont-Regular.ttf` in a development environment with fontTools installed. The font is bundled; playing and building the game require no Python packages.
