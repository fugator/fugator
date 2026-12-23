---
type: rule
id: NUM-05
title: "Int, wo ein Float erwartet wird"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0017]]"
  - "[[ADR-0063]]"
  - "[[ADR-0088]]"
  - "[[ADR-0107]]"
  - "[[ADR-0111]]"
implementation: "`mismatch` in [[54-types]], der Befund in [[TYPE-04]], an einer Zelle in [[PREV-12]]"
---
# NUM-05 `Int`, wo ein `Float` erwartet wird

> Ein `Int`, wo ein `Float` erwartet wird, ist ein Fehler.

Ein `Int` mischt sich nicht mit einem `Float`. In `(+ n 0.5)` wird für `n` ein `Float` erwartet ([[NUM-07]]); ist `n` ein `Int`, ist das ein Fehler, `E-TYP-09` ([[TYPE-04]]). Hier ist `n` aber kein `Int`: Nach [[TYPE-02]] legen sein Ausdruck und jeder Gebrauch den Typ eines Namens zusammen fest, `n` ist ein `Float`, und die beiden Programme ergeben 1.5 und `false`.

```fuga clean value=1.5
(let [n 1]
  (+ n 0.5))
```

```fuga clean value=false
(let [n 1]
  (< n 0.5))
```

Ein Fehler nach diesem Satz ist dagegen `(+ n 0.5)`, wenn `n` die Zelle eines `prev` mit dem Startwert 0 liest: Die Zelle ist ein `Int` ([[PREV-07]], [[PREV-08]]), und daran ändert der Gebrauch nichts:

```fuga finding=E-TYP-09@1
(let [n (prev n 0)] (+ n 0.5))
```

Den Typ einer Zelle bestimmt ihr Startwert allein ([[PREV-07]]). Hier ist der Startwert 0.5, und an der 1, die in die Zelle kommt, wird der Typ der Zelle erwartet ([[PREV-12]]); die 1 ist also ein `Float` ([[NUM-08]]). Der Prüfer warnt hier außerdem nach [[PREV-05]]; das Programm ergibt 0.5:

```fuga finding=W-ZUSTAND-03@1 value=0.5 ticks=1
(prev 1 0.5)
```

Nach [[IF-01]] haben beide Zweige eines `if` denselben Typ, und nach [[TYPE-04]] ist die `1` dann ein `Float`: `(if c 1 0.5)` ist ein `Float`, in jedem Tick, welcher Zweig auch läuft. In den folgenden Programmen wechselt deshalb kein Name und keine Zelle von einem Tick zum nächsten zwischen `Int` und `Float`, auch nicht, wo der Zustand dazwischen neu beginnt; ein Name eines `let` hat eine Zelle wie ein `prev` ([[LET-05]]).

```fuga clean value=7,7 ticks=2
(let [c (not (prev c true))
      v (if c 1 0.5)]
  7)
```

```fuga clean value=0.5,1.0 ticks=2
(let [c (not (prev c true))]
  (if c 1 0.5))
```

Im zweiten Tick beginnt hier der Teil im `reset-when` neu; `v` ist in beiden Ticks ein `Float`:

```fuga clean value=7,7 ticks=2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2)
    (let [v (if (= t 1) 1 0.5)]
      7)))
```

Ebenso über ein `if` im Zweig eines `if`: Der äußere zweite Zweig ist ein `Float`, also auch der innere `if` und seine `1` und `2`. Im ersten Tick läuft der erste Zweig, im zweiten der zweite:

```fuga clean value=7,7 ticks=2
(let [s (+ (prev s 0.0) 1.0)
      v (if (< s 1.5)
          (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
          (/ 1.0 (- s 1.0)))]
  7)
```

```fuga clean value=7,7 ticks=2
(let [s (+ (prev s 0.0) 1.0)]
  (reset-when (< 1.5 s)
    (let [v (if (< s 1.5)
              (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
              (/ 1.0 (- s 1.0)))]
      7)))
```

Ebenso der Wert des Programms: Er ist in beiden Ticks ein `Float`, im ersten 1.0 aus dem inneren `if`, im zweiten 1.0 aus der Division:

```fuga clean value=1.0,1.0 ticks=2
(let [s (+ (prev s 0.0) 1.0)]
  (if (< s 1.5)
    (if (< (/ 1.0 (- s 2.0)) 5.0) 1 2)
    (/ 1.0 (- s 1.0))))
```
