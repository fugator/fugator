---
type: rule
id: SRC-37
title: "Die Kurve eines Stifts ohne fit"
status: proposed
decisions:
  - "[[ADR-0190]]"
implementation: "keiner: Die Kurve rechnet der Host, bevor das Gerät liefert"
---
# SRC-37 Die Kurve eines Stifts ohne `:fit`

> Ohne `:fit` ist die Kurve eines Stücks `(fit-curve xs :tolerance 0.001)` über seine Punkte `xs`.

Satz N2 aus [[ADR-0190]]. Mit `:fit` sagt es [[SRC-27]]. 0.001 ist auf einem Bild mit 1080 Zeilen ein halbes Pixel: Weiter geht die Kurve an keinem Punkt vorbei, den die Hand geliefert hat ([[DRAW-78]]), und das sieht man nicht. Glatter wird ein Strich, wo das Programm eine größere Toleranz nennt.

Am Typ dessen, was ankommt, ändert `:fit` nichts:

```fuga clean value=0
(Pen stift)
(count (port stift pen))
```

Eine Hand, die beim Ziehen einer Geraden um 0.0005 zittert. Mit 0.001 wird daraus ein einziges Stück, also zwei Anker und zwei Griffe. Mit 0.0001 bliebe das Zittern im Strich:

```fuga clean value=[4|7]
(let [xs [(vec2 0.0 0.0) (vec2 0.25 0.0005) (vec2 0.5 -0.0005) (vec2 0.75 0.0005) (vec2 1.0 0.0)]]
  [(count (points (fit-curve xs :tolerance 0.001)))
   (count (points (fit-curve xs :tolerance 0.0001)))])
```
