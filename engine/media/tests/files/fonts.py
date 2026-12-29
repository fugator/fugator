"""Makes the fonts squares.ttf and curves.otf in this folder: python fonts.py, with fonttools 4.69.1."""
import os

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import newTable

HERE = os.path.dirname(os.path.abspath(__file__))

# What each sign is wide, and which of them stands in the font.
WIDE = {
    '.notdef': 700, 'space': 500, 'a': 700, 'b': 700, 'round': 700, 'f': 400, 'i': 300, 'f_i': 900, 'one': 300,
    'one.fixed': 600, 'two': 600, 'coloured': 700, 'drawn': 700, 'shin': 700, 'lamed': 700,
}
SIGNS = {
    ' ': 'space', 'a': 'a', 'b': 'b', 'o': 'round', 'f': 'f', 'i': 'i', '1': 'one', '2': 'two', 'c': 'coloured',
    's': 'drawn', '\u05e9': 'shin', '\u05dc': 'lamed',
}
RULES = """
languagesystem DFLT dflt;
languagesystem latn dflt;
languagesystem hebr dflt;
feature liga { sub f i by f_i; } liga;
feature tnum { sub one by one.fixed; } tnum;
feature kern { pos a b -100; } kern;
feature kern { script hebr; pos shin lamed -50; } kern;
"""


def square(pen, wide):
    pen.moveTo((100, 0))
    pen.lineTo((100, 500))
    pen.lineTo((wide - 100, 500))
    pen.lineTo((wide - 100, 0))
    pen.closePath()


def begun(is_of_curves):
    font = FontBuilder(1000, isTTF=not is_of_curves)
    names = ['.notdef', 'round'] if is_of_curves else list(WIDE)
    font.setupGlyphOrder(names)
    font.setupCharacterMap({ord(sign): name for sign, name in SIGNS.items() if name in names})
    return font, names


def ended(font, names, file):
    font.setupHorizontalMetrics({name: (WIDE[name], 100) for name in names})
    font.setupHorizontalHeader(ascent=700, descent=-200, lineGap=100)
    font.setupOS2(sTypoAscender=700, sTypoDescender=-200, sTypoLineGap=100, usWinAscent=700, usWinDescent=200)
    font.setupNameTable({'familyName': file.split('.')[0].capitalize(), 'styleName': 'Regular'})
    font.setupPost()
    font.font['head'].created = font.font['head'].modified = 0
    font.font.recalcTimestamp = False
    font.save(os.path.join(HERE, file))


def squares():
    font, names = begun(is_of_curves=False)
    pictures = {}
    for name in names:
        pen = TTGlyphPen(None)
        if name == 'round':
            pen.moveTo((100, 250))
            for corner, end in [((100, 500), (350, 500)), ((600, 500), (600, 250)), ((600, 0), (350, 0)),
                                ((100, 0), (100, 250))]:
                pen.qCurveTo(corner, end)
            pen.closePath()
        elif name != 'space':
            square(pen, WIDE[name])
        pictures[name] = pen.glyph()
    font.setupGlyf(pictures)
    font.addOpenTypeFeatures(RULES)
    font.setupCOLR({'coloured': [('a', 0), ('i', 1)]}, version=0)
    font.setupCPAL([[(1.0, 0.0, 0.0, 1.0), (0.0, 0.0, 1.0, 1.0)]])
    drawing = font.font['SVG '] = newTable('SVG ')
    k = names.index('drawn')
    text = f'<svg xmlns="http://www.w3.org/2000/svg"><g id="glyph{k}"><rect width="500" height="500"/></g></svg>'
    drawing.docList = [(text, k, k)]
    ended(font, names, 'squares.ttf')


def curves():
    font, names = begun(is_of_curves=True)
    pictures = {}
    for name in names:
        pen = T2CharStringPen(WIDE[name], None)
        if name == 'round':
            pen.moveTo((100, 250))
            for points in [((100, 388), (212, 500), (350, 500)), ((488, 500), (600, 388), (600, 250)),
                           ((600, 112), (488, 0), (350, 0)), ((212, 0), (100, 112), (100, 250))]:
                pen.curveTo(*points)
            pen.closePath()
        else:
            square(pen, WIDE[name])
        pictures[name] = pen.getCharString()
    font.setupCFF('Curves-Regular', {}, pictures, {})
    ended(font, names, 'curves.otf')


squares()
curves()
