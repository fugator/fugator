---
type: rule
id: DEFOP-14
title: "Ein let im Körper verdeckt einen Parameter"
status: proposed
decisions:
  - "[[ADR-0040]]"
implementation: "in `lookup_let` ([[LET-03]]) und [[LET-04]]: Die Parameter sind eine Ebene wie die eines `let` weiter außen"
---
# DEFOP-14 Ein `let` im Körper verdeckt einen Parameter

> Ein `let` im Körper eines `defop` verdeckt einen Parameter wie einen äußeren Namen, mit der Ausnahme aus LET-04.

```fuga clean value=2
(defop f [(x Int)] -> Int
  (let [x 2]
    x))
(f 1)
```

Wie bei einem äußeren Namen ([[LET-06]]) meint der Name im Ausdruck seiner eigenen Bindung noch den Parameter:

```fuga clean value=2
(defop f [(x Int)] -> Int
  (let [x (+ x 1)]
    x))
(f 1)
```

Die Ausnahme aus [[LET-04]]: Ein `prev` vor der Bindung, das nach vorn auf sie blicken könnte, ist mehrdeutig:

```fuga finding=E-NAME-03@2
(defop f [(x Int)] -> Int
  (let [y (prev x 0)
        x 2]
    y))
(f 1)
```

Liegt die Bindung vor dem `prev`, ist nichts mehrdeutig:

```fuga clean value=0,2
(defop f [(x Int)] -> Int
  (let [x 2
        y (prev x 0)]
    y))
(f 1)
```
