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

Liegt ein Startwert in einem anderen und hat der innere eigenen Zustand, liegt dieser Zustand in beiden; ebenso bei einem `fn` in einem `fn` ([[50-fn]]). Ob dann jeder seinen Befund bekommt, fragt [[NR-72]]. Bis zur Antwort gibt der Prüfer den Befund einmal, denn so viel verlangt jede Antwort, und hält an. Die Regeln über Startwert und `fn` fragen dafür hier:

```python
def once(facts, places, line, code, text):
    """The finding at this line, once, if it lies in one of the places; where it lies in more than one place of the
    same kind, one in the other, whether each gets its own finding is open (NR-72)."""
    if len(places) > 1:
        leave_open(facts, 'NR-72', f'Zeile {line} liegt in {len(places)} Stellen derselben Art, eine in der anderen')
    if places:
        yield Finding(code, line, text)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(prev x {})
(prev y {})
(prev {} {})
```
