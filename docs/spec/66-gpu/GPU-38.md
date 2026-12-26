---
type: rule
id: GPU-38
title: "for-each über zwei Pools"
status: decided
diagnostic: E-GPU-10
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-38 for-each über zwei Pools

> Ein `for-each` über zwei Pools, von denen mindestens einer auf der GPU liegt, ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`for-each` über zwei Pools“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 13 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-10`; der Ausweg ist `(prev p.feld start)` (F59). Zwei GPU-Pools, und einer auf der GPU neben einem mit `:domain :cpu`:

```fuga finding=E-GPU-10@3
(let [a (pool Float :capacity 2)
      b (pool Float :capacity 2)]
  (for-each [p a q b] (+ p q)))
```

```fuga finding=E-GPU-10@3
(let [a (pool Float :capacity 2)
      b (pool Float :capacity 2 :domain :cpu)]
  (for-each [p a q b] (+ p q)))
```

Ob ein Pool selbst dort steht oder ein `do`, das ihn gibt, ist gleich:

```fuga finding=E-GPU-10@1
(for-each [p (do (pool Float :capacity 2)) q (pool Float :capacity 2)] (+ p q))
```

```fuga finding=E-GPU-10@1
(for-each [p (pool Float :capacity 2) q (do (pool Float :capacity 2))] (+ p q))
```

Über einen Pool auf der GPU allein ist es kein Fehler:

```fuga clean value=gpu<2.0|4.0>
(let [a (append (pool Float :capacity 2) [1.0 2.0])]
  (for-each [p a] (* p 2.0)))
```

Über zwei CPU-Pools ist es `E-SAMMLUNG-04` ([[COLL-20]]):

```fuga finding=E-SAMMLUNG-04@3
(let [a (pool Float :capacity 2 :domain :cpu)
      b (pool Float :capacity 2 :domain :cpu)]
  (for-each [p a q b] (+ p q)))
```

## Modell

```python
@rule('GPU-38')
def two_pools_on_the_gpu(facts):
    for node in facts.notes.get('for-eachs', []):
        pools = [kind for kind in pools_in_each(node, facts) if kind]
        if len(pools) > 1 and {*pools} != {'pool'}:         # beside a hole behind :domain too: on the CPU two are E-SAMMLUNG-04 (FIND-18)
            yield Finding('E-GPU-10', node.line, 'ein for-each über zwei Pools, einer davon auf der GPU; (prev p.feld start)')
```
