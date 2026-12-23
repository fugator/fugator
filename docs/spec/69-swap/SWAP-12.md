---
type: rule
id: SWAP-12
title: "Ein Verlust braucht eine Bestätigung"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 6"
---
# SWAP-12 Ein Verlust braucht eine Bestätigung

> Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung.

Aus Schritt 6, Satz 1, ohne den Teil zum Plan ([[ADR-0074]], Satz N43); den Plan kennt das Modell nicht (Kasten `hints`). Flüchtig ist nach B1 Regel 1 Zustand auf der GPU, den das Modell nicht übernimmt (Kasten `gpu-state` in [[69-swap]]); jede Zelle auf der CPU ist nicht flüchtig (P13 im Dokument des Pakets). Z7, *Umbenannte Bindung*: Die Zelle von `n` geht verloren; mit `confirm` gilt der Swap ([[SWAP-14]]):

```fuga clean value=1,2,3,10,20,30
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3 confirm
(let [zahl (+ (prev zahl 0) 1)]
  (* 10 zahl))
```

Eine Bindung, deren Wert kein `prev` liest, ist keine Zelle: Getauscht werden nur Zellen und Host-Zustand (E16 Regel 1), und jeder Tick rechnet sie neu. Ihr Name darf sich ohne Bestätigung ändern:

```fuga clean value=2,4,6,12,15,18
(let [t (+ (prev t 0) 1)
      x (* 2 t)]
  x)
;; === swap 3
(let [t (+ (prev t 0) 1)
      y (* 3 t)]
  y)
```

Ein Name, den ein Ablauf hält ([[STEP-22]]), ist dagegen Zustand, auch wenn kein `prev` ihn liest; solche Namen nennt `KEPT`.

## Modell

```python
KEPT = []                 # functions(facts) -> {(the place of the form that binds it, name)} for each name that keeps its value without a prev (chapter 91)


def computed_anew(cell, side):
    """Is it no cell that a swap takes over, but a name that a form binds and no prev reads, computed anew in each tick?"""
    place, name = cell
    read = {(u.binding.place, u.binding.name) for u in [n.target for n in side.facts.notes.get('prevs', [])] if u and u.binding}
    read |= {held for kept in KEPT for held in kept(side.facts)}
    return (written(place), name) in {(b.place, b.name) for b in side.facts.bindings} - read
```
