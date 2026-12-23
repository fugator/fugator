---
type: rule
id: RAND-06
title: "Die Rechnung von hash"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# RAND-06 Die Rechnung von `hash`

> `hash` mischt die Argumente als Wörter zu 32 Bit nacheinander ein, h ← pcg(h xor w) von h = 0 an, nach P12.

Satz N49 ([[ADR-0092]]). P12 sagt, wie: s = w·747796405 + 2891336453, t = ((s >> ((s >> 28) + 4)) xor s)·277803737, pcg(w) = (t >> 22) xor t, alles modulo 2³² (Jarzynski und Olano 2020). Ein `Int` ist ein Wort; eine `Float` ihre 32 Bit, −0.0 wie 0.0; `true` 1, `false` 0; ein Vektor oder eine `Color` ihre Komponenten in ihrer Folge; ein `String` oder `Keyword` seine Länge in Bytes und dann seine Bytes in UTF-8, je vier zu einem Wort, das erste Byte unten, das letzte Wort mit Nullbytes aufgefüllt; ein Enum ohne Payload die Nummer seines Falls ab 0; eine `ShowTime` ihre vier Wörter, eine `Duration` ihre zwei, das unterste zuerst; ein Paar, was [[DATA-07]] sagt, und Uhrzeit und Datum, was [[TIME-48]] sagt. Jedes NaN zählt nach P12 wie 0x7FC00000; das Modell rechnet kein NaN (Kasten `non-finite` in [[20-expressions]]).

Die Folge der Argumente zählt:

```fuga clean value=-1485113121
(hash 7 1)
```

```fuga clean value=2029204165
(hash 1 7)
```

```fuga clean value=true
(= (hash 0.0) (hash -0.0))
```

```fuga clean value=129708002
(hash 0.0)
```

`true` ist das Wort 1, wie die Zahl 1; das schadet nicht, weil `hash` nur eine Zahl gibt (P12):

```fuga clean value=true
(= (hash true) (hash 1))
```

`"ab"` sind zwei Bytes, 0x61 und 0x62, also die Wörter 2 und 0x6261; ein `Keyword` schreibt sich mit seinem Doppelpunkt ([[READ-01]]), `:a` sind 0x3A und 0x61:

```fuga clean value=true
(= (hash "ab") (hash 2 25185))
```

```fuga clean value=true
(= (hash :a) (hash 2 24890))
```

Fünf Bytes sind zwei Wörter nach der Länge, das zweite mit Nullen aufgefüllt: `"abcde"` gibt 5, 0x64636261 und 0x65:

```fuga clean value=true
(= (hash "abcde") (hash 5 1684234849 101))
```

## Modell

```python
def pcg(w):
    s = (w * 747796405 + 2891336453) & MASK
    t = (((s >> ((s >> 28) + 4)) ^ s) * 277803737) & MASK
    return ((t >> 22) ^ t) & MASK


def mixed(words):
    h = 0
    for w in words:
        h = pcg(h ^ w)
    return h


def words_of(values, env):
    """The words of these values, one after the other."""
    return [w for v in values for w in words(v, env)]


def words(value, env):
    if isinstance(value, bool):
        return [int(value)]
    if is_int(value):
        return [value & MASK]
    if isinstance(value, float):
        return [struct.unpack('<I', struct.pack('<f', 0.0 if value == 0 else value))[0]]
    if isinstance(value, (str, Keyword)):
        data = str(value).encode('utf-8')
        data += bytes(-len(data) % 4)
        return [len(str(value).encode('utf-8'))] + list(struct.unpack(f'<{len(data) // 4}I', data))
    if components(value) is not None:
        return words_of(components(value), env)
    if isinstance(value, Case):
        cases = defined(env.values[PROGRAM]).enums[defined(env.values[PROGRAM]).cases[value.name]][1]
        return [list(cases).index(value.name)] + words_of(value.payload, env)     # a payload: IFACE-26
    if isinstance(value, Record):
        return words_of([v for f, v in value.fields], env)
    if isinstance(value, PairValue):
        return words_of([value.first, value.second], env)
    if isinstance(value, Date):
        return [value.days & MASK]
    if isinstance(value, (WallTime, TimeOfDay)):
        return [value.micros >> WORD * k & MASK for k in range(2)]
    if not isinstance(value, (ShowTime, Duration)):     # p in the delegate of generate: a type the checker does not know
        not_modelled('raster-signatures', f'{show_value(value)} hat keine Wörter')
    width = 4 if isinstance(value, ShowTime) else 2
    return [value.units >> WORD * k & MASK for k in range(width)]
```
