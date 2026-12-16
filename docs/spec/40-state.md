---
type: chapter
title: "Zustand"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
---
# Zustand: `prev`

## Die Form

![[PREV-01]]

> [!missing] rewrites
> `(prev x start :reset c)` und die anderen Umschreibungen aus kern 1.2 außer `when` ([[EFFECT-18]]), `derive` ([[IFACE-07]]) und `|>` ([[DEFOP-31]]) löst das Modell noch nicht auf.

```fuga open=rewrites
(let [a 1]
  (prev a 0 :reset true))
```

```fuga open=rewrites
(let [a 1]
  (prev a 0 1))
```

![[REWRITE-01]]

## Die Zelle

![[PREV-02]]

![[PREV-03]]

![[PREV-04]]

![[PREV-05]]

## Der Startwert

![[PREV-06]]

![[PREV-09]]

![[PREV-10]]

![[PREV-11]]

![[PREV-07]]

![[PREV-08]]

![[PREV-12]]

![[NR-11]]

Liegt ein Startwert in einem anderen und hat der innere eigenen Zustand, liegt dieser Zustand in beiden; ebenso bei einem `fn` in einem `fn` ([[50-fn]]). Dann bekommt jede Stelle ihren Befund ([[PURE-09]], [[ADR-0069]]). Wo es mehr als eine ist, nennt jeder Befund seine Stelle: die wievielte sie ist und die Zeile der Form, zu der sie gehört, des `fn` oder des `prev`, dessen Startwert sie ist. Die Regeln über Startwert und `fn` melden dafür hier:

```python
def per_place(facts, places, line, code, text):
    """The finding at this line once for each place it lies in (PURE-09, ADR-0069); where there is more than one,
    each finding names its place."""
    for k, place in enumerate(places, 1):
        yield Finding(code, line, text if len(places) == 1 else f'{text}; Stelle {k} von {len(places)}, an der Form in Zeile {place.line}')
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(prev x {})
(prev y {})
(prev {} {})
```
