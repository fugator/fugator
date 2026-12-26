---
type: rule
id: LETTER-25
title: "Von rechts nach links"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-25 Von rechts nach links

> In welcher Folge die Zeichen einer Zeile von links nach rechts stehen, sagt Unicode Standard Annex 9.

Satz N25 zu P6 ([[ADR-0161]]). Im Text steht א vor ב; im Satz steht ב links und א rechts:

```pycon
>>> str(set_text('\u05d0\u05d1', {':size': 1.0}, None)) == 'Satz[1.0|\u05d1@-1.0/-0.5|\u05d0@0.0/-0.5]'
True
```

`order` nennt für die Beispiele die Zeichen einer Zeile von links nach rechts, mit einem großen Buchstaben für einen hebräischen und einem kleinen für einen lateinischen. Die erste Gruppe zeigt: Beginnt der Text hebräisch, läuft das Ganze von rechts, und ein lateinisches Wort und eine Zahl darin laufen von links. Die zweite: Was zwischen beiden steht, richtet sich nach seinen Nachbarn und sonst nach dem Ganzen, ein Zeichen in einer Zahl nach ihr. Die dritte: Zwei Klammern stehen wie das, was in ihnen steht:

```pycon
>>> def order(s):
...     hebrew = ''.join(chr(0x5d0 + ord(c) - ord('A')) if c.isupper() else c for c in s)
...     signs = [sign for sign, level in from_left(paragraphs(hebrew, None)[0])]
...     return ''.join(chr(ord(c) - 0x5d0 + ord('A')) if c >= '\u05d0' else c for c in signs)
>>> order('ab CD ef'), order('AB cd EF'), order('AB 12 CD'), order('ab 12 cd')
('ab DC ef', 'FE cd BA', 'DC 12 BA', 'ab 12 cd')
>>> order('AB, CD!'), order('ab, CD!'), order('AB 1.5 CD'), order('AB 1-2 CD'), order('AB 1.- 2 CD'), order('AB 5% CD'), order('AB %5 CD'), order('ab CD 5')
('!DC ,BA', 'ab, DC!', 'DC 1.5 BA', 'DC 1-2 BA', 'DC 2 -.1 BA', 'DC 5% BA', 'DC %5 BA', 'ab 5 DC')
>>> order('AB 5%% CD'), order('a B C')
('DC 5%% BA', 'a C B')
>>> order('ab (CD) ef'), order('AB (cd) EF'), order('ab (cd EF) GH'), order('AB (cd EF) gh'), order('a CD (e) F'), order('AB cd (EF) gh')
('ab (DC) ef', 'FE )cd( BA', 'ab (cd FE) HG', 'gh )FE cd( BA', 'a DC (e) F', 'gh )FE( cd BA')
>>> order('A c (e) F')
'F c (e) A'
>>> order('A (b] C) d'), order('A ) b ('), order('ab CD (12) ef'), order('AB cd (12) EF'), order('ab [CD {ef} GH] i'), order('A ((b) c')
('d )C ]b( A', '( b ) A', 'ab )12( DC ef', 'FE cd (12) BA', 'ab [DC {ef} HG] i', 'c )b(( A')
```

Arabische Buchstaben und Ziffern:

```pycon
>>> def codes(s):
...     return ' '.join(f'{ord(sign):X}' for sign, level in from_left(paragraphs(s, None)[0]))
>>> codes('\u0645 12'), codes('a\u0661\u0662'), codes('\u0645 1.2'), codes('\u0645 1-2'), codes('\u0661.\u0662'), codes('\u0661.2')
('31 32 20 645', '61 661 662', '31 2E 32 20 645', '32 2D 31 20 645', '661 2E 662', '661 2E 32')
```

Jede Zeile ordnet sich für sich, nachdem der Text umgebrochen ist:

```pycon
>>> str(set_text('\u05d0\u05d1 \u05d2', {':size': 1.0, ':width': 2.0}, None)) == 'Satz[1.0|\u05d1@-1.0/0.0|\u05d0@0.0/0.0|\u05d2@-0.5/-1.0]'
True
```

Das Modell kennt die Tabellen dazu nur für ASCII, lateinische, hebräische und arabische Buchstaben; ein anderes Zeichen neben Schrift von rechts nach links hält es an (Kasten `unicode` in [[10-reading]]):

```fuga clean open=unicode
(layout "אב→")
```

```fuga clean value=Satz[1.0|a@-1.0/-0.5|→@0.0/-0.5]
(layout "a→" :size 1.0)
```

## Modell

