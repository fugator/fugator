---
type: chapter
title: "Text im Bild"
status: draft
date: 2026-12-24
needs:
  - "[[82-text]]"
  - "[[87-files]]"
  - "[[77-draw]]"
  - "[[79-poses]]"
---
# Text im Bild

Wie ein Programm Worte ins Bild schreibt. Die Sätze stehen in [[ADR-0161]]; die Nummer einer Regel `LETTER-n` ist die ihres Satzes Nn dort. Die Sätze N47 bis N62 gehören zum Ton ([[97-stereo]]); darum springt die Reihe von LETTER-46 zu [[LETTER-63]].

`(text "Pause" :size 0.2)` gibt ein Bild mit einem Text, das man mit `over` über ein anderes legt. Darunter liegen zwei Schritte: `layout` setzt den Text, das heißt, es legt jedes Zeichen an seinen Platz, und `draw-text` zeichnet, was so gesetzt ist. Ein Zeichen ist hier, was man als eines sieht, auch wenn es aus mehreren Codepunkten besteht ([[TEXT-29]]).

Das Modell öffnet keine Schriftdatei ([[ADR-0161]], T1). Es rechnet jede Schrift mit den Maßen einer Probeschrift, in der jedes Zeichen ein gefülltes Quadrat ist ([[LETTER-24]]). Damit sind Umbruch, Lage und Bild bestimmt.

## Die Schrift

![[LETTER-01]]

![[LETTER-02]]

![[LETTER-03]]

![[LETTER-67]]

![[LETTER-04]]

![[LETTER-05]]

![[LETTER-68]]

![[LETTER-06]]

![[LETTER-07]]

## Setzen

Ein gesetzter Text ist ein Wert wie eine Kurve, und wie dort weiß nur die Bibliothek, ob zwei gleich sind. Hinter `:font` steht der Name einer Deklaration; der Prüfer liest dort keinen Ausdruck.

```python
@dataclass(frozen=True)
class Layout:
    """A text that is set (LETTER-08): :size; each sign one sees, line by line from left to right, as (sign, left, bottom,
    right, top) of its box around the zero point of the text; the width and the height of the whole (LETTER-27)."""
    size: float
    signs: tuple
    extent: tuple

    def __str__(self):
        return f'Satz[{"|".join([show_value(self.size)] + [f"{sign}@{show_value(x)}/{show_value(y)}" for sign, x, y, *_ in self.signs])}]'


LAYOUT = Con('Layout')
LIBRARY_TYPES[LAYOUT.name] = LAYOUT
HOLDS[LAYOUT.name] = lambda value, args, holds: isinstance(value, Layout)
EQUALITY.append(lambda whole, node, t: ONLY_LIBRARY if whole == LAYOUT else None)
SET_OPTIONS = {':font': None, ':size': FLOAT, ':width': FLOAT, ':align': KEYWORD, ':anchor': KEYWORD, ':line': FLOAT, ':digits': KEYWORD}      # what layout takes, with the type of the value


def behind_font(node):
    """What stands behind :font in a call: the name of a declaration (LETTER-06), no expression."""
    return [item for before, item in zip(node.items, node.items[1:]) if text_of(before) == ':font']


def scan_text(node, scope, owner, facts):
    """Read like a call but for what stands behind :font; who names a font reads (PURE-21)."""
    if ':font' in (call_parts(node) or ((), ()))[1]:
        facts.note('fonts', node)
    for hole in filter(is_blank, behind_font(node)):      # it names a Font once it is filled (FIND-17)
        facts.note('holes', hole)
        leave_open(facts, 'library', f'{text_of(node)} in Zeile {node.line}')
    for item in node.items[1:]:
        if item not in behind_font(node):
            scan(item, scope, owner, facts)


SCANNERS['layout'] = SCANNERS['text'] = scan_text
library_calls('draw-text')
READERS.append(lambda facts: [(node.line, node.path, text_of(node)) for node in facts.notes.get('fonts', [])])
LOOPS.extend(('layout', 'draw-text', 'text', 'hud'))
```

![[LETTER-08]]

![[LETTER-09]]

### Zeilen

![[LETTER-10]]

![[LETTER-11]]

![[LETTER-12]]

![[LETTER-13]]

![[LETTER-14]]

![[LETTER-15]]

![[LETTER-16]]

### Lage

![[LETTER-17]]

![[LETTER-18]]

![[LETTER-19]]

![[LETTER-20]]

![[LETTER-64]]

![[LETTER-21]]

![[LETTER-22]]

![[LETTER-65]]

![[LETTER-23]]

![[LETTER-24]]

![[LETTER-25]]

![[LETTER-26]]

![[LETTER-27]]

![[LETTER-28]]

![[LETTER-29]]

![[LETTER-63]]

![[NR-227]]

![[LETTER-66]]

## Zeichnen

![[LETTER-30]]

![[LETTER-31]]

![[LETTER-32]]

![[LETTER-33]]

![[LETTER-34]]

![[LETTER-35]]

![[LETTER-36]]

![[LETTER-37]]

![[LETTER-38]]

![[LETTER-39]]

![[LETTER-40]]

## `text` und `hud`

![[LETTER-41]]

![[LETTER-42]]

![[LETTER-43]]

![[LETTER-44]]

![[LETTER-45]]

![[LETTER-46]]
