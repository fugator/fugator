---
type: rule
id: RAND-05
title: "hash und hash-float"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# RAND-05 `hash` und `hash-float`

> `(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`.

Satz N48 ([[ADR-0092]]), aus `kern.md` 4.6 Nr. 2 und P16. Wie `hash` rechnet, sagt [[RAND-06]]; `hash-float` nimmt die oberen 24 Bit davon mal 2⁻²⁴ (P12). Nur aus den Argumenten heißt: in jedem Tick und an jeder Stelle dasselbe.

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

Ein Record, ein Enum mit Payload, eine Sammlung, ein `Id` und alles andere ist kein Argument, sondern ein Fehler des Typs (P12):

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
    """Is this a type hash computes from?"""
    return (typ in (INT, FLOAT, BOOL, STRING, KEYWORD, SHOW_TIME, DURATION)
            or isinstance(typ, Con) and typ.name in COMPONENTWISE
            or is_enum(typ, t) and not enum_payloads(typ, t))


ALWAYS.update({'hash': INT, 'hash-float': FLOAT, 'random': FLOAT, 'random2': VEC2, 'random3': VEC3})


def hash_typed(head, node, t, least):
    """The type of a call of hash, hash-float or random, which it has whatever its arguments are: each a type hash
    computes from, else E-TYP-09, over a collection too (P12)."""
    args = library_types(head, node, t, least, None)

    def check(a, item):
        if not hashed(seen(a, t), t) and seen(a, t) != ANY:
            t.report('E-TYP-09', t.origin(item).line, f'{head} mit {show_type(seen(a, t))}')
            t.give_up(a)                                  # TYPE-20
    for a, item in zip(args or (), node.items[1:]):
        t.known(a, lambda a=a, item=item: check(a, item))
    return ALWAYS[head]


typer('hash')(lambda node, t: hash_typed('hash', node, t, 1))
typer('hash-float')(lambda node, t: hash_typed('hash-float', node, t, 1))


def signed(word):
    return word - 2**32 if word >> 31 else word


def fraction(word):
    """Its upper 24 bits times 2 to the -24: a Float from 0 to below 1."""
    return (word >> 8) * 2.0**-24


@form('hash')
def eval_hash(node, env, run):
    return signed(hash_of(mixed_values('hash', node, env, run), env))


@form('hash-float')
def eval_hash_float(node, env, run):
    return fraction(hash_of(mixed_values('hash-float', node, env, run), env))


def hash_of(values, env):
    return mixed(words_of(values, env))
```
