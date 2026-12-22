---
type: rule
id: TYPE-32
title: "Ein Parameter, der im Körper nicht passt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`brought` und `blamed` in [[54-types]]"
---
# TYPE-32 Ein Parameter, der im Körper nicht passt

> Passt ein Parameter eines `fn` in dessen Körper nicht, weil erst ein Aufruf oder die Stelle des `fn` ihm seinen Typ gibt, ist das Argument oder der `fn` falsch und nicht der Gebrauch im Körper.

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

Bei einem Delegate ist die Stelle des `fn` sein Aufruf. `filter` gibt ihm die Elemente seiner Sammlung, und der `fn` nimmt sie nicht:

```fuga finding=E-TYP-09@2
(filter [true]
  (fn [x]
    (< x 1)))
```

```fuga finding=E-TYP-09@4
(let [g (fn [x] (+ x 1))]
  (filter
    [true]
    g))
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
