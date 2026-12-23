---
type: rule
id: PREV-08
title: "Literal und leerer Startwert"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`type_prev` im Prüfer der Typen ([[54-types]]): Ein Zahlliteral ohne Punkt im Startwert ist ein `Int`; ein Startwert, dessen Typ nicht ganz feststeht, ist `E-TYP-01` ([[TYPE-13]])"
---
# PREV-08 Literal und leerer Startwert

> Ein Zahlliteral ohne Punkt als Startwert ist ein `Int`; ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`.

Aus F2, Antwort A ([[ADR-0036]]). Die Karte sagte dazu: "(prev x 0) ist eine Int-Zelle; (+ (prev x 0) 0.5) ist ein Fehler mit dem Vorschlag 0.0." Hier ist `x` wegen seines Startwerts ein `Int`, und `(+ x 0.5)` braucht ihn als `Float`; das ist ein Fehler mit dem Vorschlag `0.0`:

```fuga finding=E-TYP-09@2
(let [x (+ (prev x 0) 1)]
  (+ x 0.5))
```

Ein leerer Startwert ohne Typ ist ein Fehler; der Fehlerkorpus meldet ihn mit F05: "Der Startwert (list) hat keinen Elementtyp. Schreibe (list Stroke)." Das gilt auch, wenn der Gebrauch den Elementtyp festlegen könnte, wie hier `append` mit einer Liste aus einem `Stroke` (`append` hängt eine Sammlung an, [[ADR-0052]]):

```fuga finding=E-TYP-01@2
(defrecord Stroke (x Float))
(let [strokes (append (prev strokes (list)) (list (Stroke :x 0.5)))]
  (count strokes))
```

Ein `Int` wird nur das Literal. Wo der Startwert keines hat und nichts sagt, welche Zahl er ist, braucht er seinen Typ, wie außerhalb eines `prev` ([[TYPE-13]]):

```fuga finding=E-TYP-01@1
(let [x (prev x (min-of [] :else (sum [])))]
  x)
```

Ist die Zahl im Startwert ein `Int` und keine Sammlung, ist das ein Fehler ([[EACH-02]]), und aus ihm folgt keiner am Typ des Startwerts:

```fuga finding=E-TYP-07@1
(let [x (prev x (for-each [y 1] y))]
  1)
```

```fuga finding=E-TYP-07@1
(let [x (prev x (vec2 1 (sum 1)))]
  1)
```

Mit dem Typ ist der Startwert gültig, und die Werte sind 1, 2, 3, 4:

```fuga clean value=1,2,3,4
(defrecord Stroke (x Float))
(let [strokes (append (prev strokes (list Stroke)) (list (Stroke :x 0.5)))]
  (count strokes))
```

Ebenso mit `Int` statt `Stroke` ([[COLL-05]]):

```fuga finding=E-TYP-01@1
(let [xs (append (prev xs (list)) [1])]
  (count xs))
```

Mit dem Typ rechnet es 1, 2, 3, 4:

```fuga clean value=1,2,3,4
(let [xs (append (prev xs (list Int)) [1])]
  (count xs))
```

Steht das Literal nicht allein, sondern neben einem Namen, der ein `Float` ist, ist es selbst einer ([[NUM-08]]), und die Zelle hält ein `Float`; so ist es auch, wenn der Startwert vorher einen Namen bekommt:

```fuga clean value=1.75,2.0,2.25,2.5
(let [a 0.5
      c (+ (prev c (+ 1 a)) 0.25)]
  c)
```

```fuga clean value=1.75,2.0,2.25,2.5
(let [a 0.5
      b (+ 1 a)
      c (+ (prev c b) 0.25)]
  c)
```

Bindet der Startwert selbst Namen, legen deren Gebräuche den Typ mit fest ([[TYPE-02]]). `y` ist zuerst leer, und `[y [1]]` sagt, dass es eine Liste von `Int` ist; damit hat auch das `for-each` darüber einen ganzen Typ. Die Werte sind die leere Liste und dann dreimal `[2]`:

```fuga clean value=[],[2],[2],[2]
(let [n (prev m (let [y [] z [y [1]]] (for-each [x y] x)))
      m [2]]
  n)
```
