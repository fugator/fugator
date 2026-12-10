---
type: rule
id: DEFOP-13
title: "Ein Parameter verdeckt"
status: proposed
decisions:
  - "[[ADR-0040]]"
implementation: "in `lookup_let` ([[LET-03]]): Die Parameter sind die innerste Ebene um den Körper ([[50-fn]], [[52-defop]]), und `lookup_let` sucht vor `lookup_defop`"
---
# DEFOP-13 Ein Parameter verdeckt

> Ein Parameter eines `fn` oder `defop` verdeckt im Körper einen gleichen Namen aus einem `let` weiter außen, einen eingebauten Namen, einen Namen der Bibliothek und den Namen eines `defop`.

Einen Namen aus einem `let` weiter außen ([[LET-04]]: "Verdecken über Ebenen ist erlaubt"):

```fuga clean value=10
(let [x 1
      f (fn [x] (* x 2))]
  (f 5))
```

Einen eingebauten Namen, hier einen Wert aus kern 1.3:

```fuga clean value=5
(let [g (fn [now] now)]
  (g 5))
```

Einen Namen der Bibliothek, hier einen aus kern 4.4 Nr. 6, und einen Operator:

```fuga clean value=2
(defop f [(rising Int)] -> Int rising)
(f 2)
```

```fuga clean value=3
(defop f [(not Int)] -> Int not)
(f 3)
```

Den Namen eines `defop`, auch des eigenen:

```fuga clean value=1
(defop f [(f Int)] -> Int f)
(f 1)
```

Nur im Körper; außerhalb meint der Name weiter den `defop`, beim Parameter eines anderen `defop` wie bei dem eines `fn`:

```fuga clean value=3
(defop f [] -> Int 1)
(defop g [(f Int)] -> Int f)
(+ (g 2) (f))
```

```fuga clean value=6
(defop f [] -> Int 1)
(let [g (fn [f] f)]
  (+ (g 5) (f)))
```

Den Namen einer Kernform bindet ein Parameter nicht ([[LET-10]]). Ein `let` im Körper verdeckt seinerseits einen Parameter ([[DEFOP-14]]).
