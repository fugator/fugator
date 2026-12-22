---
type: rule
id: LIB-44
title: "`Option`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-44 `Option`

> `(Option T)` ist das eingebaute Enum mit den Fällen `(Some x)`, mit `x` vom Typ `T`, und `(None)`.

Satz N44 zu P14 ([[ADR-0088]]), mit `kern.md` 2 Nr. 4. `Option` verhält sich wie jedes Enum: `match` ([[58-match]]), ein Fall mit Klammern ([[ENUM-02]]), Gleichheit nach [[IFACE-02]].

```fuga clean value=20
(let [o (Some 2)]
  (match o ((Some x) (* x 10)) ((None) 0)))
```

```fuga clean value=true
(= (Some 1) (Some 1))
```

```fuga finding=E-AUFRUF-02@1
(let [o None] 1)
```

```fuga finding=E-AUFRUF-02@1
(let [o (Some 1 2)] 1)
```

```fuga finding=E-AUFRUF-02@1
(or-else (None 1) 2)
```

```fuga finding=E-MUSTER-02@2
(defenum Wetter (Trocken) (Nass))
(match (Some 1) ((Trocken) 0) (_ 1))
```

Aus einem Fehler im Payload folgt kein zweiter (`give_up` in [[54-types]]). Der Wert von `main` ist hier der `fn`, und das ist `E-FUNKTION-02` in Zeile 1 ([[FN-32]]); das folgt nicht aus dem Fehler:

```fuga finding=E-AUFRUF-02@2,E-FUNKTION-02@1
(fn [x]
  (Some x x))
```

```fuga finding=E-AUFRUF-02@2,E-FUNKTION-02@1
(fn [x]
  (or-else (None x) 1))
```

Als Typ heißt es `(Option t)`:

```fuga clean value=2
(defop f [(o (Option Int))] -> Int (or-else o 0))
(f (Some 2))
```

`Option` ist ein Enum, und sein Payload ein Schlüssel ([[EACH-21]], [[EACH-24]]); auch wo der Typ des Payloads erst spät feststeht:

```fuga clean value=[1|2],[2|4]
(for-each [x [1 2] :key (Some x)]
  (let [n (+ (prev n 0) x)] n))
```

```fuga finding=E-TYP-02@1
(for-each [x [1.5 2.5] :key (Some x)]
  (let [n (+ (prev n 0.0) x)] n))
```

Auch ein Port trägt ein `Option` ([[PORT-17]]). Was die Show schickt, muss dazu passen, auch im Payload; sonst hält das Modell an:

```fuga clean value=0.0,0.25,1.5
(defisland a :tick 60 :in [(s (Option Float) :init (None))] :out [(n Float :init 0.0)]
  (send (or-else s 0.25) -> n))
(port a n)
;; @ 1 a s (Some 1.5)
```

```fuga open=signatures
(defisland a :tick 60 :in [(s (Option Float) :init (None))] :out [(n Float :init 0.0)]
  (send (or-else s 0.25) -> n))
(port a n)
;; @ 1 a s (Some 1)
```

```fuga open=signatures
(defisland a :tick 60 :in [(s (Option Float) :init (None))] :out [(n Float :init 0.0)]
  (send (or-else s 0.25) -> n))
(port a n)
;; @ 1 a s 1.5
```

## Modell

```python
OPTION = 'Option'
WITH_ONE_TYPE.append(OPTION)
library_calls('Some', 'None')


def option(typ):
    return Con(OPTION, (typ,))


@typer('Some')
def type_some(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    if len(args) != 1 or is_keyword(node.items[1]):
        t.report('E-AUFRUF-02', node.line, 'Some hat 1 Teil im Payload, nach Position')
        t.give_up(*args)
        return option(t.var(node.line)) if not args else ANY
    return option(args[0])


@typer('None')
def type_none(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    if args:
        t.report('E-AUFRUF-02', node.line, 'None hat 0 Teile im Payload, nach Position')
        t.give_up(*args)
    return option(t.var(node.line, left='empty'))


@form('Some')
def eval_some(node, env, run):
    (x,) = [evaluate(a, env, run) for a in node.items[1:]]
    return Case('Some', (x,))


@form('None')
def eval_none(node, env, run):
    return Case('None', ())


def option_case(case, size):
    def pattern(node, t):
        v = t.var(node.line)
        return option(v), [v] * size
    return pattern


BARE['Some'] = BARE['None'] = lambda node, t: bare_name(node.text, t.use_at[node.path], t, 'E-AUFRUF-02')
LIBRARY_CASES['Some'], LIBRARY_CASES['None'] = option_case('Some', 1), option_case('None', 0)
CASES.append(lambda typ, t: {'Some': [typ.args[0]], 'None': []} if isinstance(typ, Con) and typ.name == OPTION else None)
HOLDS[OPTION] = lambda value, args, holds: (isinstance(value, Case) and
                                            (value.name == 'None' or value.name == 'Some' and holds(value.payload[0], args[0])))
KEYS.append(lambda typ, t: is_key(resolved(typ.args[0]), t) if isinstance(typ, Con) and typ.name == OPTION else None)
KEY_PARTS.append(lambda typ, t: typ.args if isinstance(typ, Con) and typ.name == OPTION else None)
```
