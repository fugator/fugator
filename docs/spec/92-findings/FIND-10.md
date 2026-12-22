---
type: rule
id: FIND-10
title: "Formen, die Namen binden"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`apart` in [[20-expressions]] liest von einer solchen Form keinen Teil; welche Formen es sind, sagt `BINDING` in [[DEFOP-31]]"
---
# FIND-10 Formen, die Namen binden

> In einer falsch geschriebenen Form, die Namen bindet, prüft der Prüfer nichts.

Satz S5b zu P5 ([[ADR-0109]]). Namen binden `let`, `fn`, `for-each`, `match`, `xfade` und jede Definition und Deklaration. Fehlt einem `let` ein Ausdruck, weiß der Prüfer nicht, was die Namen in seinem Körper sind, und jede Meldung dort könnte mit der Reparatur verschwinden:

```fuga finding=E-FORM-03@1
(let [a 1 b] (+ b 1))
```

Auch was in sich falsch ist, wartet auf die Reparatur:

```fuga finding=E-FORM-03@1
(let a (+ true 1))
```

```fuga finding=E-FORM-03@1
(defop f [x] -> Int (+ true 1))
1
```

Daneben prüft der Prüfer weiter ([[FIND-02]] sagt dasselbe von einem Halt):

```fuga finding=E-FORM-03@1,E-TYP-09@2
(= (let a 1)
   (+ true 1))
```

Das gilt für jede Regel, auch für die der GPU, für den Zufall und für Namen von Modulen ([[GPU-30]], [[RAND-08]], [[MOD-23]]):

```fuga finding=E-FORM-03@1 size=2x1
(let [a] (if (generate (rel 1.0) (fn [p] 1.0)) 1 2))
```

```fuga finding=E-FORM-03@1 size=2x1
(defop f [x] -> Float (if (generate (rel 1.0) (fn [p] 1.0)) 1.0 2.0))
```

```fuga finding=E-FORM-03@1 size=2x1
(generate (rel 1.0) (fn [p] (let [a] (random 1.0))))
```

```fuga finding=E-FORM-03@1
(let [a] m/foo)
```

```fuga finding=E-FORM-03@1
(let [l/glow 1.5])
```

```fuga finding=E-FORM-03@1
(iterate-until 0 (fn [x i] (+ x 1)) (fn [x]) :max 5)
```

```fuga finding=E-FORM-03@1 size=2x1
(sample (generate (rel 1.0) (fn [p])) (vec2 0.5 0.5))
```
