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
