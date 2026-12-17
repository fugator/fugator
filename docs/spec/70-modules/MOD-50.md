---
type: rule
id: MOD-50
title: "Zwei Instanzen in zwei Modulen"
status: decided
diagnostic: E-TYP-14
decisions:
  - "[[ADR-0073]]"
---
# MOD-50 Zwei Instanzen in zwei Modulen

> Stehen zwei Instanzen eines Interfaces für denselben Typ in verschiedenen Modulen, meldet der Prüfer `E-TYP-14` an beiden.

N55 zu P7 ([[ADR-0073]]).

`noch` schreibt eine zweite Instanz; kein Modul benutzt `extra` und `noch` zugleich, und keine ist die zweite:

```fuga finding=E-TYP-14@13,E-TYP-14@21
(module haupt)
(use formen masse wiegen)
(+ (wiege) (groesse (P :x 0.25)))
;; ---
(module formen)
(defrecord P (x Float))
;; ---
(module masse)
(definterface Groesse [t] (groesse [(a t)] -> Float))
;; ---
(module extra)
(use formen masse)
(instance Groesse P (groesse [a] a.x))
;; ---
(module wiegen)
(use formen masse extra noch)
(defop wiege [] -> Float (groesse (P :x 0.5)))
;; ---
(module noch)
(use formen masse)
(instance Groesse P (groesse [a] 1.0))
```

In einem Modul bleibt es die zweite ([[IFACE-05]]):

```fuga finding=E-TYP-14@4
(defrecord P (x Float))
(definterface Groesse [t] (groesse [(a t)] -> Float))
(instance Groesse P (groesse [a] a.x))
(instance Groesse P (groesse [a] 1.0))
1
```

## Modell

Mit einer Instanz meldet der Prüfer nichts ([[MOD-49]]):

```fuga clean value=0.75
(module haupt)
(use formen masse wiegen)
(+ (wiege) (groesse (P :x 0.25)))
;; ---
(module formen)
(defrecord P (x Float))
;; ---
(module masse)
(definterface Groesse [t] (groesse [(a t)] -> Float))
;; ---
(module extra)
(use formen masse)
(instance Groesse P (groesse [a] a.x))
;; ---
(module wiegen)
(use formen masse extra)
(defop wiege [] -> Float (groesse (P :x 0.5)))
```

Auch `derive` schreibt eine Instanz ([[IFACE-07]]); zweimal `(derive Eq P)` in zwei Modulen meldet der Prüfer an beiden:

```fuga finding=E-TYP-14@10,E-TYP-14@14
(module haupt)
(use extra noch)
1
;; ---
(module formen)
(defrecord P (x Int))
;; ---
(module extra)
(use formen)
(derive Eq P)
;; ---
(module noch)
(use formen)
(derive Eq P)
```

```python
@rule('MOD-50')
def instance_in_two_modules(facts):
    trees = [t for t in facts.top if (is_form(t, 'instance') or is_form(t, 'derive')) and len(t.items) > 2] if facts.modules else []
    for t in trees:
        key = text_of(t.items[1]), text_of(t.items[2])
        same = [u for u in trees if (text_of(u.items[1]), text_of(u.items[2])) == key]
        if same[0] is t and any(module_of(u, facts) is not module_of(t, facts) for u in same):
            yield Finding('E-TYP-14', t.line, '({} {}) hat in einem anderen Modul eine Instanz'.format(*key))
```
