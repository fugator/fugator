---
type: rule
id: DEVICE-10
title: "Eine Liste steht am Ende"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-02
---
# DEVICE-10 Eine Liste steht am Ende

> Steht im Record eines Eintrags eine Liste vor einem anderen Feld, meldet der Prüfer `E-GERAET-02`.

Satz N10 zu P1 ([[ADR-0124]]). Sonst weiß niemand, wo sie aufhört.

```fuga finding=E-GERAET-02@2
(defrecord Spur (werte (List Float)) (id Int))
(OscIn a :port 9000 :out [(s (Events Spur))])
(count (port a s))
```
```fuga clean value=0
(defrecord Spur (id Int) (werte (List Float)))
(OscIn a :port 9000 :out [(s (Events Spur))])
(count (port a s))
```

Auch eine Liste am Ende eines Records steht vor dem Feld danach:

```fuga finding=E-GERAET-02@3
(defrecord Spur (id Int) (werte (List Float)))
(defrecord Paar (a Spur) (b Int))
(OscIn a :port 9000 :out [(p (List Paar) :init (list Paar))])
(ok? a)
```

Der Satz spricht von Records. In der Nutzlast eines Falls meldet der Prüfer es nicht; die Liste nimmt dort nach [[DEVICE-11]] alles, für den Wert danach bleibt nichts, und das Gerät liefert nie etwas ([[DEVICE-12]]):

```pycon
>>> trees = read('(defenum Befehl (Tu (xs (List Float)) (n Int)))\n(OscIn pult :port 8000 :out [(b (Events Befehl))])')
>>> delivered(trees, '/b/Tu', [0.5, 0.25, 3])
[]
```

## Modell

```python
def ends_in_list(typ, found, inside=()):
    """Does a list stand last in this type?"""
    fields = found.records[text_of(typ)][1] if text_of(typ) in found.records and text_of(typ) not in inside else ()
    return is_call(typ) or bool(fields) and ends_in_list(fields[-1][1], found, inside + (text_of(typ),))


def list_before_field(typ, found, inside=()):
    """Does a list stand before another field of the record this type is or holds?"""
    if is_call(typ):
        return list_before_field(typ.items[-1], found, inside)
    fields = found.records[text_of(typ)][1] if text_of(typ) in found.records and text_of(typ) not in inside else ()
    return any(ends_in_list(f[1], found) for f in fields[:-1]) or any(list_before_field(f[1], found, inside + (text_of(typ),)) for f in fields)


@rule('DEVICE-10')
def list_not_last(facts):
    found = defined_in(facts)
    for d, e in entry_types(facts, 'OscIn'):
        if list_before_field(carried(e), found):
            yield Finding('E-GERAET-02', e.node.line, f'in {text_of(carried(e))} steht eine Liste vor einem anderen Feld')
```
