---
type: rule
id: IFACE-26
title: "Wie `hash` einen Wert mit `Hash` nimmt"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`words` in [[RAND-06]] und `hash_typed` in [[RAND-05]]"
---
# IFACE-26 Wie `hash` einen Wert mit `Hash` nimmt

> Nach `(derive Hash T)` nehmen `hash`, `hash-float` und das Salz von `random`, `random2` und `random3` einen Wert von `T` wie die Werte seiner Felder in ihrer Folge, bei einem Enum die Nummer seines Falls ab 0 und dahinter die Werte seines Payloads.

Satz N56 zu W3 ([[ADR-0112]]): wie ein Vektor schon seine Komponenten gibt.

```fuga clean value=true
(defrecord B (n Int) (m Int))
(derive Hash B)
(= (hash (B :n 1 :m 2)) (hash 1 2))
```

```fuga clean value=true
(defenum F (A) (B (n Int)))
(derive Hash F)
(= (hash (B 7)) (hash 1 7))
```

```fuga clean value=true
(defrecord B (n Int))
(derive Hash B)
(= (hash-float (B :n 7)) (hash-float 7))
```

Als Salz ebenso:

```fuga clean value=[true|true]
(defrecord B (n Int))
(derive Hash B)
(for-each [k [1 2]]
  (let [wurf (fn [s] (hash s 3))] (= (wurf (B :n k)) (hash k 3))))
```

```pycon
>>> run_program(read('(defrecord B (n Int))\n(derive Hash B)\n(random (B :n 7))'), 3) == run_program(read('(random 7)'), 3)
True
>>> run_program(read('(defenum F (A) (B (n Int)))\n(derive Hash F)\n(random2 (B 7))'), 3) == run_program(read('(random2 1 7)'), 3)
True
```

Ein Feld mit einem eigenen Record gibt dessen Felder:

```fuga clean value=true
(defrecord A (x Float))
(defrecord B (n Int) (a A))
(derive Hash A)
(derive Hash B)
(= (hash (B :n 1 :a (A :x 0.5))) (hash 1 0.5))
```

Ohne `derive` ist ein Record dort `E-TYP-09` ([[RAND-05]]):

```fuga finding=E-TYP-09@2
(defrecord B (n Int))
(hash (B :n 1))
```

Ein Schlüssel wird er dadurch nicht ([[EACH-22]]):

```fuga finding=E-TYP-02@3
(defrecord B (n Int))
(derive Hash B)
(for-each [b [(B :n 1)] :key b] (let [n (+ (prev n 0) 1)] n))
```
