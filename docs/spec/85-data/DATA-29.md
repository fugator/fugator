---
type: rule
id: DATA-29
title: "Eine andere Randregel"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-09
implementation: "`type_at_place` in [[DATA-26]]"
---
# DATA-29 Eine andere Randregel

> Eine andere Randregel an `at` als `:clamp` und `:wrap` ist `E-TYP-09`.

Satz N44 zu W2 ([[ADR-0112]]): `:zero` hätte über einer Liste von Records keinen Wert, und `:mirror` schreibt kein Programm.

```fuga finding=E-TYP-09@1
(or-else (at [10 20 30] 1 :edge :mirror) 0)
```

```fuga finding=E-TYP-09@1
(or-else (at [10 20 30] 1 :edge (None)) 0)
```

Was in einem solchen Ausdruck selbst falsch ist, meldet der Prüfer auch:

```fuga finding=E-TYP-07@1,E-TYP-09@1
(or-else (at [10 20 30] 1 :edge (first 5)) 0)
```

Die Regel steht im Text des Aufrufs, wie an `sample`; ein Name ist keine von beiden:

```fuga finding=E-TYP-09@1
(let [rand :wrap] (or-else (at [10 20 30] 1 :edge rand) 0))
```

```fuga clean value=20
(or-else (at [10 20 30] 1 :edge :wrap) 0)
```
