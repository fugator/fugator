---
type: rule
id: STORE-07
title: "Was ein Stored hält"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-SPEICHER-01"
---
# STORE-07 Was ein Stored hält

> Ein `Stored` hält jeden Wert, der auf der CPU liegt, außer `Events`; jeden anderen Typ hinter `:type` meldet der Prüfer mit `E-SPEICHER-01`.

Aus F2, Antwort A ([[ADR-0074]], Satz N7). Was den Neustart übersteht, ist, was nach B1 Regel 1 fest ist: Werte auf der CPU. `Events` leben einen Tick (F2 im Dokument des Pakets):

```fuga finding=E-SPEICHER-01@1
(Stored klicks :type (Events Unit) :else [])
0
```

```fuga finding=E-SPEICHER-01@1
(Stored klicks :type (List (Events Unit)) :else [])
0
```

Records und Listen liegen auf der CPU:

```fuga clean value=0
(defrecord Strich (x Float) (y Float))
(Stored striche :type (List Strich) :else [])
(count (stored striche))
```

Typen, die auf der GPU liegen, und Pools kennt `type_from` ([[54-types]]) hinter `:type` nicht; dort hält das Modell an, bevor es `E-SPEICHER-01` melden könnte (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Stored bild :type Texture :else 0)
0
```

## Modell

Den Befund meldet `declare_stored` ([[STORE-14]]), wo es den Typ liest; diese Regel gibt ihn weiter.

```python
def has_events(typ):
    typ = resolved(typ)
    return isinstance(typ, Con) and (typ.name == 'Events' or any(has_events(a) for a in typ.args))


@rule('STORE-07')
def stored_types(facts):
    return typed_findings(facts, 'E-SPEICHER-01')
```
