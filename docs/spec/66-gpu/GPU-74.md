---
type: rule
id: GPU-74
title: "Ein Vergleich nahe seiner Schwelle"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, misst die Engine an ihrer eigenen Referenz auf der CPU."
---
# GPU-74 Ein Vergleich nahe seiner Schwelle

> Ein Vergleich von `Float` in einem GPU-Körper darf auf der GPU nur dann anders ausgehen als in seiner Bedeutung, wenn die Abweichung, die [[AN-03]] seinen Argumenten zulässt, ihn kippen kann.

Satz N21 ([[ADR-0129]]), Karte zu [[NR-100]]. Ein Partikel nahe seinem Ende kann also auf einer anderen Karte ein Bild früher sterben. „Nahe“ ist keine feste Zahl; es folgt aus der Rechnung davor ([[GPU-76]]). 0.1 mal 5.0 ist genau 0.500000007450580596923828125 und rundet nach [[NUM-11]] zu 0.5. Eine GPU darf auch die Nachbarzahl darüber geben, und dann ist der Vergleich wahr: Das Modell gibt 0, eine GPU darf hier 0, 1 oder 2 geben.

```fuga clean value=gpu[0]
(let [ps (pool Float :capacity 2 :init (fn [i] 0.1))]
  (count (filter ps (fn [x] (< 0.5 (* x 5.0))))))
```

0.25 mal 5.0 ist 1.25, und keine Abweichung eines Schritts bringt es an 0.5 heran. Hier gibt jede GPU 2:

```fuga clean value=gpu[2]
(let [ps (pool Float :capacity 2 :init (fn [i] 0.25))]
  (count (filter ps (fn [x] (< 0.5 (* x 5.0))))))
```
