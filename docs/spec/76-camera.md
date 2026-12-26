---
type: chapter
title: "Welt und Kamera"
status: draft
date: 2026-12-20
needs:
  - "[[73-library]]"
---
# Welt und Kamera

Das Kapitel bringt aus dem Paket „Zeichnen in 3D“ ([[ADR-0094]]) die Welt, in der `draw` und `draw-strokes` zeichnen ([[77-draw]]), und die Kamera, die sie auf das Ziel abbildet: `kern.md` 6.4 Nr. 4 für die Welt, mit der Antwort auf Karte K7 („B: Mitte im Ursprung, y oben“).

## Rechnen beim Zeichnen

Das Zeichnen rechnet jeden Schritt in `Float` nach [[NUM-02]] und [[NUM-11]], in der Folge, in der die Regeln ihn schreiben, und eine Wurzel nach [[LIB-20]] (P9 in [[ADR-0094]]). Ein Produkt von Vektoren rechnet von links, x·x' + y·y', dann + z·z', wie `dot` nach [[LIB-36]], und eine Richtung mit Länge 1 teilt jede Komponente durch die Wurzel dieses Produkts, wie `normalize` nach [[LIB-37]] und [[LIB-39]], außer wo [[DRAW-82]] eine Richtung der Länge 0 zu (0, 0, 0) macht; die übrigen Rechenwege nennt P22 in [[ADR-0094]]. Das Modell rundet dabei mit `single` auf binary32: Es gibt dieselben Bits wie `float_result` ([[NUM-11]]), ist aber schnell genug für die vielen Strahlen eines Bildes. NaN und Unendlich sind auch hier gewöhnliche Werte ([[NUM-22]]); was sie decken, sagen [[FINITE-20]] bis [[FINITE-23]].

```python
import math
import struct
from dataclasses import dataclass

SINGLE, HALF = struct.Struct('<f'), struct.Struct('<e')


def single(x):
    """x, computed in binary64 from Floats, rounded to binary32 as NUM-11 and LIB-20 round it: struct rounds to the
    nearest, at a tie to the even one, and for + - * / and the root rounding twice gives the same bits (53 >= 2 * 24 + 2)."""
    try:
        return math.nan if is_nan(x) else SINGLE.unpack(SINGLE.pack(x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def half(x):
    """x rounded to binary16, the format of a raster of Color (RASTER-50)."""
    try:
        return math.nan if is_nan(x) else HALF.unpack(HALF.pack(x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


FORMATS[Color] = lambda c: Color(tuple(half(x) for x in c.channels))


def f_add(a, b):
    return single(a + b)


def f_sub(a, b):
    return single(a - b)


def f_mul(a, b):
    return single(a * b)


def f_div(a, b):
    return single(a / b) if b else divide(a, b)


def f_root(a):
    """The root of a: the drawing takes it only of a square or of a sum of squares, never of a negative number."""
    return single(math.sqrt(a))


def v_add(a, b):
    return tuple(f_add(x, y) for x, y in zip(a, b))


def v_sub(a, b):
    return tuple(f_sub(x, y) for x, y in zip(a, b))


def v_mul(a, k):
    return tuple(f_mul(x, k) for x in a)


def v_dot(a, b):
    s = f_mul(a[0], b[0])
    for x, y in zip(a[1:], b[1:]):
        s = f_add(s, f_mul(x, y))
    return s


def v_cross(a, b):
    return (f_sub(f_mul(a[1], b[2]), f_mul(a[2], b[1])),
            f_sub(f_mul(a[2], b[0]), f_mul(a[0], b[2])),
            f_sub(f_mul(a[0], b[1]), f_mul(a[1], b[0])))


def v_unit(a):
    """a with length 1."""
    n = f_root(v_dot(a, a))
    return tuple(f_div(x, n) for x in a)


def all_finite(places):
    return all(math.isfinite(x) for p in places for x in p)
```

