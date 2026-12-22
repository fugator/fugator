---
type: rule
id: TYPE-28
title: "Falsch ist der letzte Ausdruck des Körpers"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`origin` in [[54-types]]"
---
# TYPE-28 Falsch ist der letzte Ausdruck des Körpers

> Kommt der Wert eines Ausdrucks aus seinem Körper, bei `let`, `do`, `reset-when`, `every-when` und `every`, ist der letzte Ausdruck des Körpers falsch.

Satz S4d zu P4 ([[ADR-0109]]). Der Befund steht, wo der Wert herkommt:

```fuga finding=E-TYP-09@3
(defop f [] -> Int
  (let [x 1]
    true))
(f)
```

Auch durch mehrere Körper hindurch:

```fuga finding=E-TYP-09@4
(+ 1
   (reset-when true
     (let [x 1]
       true)))
```

`do` ist kein Name einer Kernform, und ein Programm darf ihn binden ([[LET-10]]). Dann ist `(do 1 2)` ein Aufruf und hat keinen Körper; der Befund steht am Aufruf:

```fuga finding=E-TYP-09@3
(let [do (fn [a b] true)]
  (+ 1
     (do 1
         2)))
```

Ein `if`, ein `match`, ein `when` und ein `for-each` haben keinen Körper in diesem Sinn. Passt ihr Typ als Ganzes nicht, steht der Befund an ihnen:

```fuga finding=E-TYP-08@2
(let [a true]
  (if a
    1
    2)
  3)
```

[[FN-32]] sagt die Zeile selbst und bleibt, wie es ist.
