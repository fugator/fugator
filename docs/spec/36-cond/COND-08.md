---
type: rule
id: COND-08
title: "`cond` als Name"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`scan_cond` steht in `SCANNERS`; `scan` fragt es nur, wo keine Bindung den Namen verdeckt ([[20-expressions]])"
---
# COND-08 `cond` als Name

> Der Kopf `cond` ist ein Name wie die der Bibliothek: Eine Bindung verdeckt ihn.

S8 des Pakets ([[ADR-0135]], Punkt P6), [[LET-11]] für `cond`. Am Kopf eines Aufrufs meint der Name die Bindung:

```fuga clean value=1
(let [cond (fn [x] x)]
  (cond 1))
```

```fuga clean value=4
(let [cond (+ 1 3)]
  cond)
```

Ein Parameter und ein `defop` verdecken ihn ebenso ([[DEFOP-13]], [[DEFOP-08]]):

```fuga clean value=2
(defop f [(cond Int)] -> Int cond)
(f 2)
```

```fuga clean value=5
(defop cond [(x Int)] -> Int (+ x 1))
(cond 4)
```

Die Bindung verdeckt ihn im ganzen `let` ([[LET-08]]); vor ihr ist er ein Vorwärtsverweis ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [a    (cond 1)
      cond (fn [x] x)]
  a)
```

Daneben bleibt er die Form:

```fuga clean value=3
(+ (cond (true 1) :else 5)
   (let [cond (fn [x] x)] (cond 2)))
```

Ein Modul mit einem Operator `cond` meint seinen eigenen, ein anderes die Form ([[MOD-05]]); bringt `use` den Namen ohne Vorsatz, verdeckt er sie auch dort:

```fuga clean value=12
(use zahlen :as z)
(+ (cond (true 2) :else 0) (z/zehn 0))
;; ---
(module zahlen)
(defop cond [(x Int)] -> Int (+ x 10))
(defop zehn [(x Int)] -> Int (cond x))
```

```fuga clean value=14
(use zahlen)
(cond 4)
;; ---
(module zahlen)
(defop cond [(x Int)] -> Int (+ x 10))
```
