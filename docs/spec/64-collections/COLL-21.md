---
type: rule
id: COLL-21
title: "Ein Pool und Events stehen im for-each allein"
status: decided
diagnostic: E-SAMMLUNG-05
decisions:
  - "[[ADR-0052]]"
---
# COLL-21 Ein Pool und Events stehen im `for-each` allein

> Steht in einem `for-each` neben Events eine zweite Sammlung oder neben einem Pool eine Liste oder `Seq`, ist es `E-SAMMLUNG-05`.

N16 ([[ADR-0052]], Karte zu P4). Der Vorschlag ist `:index` oder `(prev p.feld start)`:

```fuga finding=E-SAMMLUNG-05@2
(let [ps (append (pool Int :capacity 4 :domain :cpu) [7 9])]
  (for-each [p ps i (range 2)] (+ p i)))
```

```fuga clean value=<7|10|_|_>
(let [ps (append (pool Int :capacity 4 :domain :cpu) [7 9])]
  (for-each [p ps :index i] (+ p i)))
```

Ebenso neben einem Pool auf der GPU:

```fuga finding=E-SAMMLUNG-05@2
(let [ps (append (pool Int :capacity 4) [7 9])]
  (for-each [p ps i (range 2)] (+ p i)))
```

Listen und `Seq` dürfen nebeneinander stehen:

```fuga clean value=[0|6]
(for-each [x [5 6] i (range 2)] (* x i))
```

Neben Events, dem Beispiel des Dokuments:

```fuga finding=E-SAMMLUNG-05@3
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen i (range 3)] i))
```

Kann der Pool auf der CPU oder auf der GPU liegen, hält das Modell an (Kasten `pool-domains` in [[64-collections]]):

```fuga clean open=pool-domains
(let [q (pool Int :capacity 2)]
  (for-each [x (do (append (pool Int :capacity 2 :domain :cpu) [1 2]))
             y [1 2]]
    (+ x y)))
```

## Modell

```python
@rule('COLL-21')
def pool_beside(facts):
    for node in facts.notes.get('for-eachs', []):
        kinds = kinds_in(node, facts)
        with place(facts):
            if len(kinds) > 1 and any(shows_events(c, facts) for name, c in each_parts(node)[0]):
                yield Finding('E-SAMMLUNG-05', node.line, 'neben Events steht eine zweite Sammlung; ein for-each geht über Events allein')
            elif len(kinds) > 1 and {'pool', 'gpu-pool'} & set(known(node, kinds, facts)) and any(k in ('list', 'seq') for k in kinds):
                yield Finding('E-SAMMLUNG-05', node.line, 'neben einem Pool steht eine Liste oder Seq; :index oder (prev p.feld start) statt dessen')
```
