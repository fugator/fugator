---
type: rule
id: TEXT-29
title: "`graphemes`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-29 `graphemes`

> `(graphemes s)` ist die Zahl der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29.

Satz N19, Antwort A auf Karte 4 ([[ADR-0112]]): was man als ein Zeichen sieht.

```fuga clean value=6
(graphemes "Müller")
```

```fuga clean value=0
(graphemes "")
```

Ein ü aus zwei Codepunkten ist eines, ein Emoji mit Hautfarbe, eine Familie und eine Flagge auch. U+000D und U+000A zusammen sind eines, und an einen Zeilenumbruch hängt sich nichts. Das Bindezeichen U+200D verbindet nur Bilder:

```pycon
>>> def zahl(s):
...     return run_program(read(f'(graphemes "{s}")'), 1)[0]
>>> zahl('Mu\u0308ller'), zahl('Zoe\u0308'), zahl('u\u0308\u0301')
(6, 3, 1)
>>> zahl('\U0001F469\U0001F3FD'), zahl('\U0001F468\u200D\U0001F469\u200D\U0001F467')
(1, 1)
>>> zahl('\u2764\ufe0f'), zahl('\U0001F469\u200D\u2764\ufe0f\u200D\U0001F468'), zahl('1\ufe0f\u20e3')
(1, 1, 1)
>>> zahl('\U0001F1E9\U0001F1EA'), zahl('\U0001F1E9\U0001F1EA\U0001F1EB'), zahl('\U0001F469\U0001F468')
(1, 2, 2)
>>> zahl(r'a\r\nb'), zahl(r'\n\r'), zahl('\n\u0308'), zahl(' \u0308'), zahl('\t\t')
(3, 2, 2, 1, 2)
>>> zahl('a\u200Db'), zahl('\u200D\u200D'), zahl('\U0001F469\u200Da')
(2, 1, 2)
```

Die Tabelle von Unicode hat das Modell nicht. Es erkennt ein Zeichen, das sich anhängt, daran, dass es einen Namen fortsetzen, aber nicht beginnen kann, und zählt die Hautfarben, die Bereiche der Bilder und die Buchstaben der Flaggen selbst auf. Wo das nicht reicht, an koreanischen Teilsilben, an indischen Schriften und ihren Verwandten und an einem Bild, das nicht in seinen Bereichen steht, hält es am Kasten `unicode` an:

```pycon
>>> def zahl(s):
...     return run_program(read(f'(graphemes "{s}")'), 1)[0]
>>> zahl('\u1100\u1161')
Traceback (most recent call last):
NotModelled: unicode: Zeichen U+1100 im Text in Zeile 1
>>> zahl('\u0915\u094d\u0937')
Traceback (most recent call last):
NotModelled: unicode: Zeichen U+0915 im Text in Zeile 1
>>> zahl('\u00a9\u200D\U0001F469')
Traceback (most recent call last):
NotModelled: unicode: ob U+200D in Zeile 1 U+00A9 mit U+1F469 verbindet
```

```fuga finding=E-TYP-09@1
(graphemes 12)
```

## Modell

```python
def between(*ranges):
    return lambda c: any(low <= ord(c) <= high for low, high in ranges)


unsure = between((0x0900, 0x109F), (0x1100, 0x11FF), (0x1700, 0x1CFF), (0xA800, 0xABFF), (0xD7B0, 0xD7FF),     # how scripts such as Devanagari, Thai and the parts of Hangul join
                 (0x10A00, 0x11FFF), (0x16000, 0x16FFF), (0x1D000, 0x1D1FF))
encloses = between((0x0488, 0x0489), (0x20DD, 0x20E0), (0x20E2, 0x20E4), (0xA670, 0xA672), (0x1F3FB, 0x1F3FF))  # enclosing marks and the tones of skin
pictograph = between((0x2640, 0x2640), (0x2642, 0x2642), (0x2695, 0x2696), (0x2708, 0x2708), (0x2764, 0x2764),  # those that a joiner joins (Extended_Pictographic)
                     (0x1F300, 0x1F3FA), (0x1F400, 0x1F53D), (0x1F546, 0x1F64F), (0x1F680, 0x1F6FF),
                     (0x1F90C, 0x1F93A), (0x1F93C, 0x1F945), (0x1F947, 0x1FAFF))
flag_letter = between((0x1F1E6, 0x1F1FF))
connector = between((0x5F, 0x5F), (0xB7, 0xB7), (0x0387, 0x0387), (0x203F, 0x2040), (0x2054, 0x2054), (0x30FB, 0x30FB),
                    (0xFE33, 0xFE34), (0xFE4D, 0xFE4F), (0xFF3F, 0xFF3F), (0xFF65, 0xFF65))   # they go on with a name and stand alone
control = between((0x00, 0x1F), (0x7F, 0x7F), (0x85, 0x85), (0x2028, 0x2029))


def attaches(c):
    """Does the character belong to the one before it, whatever that is but a control character?"""
    return c == JOINER or encloses(c) or ('a' + c).isidentifier() and not (c.isidentifier() or c.isdigit() or connector(c))


def joins(cluster, c, node):
    """Does c go on with the cluster before it?"""
    if control(cluster[-1]) or control(c):
        return cluster + c == '\r\n'
    if attaches(c):
        return True
    if flag_letter(c):
        return len(cluster) == 1 and flag_letter(cluster)     # two letters are one flag
    base = next((i for i in reversed(range(len(cluster))) if not attaches(cluster[i])), None)
    if base is None or cluster.find(JOINER, base) != len(cluster) - 1:
        return False                                     # no single joiner at its end
    if cluster[base].isascii() or c.isascii():
        return False
    if not (pictograph(cluster[base]) and pictograph(c)):
        not_modelled('unicode', f'ob U+200D in Zeile {node.line} U+{ord(cluster[base]):04X} mit U+{ord(c):04X} verbindet')
    return True


def clusters(s, node):
    """The extended grapheme clusters of a text."""
    out = []
    for c in known(s, node):
        if unsure(c):
            not_modelled('unicode', f'Zeichen U+{ord(c):04X} im Text in Zeile {node.line}')
        if out and joins(out[-1], c, node):
            out[-1] += c
        else:
            out.append(c)
    return out


list_signature('graphemes', [STRING], INT)


@form('graphemes')
def eval_graphemes(node, env, run):
    (s,) = library_values('graphemes', node, env, run)
    return len(clusters(s, node))
```
