---
type: rule
id: PREV-08
title: "Literal und leerer Startwert"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]]); an einer leeren Liste ohne Typ im Startwert hält es an ([[COLL-05]])"
---
# PREV-08 Literal und leerer Startwert

> Ein Zahlliteral ohne Punkt als Startwert ist ein `Int`; ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`.

Aus F2, Antwort A ([[ADR-0036]]). Die Karte sagte dazu: "(prev x 0) ist eine Int-Zelle; (+ (prev x 0) 0.5) ist ein Fehler mit dem Vorschlag 0.0." Hier ist `x` wegen seines Startwerts ein `Int`, und `(+ x 0.5)` braucht ihn als `Float`; das ist ein Fehler mit dem Vorschlag `0.0`. Das Modell hält an:

```fuga clean open=signatures
(let [x (+ (prev x 0) 1)]
  (+ x 0.5))
```

Ein leerer Startwert ohne Typ ist ein Fehler; der Fehlerkorpus meldet ihn mit F05: "Der Startwert (list) hat keinen Elementtyp. Schreibe (list Stroke)." Das gilt auch, wenn der Gebrauch den Elementtyp festlegen könnte, wie hier `append` mit einem `Stroke`. Das Modell kennt keine Records:

```fuga clean open=library
(defrecord Stroke (x Float))
(let [strokes (append (prev strokes (list)) (Stroke :x 0.5))]
  (count strokes))
```

Mit dem Typ ist der Startwert gültig, und die Werte sind 1, 2, 3, 4:

```fuga clean open=library
(defrecord Stroke (x Float))
(let [strokes (append (prev strokes (list Stroke)) (Stroke :x 0.5))]
  (count strokes))
```

Mit `Int` statt `Stroke` hält das Modell am leeren Startwert ohne Typ an, weil es Typen nicht prüft und den Code des Fehlers nicht kennt ([[COLL-05]]):

```fuga clean open=signatures
(let [xs (append (prev xs (list)) [1])]
  (count xs))
```

Mit dem Typ rechnet es 1, 2, 3, 4:

```fuga clean value=1,2,3,4
(let [xs (append (prev xs (list Int)) [1])]
  (count xs))
```
