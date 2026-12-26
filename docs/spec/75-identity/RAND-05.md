---
type: rule
id: RAND-05
title: "hash und hash-float"
status: decided
decisions:
  - "[[ADR-0092]]"
  - "[[ADR-0112]]"
  - "[[ADR-0133]]"
---
# RAND-05 `hash` und `hash-float`

> `(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime`, `Duration`, `WallTime`, `Date`, `TimeOfDay`, jeder Typ mit `(derive Hash …)` und Paare aus diesen Typen.

Satz N48 ([[ADR-0092]]), aus `kern.md` 4.6 Nr. 2 und P16; sein Ende seit `Duration` hat W3 ergänzt ([[ADR-0112]]), `WallTime`, `Date` und `TimeOfDay` das Paket Dateien, Filme und Uhrzeit ([[ADR-0133]]). Wie `hash` rechnet, sagt [[RAND-06]]; `hash-float` nimmt die oberen 24 Bit davon mal 2⁻²⁴ (P12). Nur aus den Argumenten heißt: in jedem Tick und an jeder Stelle dasselbe.

```fuga clean value=2120684060,2120684060
(hash 7)
```

```fuga clean value=0.49376022815704346
(hash-float 7)
```

```fuga clean value=0.28497612476348877
(hash-float 42)
```

Ein Vektor und eine `Color` geben ihre Komponenten, ein Enum ohne Payload die Nummer seines Falls ab 0, eine `Duration` ihre zwei Wörter, das unterste zuerst (P12); eine Sekunde sind 254016000000 Einheiten ([[TIME-01]]), unten 612929536 und oben 59:

```fuga clean value=true
(= (hash (vec2 1.0 2.0)) (hash 1.0 2.0))
```

Eine `Color` gibt ihre Kanäle, wie sie sie speichert, mit der Deckkraft multipliziert ([[RASTER-53]]):

```fuga clean value=true
(= (hash (rgba 1.0 0.0 0.0 0.5)) (hash 0.5 0.0 0.0 0.5))
```

```fuga clean value=true
(defenum Licht (Rot) (Gruen))
(= (hash (Gruen)) (hash 1))
```

```fuga clean value=true
(= (hash (seconds 1)) (hash 612929536 59))
```

Eine `ShowTime` gibt vier Wörter; `now` ist im ersten Tick 0 ([[TIME-03]]):

```fuga clean value=true
(= (hash now) (hash 0 0 0 0))
```

Was `hash` aus einem Record oder einem Enum mit `(derive Hash …)` nimmt, sagt [[IFACE-26]], und aus einem Paar [[DATA-07]]:

```fuga clean value=true
(defrecord P (x Int))
(derive Hash P)
(= (hash (P :x 1) (pair 2 true)) (hash 1 2 true))
```

Ohne `derive` ist ein Record oder ein Enum mit Payload kein Argument, und eine Sammlung, ein `Id` und alles andere ist nie eines, sondern ein Fehler des Typs (P12):

```fuga finding=E-TYP-09@2
(defrecord P (x Int))
(hash (P :x 1))
```

```fuga finding=E-TYP-09@1
(hash [1 2])
```

`first` gibt ein `Option` ([[LIB-46]]), ein Enum mit Payload:

```fuga finding=E-TYP-09@1
(hash (first [1 2]))
```

```fuga finding=E-TYP-09@1
(hash-float (id-of 1))
```

```fuga finding=E-TYP-09@1
(hash (first [1 2]))
```

`hash` gibt ein `Int`; wo eine `Float` erwartet wird, ist es ein Fehler des Typs ([[NUM-05]]), neben `0.5` wie neben `hash-float`:

```fuga finding=E-TYP-09@1
(+ (hash 7) 0.5)
```

```fuga finding=E-TYP-09@1
(+ (hash-float 7) (hash 7))
```

`x…` heißt ein Argument oder mehr:

```fuga finding=E-AUFRUF-01@1
(hash)
```

```fuga finding=E-AUFRUF-01@1
(hash-float)
```

## Modell

```python
def hashed(typ, t):
    """Is this a type hash computes from without a derive (IFACE-25)?"""
    return (typ in (INT, FLOAT, BOOL, STRING, KEYWORD, VEC2, VEC3, IVEC2, IVEC3, COLOR, SHOW_TIME, DURATION, WALL_TIME, DATE, TIME_OF_DAY)
            or is_enum(typ, t) and not enum_payloads(typ, t))


ALWAYS.update({'hash': INT, 'hash-float': FLOAT, 'random': FLOAT, 'random2': VEC2, 'random3': VEC3})


def in_a_body(typ):
    """The type as a GPU body takes it, where a value on the GPU counts as its texel (GPU-79), as a part of a pair too."""
    whole = resolved(typ)
    if isinstance(whole, Var):
        return whole
    return in_a_body(whole.args[0]) if shape(whole) == 'GpuValue' else replace(whole, args=tuple(in_a_body(a) for a in whole.args))


def hash_typed(head, node, t, least):
    """The type of a call of hash, hash-float or random, which it has whatever its arguments are: each a type hash
    computes from, else E-TYP-09, over a collection too (P12)."""
    args = library_types(head, node, t, least, None)

    def check(a, item):
        whole, inside = seen(a, t), in_a_body(seen(a, t))
        if not isinstance(inside, Var) and not has('Hash', whole, node, t):
            text = f'{head} mit {show_type(whole)}'
            if has('Hash', inside, node, t):
                t.sides.append((t.origin(item), text, 'E-TYP-09'))       # only on the top level it is one (GPU-79)
            else:
                t.report('E-TYP-09', t.origin(item).line, text)
                t.give_up(a)                              # TYPE-20
        again_once_known(lambda: check(a, item), a, t)
    for a, item in zip(args or (), node.items[1:]):
        t.known(a, lambda a=a, item=item: check(a, item))
    return ALWAYS[head]


HAS['Hash'].append(lambda whole, node, t: True if hashed(whole, t) else None)
typer('hash')(lambda node, t: hash_typed('hash', node, t, 1))
typer('hash-float')(lambda node, t: hash_typed('hash-float', node, t, 1))


def signed(word):
    return word - 2**32 if word >> 31 else word


def fraction(word):
    """Its upper 24 bits times 2 to the -24: a Float from 0 to below 1."""
    return (word >> 8) * 2.0**-24


@form('hash')
def eval_hash(node, env, run):
    return signed(hash_of(library_values(node, env, run), env))


@form('hash-float')
def eval_hash_float(node, env, run):
    return fraction(hash_of(library_values(node, env, run), env))


def hash_of(values, env):
    return mixed(words_of(values, env))
```
