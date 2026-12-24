---
type: rule
id: GPU-39
title: "Geometrie im GPU-Körper lesen"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
  - "[[ADR-0112]]"
implementation: "Eine Kurve im GPU-Körper meldet schon [[GPU-24]] oder [[GPU-28]]; an einem `fn` auf der CPU prüft nichts ([[DATA-39]], [[DATA-40]])."
---
# GPU-39 Geometrie im GPU-Körper lesen

> In einem GPU-Körper eine Geometrie zu lesen ist ein Fehler, in einem `fn` auf der CPU nicht.

Satz N70, die Antwort A auf Karte 6 ([[ADR-0112]]): „Ja, nur auf der GPU nicht“. Er tritt an die Stelle des Satzes, der hier stand: „Geometrie im Delegate zu lesen ist ein Fehler.“ ([[ADR-0080]], Karte 6), aus Zeile 14 von kern 9.2 ([[ADR-0058]]). Der Code bleibt `E-GPU-03`, der Ausweg sind die Slots von `draw` (wie F17). Der Grund ist die GPU: Eine Kurve hat keine feste Größe, und ein Shader kann sie nicht lesen; auf der CPU gibt es ihn nicht.

```fuga finding=E-GPU-03@2 size=2x1
(let [linie (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])]
  (generate (rel 1.0) (fn [p] (length-of linie))))
```

Was sich aus der Kurve vorher rechnen lässt, liest der GPU-Körper als Zahl; die drei geraden Stücke bis `(vec2 3.0 0.0)` sind zusammen 3.0 lang:

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [linie (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)])
      lang  (length-of linie)]
  (generate (rel 1.0) (fn [p] lang)))
```

Ein `fn` auf der CPU liest sie, etwa der von `filter` (Karte 6: eine Kurve der Länge 3.0 und eine leere):

```fuga clean value=1
(let [ks [(curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)]) (curve (list Vec2))]]
  (count (filter ks (fn [k] (< 1.0 (length-of k))))))
```

Auch über einen `defop`, den er aufruft, wie `male` in Zeile 197 von SZ-17:

```fuga clean value=5
(defop male [(n Int) (k (Curve Vec2))] -> Int (+ n (count (points k))))
(fold 0 [(curve [(vec2 0.0 0.0)]) (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)])]
  (fn [n k] (male n k)))
```