```python
STRONG = ('L', 'R', 'AL')
from_the_right = between('0590-08FF FB1D-FDFF FE70-FEFF 10800-10FFF 1E800-1EFFF')      # each letter that is written from right to left lies there
KINDS = {                 # Bidi_Class of the characters the model knows it of
    'L': between('0041-005A 0061-007A 00AA 00B5 00BA 00C0-00D6 00D8-00F6 00F8-02B8'), 'R': between('05D0-05EA'), 'AL': between('0620-064A 0671-06D3'),
    'EN': between('0030-0039 06F0-06F9'), 'AN': between('0660-0669'), 'ES': between('002B 002D'), 'ET': between('0023-0025 00A2-00A5 00B0-00B1 20A0-20BF'),
    'CS': between('002C 002E-002F 003A 00A0 202F'), 'WS': between('0020 1680 2000-200A 2028 205F 3000'),
    'ON': between('0021-0022 0026-002A 003B-0040 005B-0060 007B-007E 00A1 00A6-00A9 00AB 00AE-00AF 00B4 00B6-00B8 00BB 00BF 00D7 00F7 2010-2027')}
PAIRS = {')': '(', ']': '[', '}': '{'}


def with_levels(signs, node):
    """Each sign of a part of the text with its level (UAX 9; what embeds or isolates has the box unicode): from left to
    right on an even one, from right to left on an odd one."""
    if not any(from_the_right(sign[0]) for sign in signs):
        return [(sign, 0) for sign in signs]
    kinds = [kind_of_sign(sign, node) for sign in signs]
    base = next((kind != 'L' for kind in kinds if kind in STRONG), False)                        # P2, P3
    kinds = directions(signs, kinds, 'R' if base else 'L')
    return [(sign, {'L': 2 * base, 'R': 1}.get(kind, 2)) for sign, kind in zip(signs, kinds)]    # I1, I2


def kind_of_sign(sign, node):
    for kind, holds in KINDS.items():
        if holds(sign[0]):
            return kind
    not_modelled('unicode', f'wohin U+{ord(sign[0]):04X} in Zeile {node.line} neben Schrift von rechts nach links gehört')


def directions(signs, ks, around):
    """Each sign as L, R, EN or AN; ks: their kinds; around: the direction of the whole."""
    def last(ks, k):
        return next((x for x in reversed(ks[:k]) if x in STRONG), around)

    def in_a_number(x, before, after):
        return before == after and (before == 'EN' and x in ('ES', 'CS') or before == 'AN' and x == 'CS')

    ks = ['AN' if x == 'EN' and last(ks, k) == 'AL' else x for k, x in enumerate(ks)]                             # W2
    ks = ['R' if x == 'AL' else x for x in ks]                                                                    # W3
    ks = [b if in_a_number(x, b, a) else x for x, b, a in zip(ks, [None] + ks, ks[1:] + [None])]                  # W4
    ks = ['EN' if x == 'ET' and 'EN' in (nearest_but(ks[:k][::-1]), nearest_but(ks[k:])) else x for k, x in enumerate(ks)]    # W5
    ks = ['ON' if x in ('ES', 'ET', 'CS') else x for x in ks]                                                     # W6
    ks = ['L' if x == 'EN' and last(ks, k) == 'L' else x for k, x in enumerate(ks)]                               # W7
    for a, b in brackets(signs):                                                                                  # N0
        inside = {side(x) for x in ks[a:b]}
        if inside != {None}:
            ks[a] = ks[b] = around if around in inside else beside(ks[:a][::-1], around)
    return [x if side(x) else beside(ks[k::-1], around) if beside(ks[k::-1], around) == beside(ks[k:], around) else around
            for k, x in enumerate(ks)]                                                                            # N1, N2


def nearest_but(ks):
    """The first of these kinds that is no ET."""
    return next((x for x in ks if x != 'ET'), None)


def side(kind):
    """The direction a kind has for what stands beside it and has none: a number that of a letter from right to left."""
    return {'L': 'L', 'R': 'R', 'EN': 'R', 'AN': 'R'}.get(kind)


def beside(kinds, around):
    """The direction of the first of these kinds that has one, else that of the whole."""
    return next((side(x) for x in kinds if side(x)), around)


def brackets(signs):
    """The places of each pair of brackets (BD16), in the order in which they open."""
    opened, found = [], []
    for k, sign in enumerate(signs):
        if sign[0] in PAIRS.values():
            opened.append(k)
        fitting = [n for n, a in enumerate(opened) if signs[a][0] == PAIRS.get(sign[0])]
        if fitting:
            found.append((opened[fitting[-1]], k))
            del opened[fitting[-1]:]
    return sorted(found)


def from_left(line):
    """The signs of a line with their levels, from left to right (L2)."""
    for least in range(max(level for sign, level in line), 0, -1) if line else ():
        runs = [(turned, list(run)) for turned, run in itertools.groupby(line, lambda s: s[1] >= least)]
        line = [s for turned, run in runs for s in (run[::-1] if turned else run)]
    return line
```
