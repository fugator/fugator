---
type: rule
id: LAG-21
title: "Ein Tick für jedes Bild"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-21 Ein Tick für jedes Bild

> Mit Bildschirm rechnet `main` einen Tick für jedes Bild, das der Bildschirm des im Text ersten `Output` zeigt, an den `main` schreibt.

Satz B1 ([[ADR-0181]], Karte 3: „A: 144-mal, wie der Bildschirm“). „Im Bildtakt ist ein Tick ein gezeigtes Bild“ (E13). Die Ticks liegen dann nicht auf dem Raster, sondern bei der Zeit ihres Bildes; [[TIME-03]] meint hier diese Zeit. Bei 144 Bildern liegt Tick k bei ⌊k·254.016.000.000/144⌋:

```fuga finding=W-KOSTEN-02@4 value=[0|1|144],[1|2|144],[2|3|144]
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [n (+ (prev n 0) 1)]
  [(round-int (* 144.0 (seconds now))) n (round-int tick-rate)])
;; @ 0 wand :shows 144
```

Ein Zähler, der bei 60 Bildern nach einer Sekunde auf 60 steht, steht hier auf 144. Was mit einer festen Zahl je Tick verklingt, verklingt damit auf einem schnellen Schirm schneller; `check` weist darauf hin ([[STATE-55]]).

„Erster“ heißt erster im Text, wie bei der Bezugsgröße ([[RASTER-16]]): Es zählt das erste `output` von `main`, auch in einem Operator, den sie aufruft. Jeder andere Bildschirm zeigt das neueste fertige Bild. Hier ist es `wand`, obwohl `boden` in der `Venue` zuerst steht:

```fuga clean value=0,1,2
(Venue Foyer (Output boden :display 2) (Output wand :display 1))
(defop schwarz [] -> (Texture Color) (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(output wand (schwarz))
(output boden (schwarz))
(round-int (* 50.0 (seconds now)))
;; @ 0 boden :shows 144
;; @ 0 wand :shows 50
```

```fuga clean value=0,1,2
(Venue Foyer (Output boden :display 2) (Output wand :display 1))
(defop zeige [] -> Unit (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
(zeige)
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 50.0 (seconds now)))
;; @ 0 boden :shows 144
;; @ 0 wand :shows 50
```

Sagt ein `output`, wie sein Bild auf den Ausgang passt ([[RASTER-27]]), zählt es wie jedes andere, hier wieder `wand`:

```fuga clean value=0,1,2
(Venue Foyer (Output boden :display 2) (Output wand :display 1))
(defop schwarz [] -> (Texture Color) (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(output wand (schwarz) :fit :cover)
(output boden (schwarz))
(round-int (* 50.0 (seconds now)))
;; @ 0 boden :shows 144
;; @ 0 wand :shows 50
```

Ohne `Venue` ist es der Ausgang `main`:

```fuga clean value=0,1,2
(output main (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 50.0 (seconds now)))
;; @ 0 main :shows 50
```

Schreibt `main` an keinen Ausgang für Bilder, zählt sie auch keine; sie rechnet dann wie ohne Bildschirm mit 60 ([[ISLAND-23]]):

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1))
(round-int (* 60.0 (seconds now)))
;; @ 0 wand :shows 144
```

## Modell

```python
def first_output(trees):
    """The output for pictures to which main writes first in the text, itself or in an operator it calls; None where it
    writes to none."""
    shown = {name for name, sink in island_heads(trees).sinks.items() if sink.what == 'image'}
    bodies, found, met = {d.items[1].text: d for d in definitions(trees, 'defop')}, [], list(expressions(trees))
    for tree in met:                                      # it grows on the way
        for n in inside(tree):
            if is_call(n) and n.items[0].text == 'output' and len(n.items) in (3, 5) and text_of(n.items[1]) in shown:
                found.append(n)
            if is_name(n) and n.text in bodies:
                met.append(bodies.pop(n.text))
    return min(found, key=lambda n: n.path).items[1].text if found else None
```
