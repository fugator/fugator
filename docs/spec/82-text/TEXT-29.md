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

Welche Zeichen Bilder sind, hat Unicode mit der Fassung 17 enger gefasst: Ein Buch wie U+1F56E ist seither keines mehr, das U+200D verbindet, und zählt für sich. Das Modell nimmt nur, was von der Fassung 14 bis zur Fassung 18 ein Bild ist, und hält an den anderen an ([[TEXT-31]]):

```pycon
>>> run_program(read('(graphemes "\U0001F469\u200D\U0001F56E")'), 1)
Traceback (most recent call last):
NotModelled: unicode: ob U+200D in Zeile 1 U+1F469 mit U+1F56E verbindet
```

```fuga finding=E-TYP-09@1
(graphemes 12)
```

## Modell

```python
def between(ranges):
    """Is a character one of these code points? They stand in hexadecimal, a range with its first and its last."""
    ends = [r.split('-') for r in ranges.split()]
    return lambda c: any(int(e[0], 16) <= ord(c) <= int(e[-1], 16) for e in ends)


# How scripts such as Devanagari, Thai and the parts of Hangul join
unsure = between('0900-109F 1100-11FF 1700-1CFF A800-ABFF D7B0-D7FF 10A00-11FFF 16000-16FFF 1D000-1D1FF')
# Enclosing marks and the tones of skin
encloses = between('0488-0489 20DD-20E0 20E2-20E4 A670-A672 1F3FB-1F3FF')
# The most used of those that a joiner joins (Extended_Pictographic in every version from 14 to 18 of Unicode)
pictograph = between('2640 2642 2695-2696 2708 2764 1F300-1F321 1F324-1F393 1F39E-1F3F0 1F3F3-1F3F5 1F3F7-1F3FA 1F400-1F4FD 1F4FF-1F53D '
                     '1F549-1F54E 1F550-1F567 1F5E8 1F5FA-1F64F 1F680-1F6C5 1F6CB-1F6D2 1F6D5-1F6E5 1F90C-1F93A 1F93C-1F945 1F947-1F9FF 1FA6E-1FAFF')
flag_letter = between('1F1E6-1F1FF')
# They go on with a name and stand alone
connector = between('005F 00B7 0387 203F-2040 2054 30FB FE33-FE34 FE4D-FE4F FF3F FF65')
control = between('0000-001F 007F 0085 2028-2029')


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
