---
type: rule
id: TYPE-32
title: "Ein Parameter, der seinen Typ erst von außen hat"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`brought` und `blamed` in [[54-types]]"
---
# TYPE-32 Ein Parameter, der seinen Typ erst von außen hat

> Bekommt ein Parameter eines `fn` seinen Typ erst durch einen Aufruf oder durch eine Stelle, an der der Name des `fn` steht, und passt er damit im Körper nicht, ist das Argument oder dieser Name falsch und nicht der Gebrauch im Körper.

Satz S4i aus dem Nachtrag des Pakets ([[ADR-0109]]). Einem Operator im Körper genügt manchmal, dass `x` eine Zahl ist, ein anderer verlangt gleich ein `Int`. Der Fehler ist beide Male das `true`:

```fuga finding=E-TYP-09@3
(let [f (fn [x] (mod x 2))]
  (f
    true))
```

```fuga finding=E-TYP-09@3
(let [f (fn [x] (+ x 1))]
  (f
    true))
```

```fuga finding=E-TYP-09@3
(let [f (fn [x] (length x))]
  (f
    true))
```

```fuga finding=E-TYP-07@3
(let [f (fn [x] (count x))]
  (f
    true))
```

```fuga finding=E-TYP-07@3
(let [f (fn [x] (append x [1]))]
  (f
    1))
```

Geht der Wert durch zwei Aufrufe, steht der Befund am ersten, bei dem Wert:

```fuga finding=E-TYP-09@5
(let [g (fn [z]
          (let [f (fn [x] (+ x 1))]
            (f z)))]
  (g
    true))
```

Ein `fn`, das seinen Parameter nur weitergibt, sagt über dessen Typ nichts. Falsch ist auch hier das `true`, und nicht `y`:

```fuga finding=E-TYP-07@4
(let [f (fn [x] (count x))
      g (fn [y] (f y))]
  (f
    true))
```

```fuga finding=E-TYP-07@4
(let [f (fn [x] (sum x))
      g (fn [z] (iterate z 2 (fn [y i] (f y))))]
  (f
    0.5))
```

Wo ein Operator eine Funktion erwartet und der Name des `fn` steht, ist es der Name:

```fuga finding=E-TYP-09@4
(let [g (fn [x] (+ x 1))]
  (filter
    [true]
    g))
```

Steht der `fn` selbst dort, hat er seine Typen von dieser Stelle, und falsch ist der Gebrauch im Körper, wie bei einem `defop`, dessen Parameter ihren Typ nennen:

```fuga finding=E-TYP-09@3
(filter [true]
  (fn [x]
    (< x 1)))
```

```fuga finding=E-TYP-09@3
(filter [true]
  (fn [x]
    (< (+ x 1) 2)))
```

Eine Funktion ist kein Element einer Liste ([[FN-27]]), auch wenn sie als Argument kommt:

```fuga finding=E-FUNKTION-02@3
(let [f (fn [x] [x])]
  (f
    (fn [y] 1)))
```

Der Satz spricht vom Parameter selbst. Bei einem Feld oder einem anderen Namen steht der Befund am Gebrauch:

```fuga finding=E-TYP-09@2
(defrecord P (x Bool))
(let [f (fn [p] (+ p.x 1))]
  (f
    (P :x true)))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (let [y x] (+ y 1)))]
  (f
    true))
```

Brauchen zwei Aufrufe `f` mit zwei Typen, ist es `E-TYP-10` ([[TYPE-22]]):

```fuga finding=E-TYP-10@3
(let [f (fn [x] (+ x 1))
      a (f 1)]
  (f true))
```
