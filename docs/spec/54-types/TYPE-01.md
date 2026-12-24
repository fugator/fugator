---
type: rule
id: TYPE-01
title: "Gemeinsam in einem Ausdruck"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`type_of` und `unify` im Prüfer der Typen ([[54-types]]): Ein Ausdruck bekommt seinen Typ mit den Typen, die seine Stelle erwartet"
---
# TYPE-01 Gemeinsam in einem Ausdruck

> Typen werden innerhalb eines Ausdrucks gemeinsam bestimmt: in einer Rechnung, in den Argumenten eines Aufrufs, auch eines generischen, und in den Zweigen von `if` und `match`.

Der Satz ist der erste von Antwort A zu F1; Antwort B, die gilt, schließt ihn mit „Wie A“ ein ([[ADR-0036]]). Über Bindungen hinweg sagt es [[TYPE-02]]. Was eine Zahl dabei wird, sagen [[NUM-07]] und [[NUM-08]]: Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird.

`rgb` erwartet drei `Float` ([[LIB-41]]). Für die Summe in `(rgb (+ 1 2) 0 0)` wird damit ein `Float` erwartet und mit ihr für `1` und `2`; Rot ist 3.0:

```fuga clean value=3.0
(let [c (rgb (+ 1 2) 0 0)]
  c.r)
```

In `(+ (* 2 3) 0.5)` wird für das Produkt ein `Float` erwartet ([[NUM-07]]), also auch für `2` und `3`, und das Ergebnis ist 6.5. Ebenso bekommen die Zweige eines `if` den Typ, den die Rechnung erwartet: `(+ (if true 1 2) 0.5)` ergibt 1.5:

```fuga clean value=6.5
(+ (* 2 3) 0.5)
```

```fuga clean value=1.5
(+ (if true 1 2) 0.5)
```

Erwartet niemand einen `Float`, bleibt alles `Int`:

```fuga clean value=7
(+ (* 2 3) 1)
```

Auch die Argumente eines generischen Aufrufs werden gemeinsam bestimmt. In `18-klang` hat ein `Control` einen `Float` als Vorgabe; die `0` in `:range` wird damit 0.0, und der Aufruf ist gültig. Die Grenzen von `:range` haben den Typ des `:default` ([[SRC-10]]); `main` ist leer ([[TICK-04]]):

```fuga clean
(Control reso :default 0.3 :range [0 0.95])
```

Das gilt auch, wo ein Argument allein seinen Typ nicht sagt. Dem `for-each` über die leere Liste sagt erst die `[1]` daneben, was seine Elemente sind:

```fuga clean value=[1]
(append [1] (for-each [x []] x))
```
