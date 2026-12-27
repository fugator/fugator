"""Makes Inter-Regular.ttf, the font that the engine brings along (LETTER-02), out of the one of its makers.

    python engine/media/font/make.py Inter-Regular.woff2 OUT.ttf

takes web/Inter-Regular.woff2 of the package inter-ui 4.1.1 from npm and changes two things: the file is packed as
TrueType, and its picture for a missing sign is an empty box (LETTER-04), in the place of a sheet with small signs on it.
OFL.txt allows that; it reserves no name. It needs fonttools and brotli; with fonttools 4.69.1 it gives this file.
"""
import sys

from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

# How far the box stands from its neighbours, as high as a capital letter, and how thick its line is, in units.
WIDTH, HEIGHT, BESIDE, LINE = 1344, 1490, 160, 120


def main():
    source, out = sys.argv[1:]
    # The time that the file names stays that of its makers, so that each making gives the same.
    font = TTFont(source, recalcTimestamp=False)
    pen = TTGlyphPen(None)
    for inside in (0, LINE):
        left, right, low, high = BESIDE + inside, WIDTH - BESIDE - inside, inside, HEIGHT - inside
        corners = [(left, low), (left, high), (right, high), (right, low)]
        if inside:
            corners.reverse()
        pen.moveTo(corners[0])
        for corner in corners[1:]:
            pen.lineTo(corner)
        pen.closePath()
    font['glyf']['.notdef'] = pen.glyph()
    font['hmtx']['.notdef'] = (WIDTH, BESIDE)
    font.flavor = None
    font.save(out)


if __name__ == '__main__':
    main()
