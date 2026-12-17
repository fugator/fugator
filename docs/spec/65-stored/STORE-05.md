---
type: rule
id: STORE-05
title: "Das letzte Save eines Ticks"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: `saved` ([[STORE-01]]) numeriert die `Save` eines Ticks in der Folge seiner Wirkungen, und `content` ([[STORE-03]]) nimmt das letzte in der Folge von `in_order_letters` ([[61-ports]])"
---
# STORE-05 Das letzte Save eines Ticks

> Speichert ein Tick mehrmals in dasselbe `Stored`, gilt das letzte `Save` in der Folge seiner Wirkungen.

Aus P8 ([[ADR-0074]], Satz N5), wie bei zwei `send` an denselben Port ([[ISLAND-07]]). Der Tick speichert 1, dann 2; der nächste liest 2:

```fuga clean value=0,2,2 effects=1->n;2->n,1->n;2->n,1->n;2->n
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n 1)
  (Save n 2)
  v)
```