Ein Dreieck, dessen Ecken so weit draußen liegen, dass manche Rechnung des Bildes in binary32 Unendlich ergibt, deckt, was es mit 3.0 statt 3·10³⁸ deckt, solange seine Ecken im Bild endlich bleiben ([[FINITE-20]]). Eine Farbe, deren Kanal für ein Raster aus `Color` zu groß ist, wird darin zu Unendlich ([[RASTER-50]]); im Texel, das nur 6 der 16 Probepunkte füllen, ist 70000·6/16 = 26250 noch darstellbar, gerundet auf 16 Bit 26256:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> gross = '300000000000000000000000000000000000000.0'
>>> [picture(f'(draw (mesh [(vec2 -{m} -{m}) (vec2 {m} -{m}) (vec2 -{m} {m})]) {weiss})', 2, 2) for m in ('3.0', gross)]
['2x2[0.375;0.0|1.0;0.375]', '2x2[0.375;0.0|1.0;0.375]']
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (rgb 70000.0 0.0 0.0)))', 2, 2, 'r')
'2x2[inf;26256.0|26256.0;0.0]'
```

## Bilder in den Beispielen

Ein Raster aus `Color` schreibt das Modell wie ein Raster aus Zahlen ([[66-gpu]]), jede Farbe als ihre vier Kanäle in Klammern. Ein Block `fuga` kann so ein Raster nicht als Wert nennen, denn dort trennt ein Leerzeichen die Angaben. Die Beispiele mit Bildern zeigen darum mit `picture`, was ein Programm im ersten Tick auf einem Gerät mit Breite mal Höhe Texeln zeichnet, von einem Raster aus `Color` einen Kanal, ohne Angabe die Deckkraft `a`, mit `None` die ganzen Farben. Gibt der Prüfer zu dem Programm einen Befund oder hält er an, zeigt `picture` das statt eines Bildes.

```python
def picture(text, width, height, channel='a'):
    """For the examples: what a program draws in its first tick on a device of width × height texels; of a raster of
    Color one channel, with None the colours. What the checker finds or where it stops, instead."""
    trees = read(text)
    facts = gather(trees)
    facts.size = (width, height)
    found = [f.code for check in RULES.values() for f in check(facts)] + list(facts.undetermined)
    if found:
        return ', '.join(found)
    [(value, _)] = run_ticks(trees, 1, (width, height))
    if channel is not None and isinstance(value, Raster) and value.texels and isinstance(value.texels[0], Color):
        value = Raster(value.size, tuple(c.channels['rgba'.index(channel)] for c in value.texels))
    return show_value(value)
```

## Die Welt

![[CAM-01]]

![[CAM-02]]

## Die Kamera

Eine Kamera ist ein Wert ([[CAM-03]]); was `draw` mit ihr tut, rechnet das Modell mit einer Sicht (`View`): dem Ort `eye`, den drei Richtungen f, r und o mit Länge 1 aus [[CAM-06]], k und den Grenzen `near` und `far`.

```python
@dataclass(frozen=True)
class View:
    """What draw computes with: the eye, the directions f, r and o of length 1 (CAM-06), k, near and far."""
    eye: tuple
    f: tuple
    r: tuple
    o: tuple
    k: float
    near: float
    far: float


def named_call(head, node, t, positional, required, optional, unread=()):
    """The arguments and options of a call of a name of the library with named parameters: (positional nodes, options
    by keyword), or None after E-AUFRUF-01 where they do not fit (DEFOP-34). unread: the parts of the call that are no
    expression."""
    parts = call_parts(node)
    if (parts is None or len(parts[0]) != positional or set(parts[1]) - set(required) - set(optional)
            or set(required) - set(parts[1])):
        t.miscalled(node, f'{head} mit Argumenten, die nicht zu seinen Parametern passen')
        each_alone([a for a in node.items[1:] if not is_keyword(a) and a not in unread], t)
        return None
    return parts
```

![[CAM-03]]

![[CAM-04]]

`camera` baut einen Record und wird nicht geliftet: Ein Raster ist an keinem seiner Felder ein Wert des Felds, auch auf der GPU nicht ([[GPU-82]]):

```fuga finding=E-TYP-09@2
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0)
                :fov (generate (vox 2 1 1) (fn [p] 40.0)))]
  c.fov)
```

![[CAM-05]]

![[CAM-06]]

![[CAM-11]]

![[CAM-07]]

![[CAM-08]]

![[CAM-09]]

## Der Raum des Ziels

![[CAM-10]]
