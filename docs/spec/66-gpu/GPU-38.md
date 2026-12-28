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

Ist einer der Pools der Parameter eines `fn`, steht der Fehler am Argument, wie bei zwei Pools auf der CPU ([[COLL-20]], [[TYPE-32]]):

```fuga finding=E-GPU-10@3
(let [f (fn [qs] (for-each [p (pool Int :capacity 1) q qs] p))]
  (f
    (pool Int :capacity 1)))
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

Kann erst ein Loch einen der Pools bringen, ist auch sein Ort offen. Neben einem Pool auf der GPU bleibt es ein Fehler, was auch in das Loch kommt ([[FIND-18]]), und neben einem auf der CPU gibt es nur einen der beiden:

```fuga finding=E-GPU-10@4 unfinished=2
(let [g (pool Int :capacity 2)
      xs _
      ys (if true xs g)]
  (for-each [p xs q g] p))
```

```fuga finding=E-SAMMLUNG-04@4 unfinished=2
(let [c (pool Int :capacity 2 :domain :cpu)
      xs _
      ys (if true xs c)]
  (for-each [p xs q c] p))
```

## Modell

```python
def two_not_on_the_cpu(beside):
    """Are there two pools, and not both on the CPU, where they are E-SAMMLUNG-04? Beside a hole behind :domain too (FIND-18)."""
    pools = [kind for kind in beside if kind]
    return len(pools) > 1 and not {*pools} <= {'pool', 'some-pool'}


@rule('GPU-38')
def two_pools_on_the_gpu(facts):
    for node in facts.notes.get('for-eachs', []):
        line = line_beside(node, pools_in_each(node, facts), two_not_on_the_cpu, facts)
        if line:
            yield Finding('E-GPU-10', line, 'ein for-each über zwei Pools, einer davon auf der GPU; (prev p.feld start)')
```
