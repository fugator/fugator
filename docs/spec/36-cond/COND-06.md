---
type: rule
id: COND-06
title: "Der Typ der Fälle"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`type_cond` im Prüfer der Typen ([[54-types]]), der Befund in [[TYPE-04]]"
---
# COND-06 Der Typ der Fälle

> Die Fälle eines `cond` bekommen ihren Typ mit dem Ausdruck, wie die Zweige eines `match`.

S6 des Pakets ([[ADR-0135]], Punkt P4), [[TYPE-04]] für `cond`. Die `1` ist hier ein `Float`, und der Wert ist 1.0:

```fuga clean value=1.0
(cond (true 1) :else 0.5)
```

```fuga clean value=1.0
(cond (true 1) (false 2) :else 0.5)
```

Passt ein Fall nicht zu den anderen, gibt es einen Befund, in seiner Zeile:

```fuga finding=E-TYP-09@2
(cond (true  1)
      (false "a")
      :else  0)
```

```fuga finding=E-TYP-09@3
(cond (true  1)
      (false 2)
      :else  "a")
```

In der Treppe steht der Befund an der falschen Stelle, denn dort vergleicht der Prüfer `"a"` nur mit der `0` dahinter:

```fuga finding=E-TYP-09@4
(if true 1
  (if false
    "a"
    0))
```

Passen zwei Fälle nicht, sind es zwei:

```fuga finding=E-TYP-09@2,E-TYP-09@3
(cond (true  true)
      (false "a")
      :else  "b")
```

Passt ein Fall nicht, sagt der Prüfer nicht auch noch, dass das `cond` nicht an seine Stelle passt ([[TYPE-25]]):

```fuga finding=E-TYP-09@2
(not (cond (true  1.5)
           (false "a")
           :else  0.5))
```

Sonst ist sein Typ der seiner Fälle:

```fuga finding=E-TYP-09@1
(not (cond (true  1)
           (false 2)
           :else  0))
```

Ein `cond` gibt keine Funktion, wie `if` und `match` ([[FN-29]]):

```fuga finding=E-FUNKTION-01@1
(let [f (cond (true  (fn [x] (+ x 1)))
              (false (fn [x] x))
              :else  (fn [x] 0))]
  1)
```

Auch neben einem Loch vergleicht der Prüfer sie der Reihe nach, ob der letzte Fall eine Zahl ist oder ein `prev`. Der zweite Fall ist hier ein `Bool`, und die beiden danach sind keiner:

```fuga finding=E-TYP-09@3,E-TYP-09@4 unfinished=1,2,3
(not (cond (true  _)
           (false (not _))
           (true  (+ 1 _))
           :else  2))
```

```fuga finding=E-TYP-09@3,E-TYP-09@4,W-ZUSTAND-03@4 unfinished=1,2,3
(not (cond (true  _)
           (false (not _))
           (true  (+ 1 _))
           :else  (prev 1 2)))
```
