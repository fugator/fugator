---
type: rule
id: COLL-20
title: "Ein for-each über zwei Pools auf der CPU ist ein Fehler"
status: decided
diagnostic: E-SAMMLUNG-04
decisions:
  - "[[ADR-0052]]"
---
# COLL-20 Ein `for-each` über zwei Pools auf der CPU ist ein Fehler

> Ein `for-each` über zwei Pools mit `:domain :cpu` ist `E-SAMMLUNG-04`.

N15 ([[ADR-0052]], Karte zu P3). Zwei Pools haben ihre Plätze unabhängig voneinander belegt; was zusammengehört, sagt keine Platznummer:

```fuga finding=E-SAMMLUNG-04@3
(let [ps (pool Int :capacity 2 :domain :cpu)
      qs (pool Int :capacity 2 :domain :cpu)]
  (for-each [p ps q qs] p))
```

Über einen Pool allein läuft der `for-each`:

```fuga clean value=<8|_>
(let [ps (append (pool Int :capacity 2 :domain :cpu) [4])]
  (for-each [p ps] (* p 2)))
```

Kann ein Pool dort auf der CPU oder auf der GPU liegen, hält das Modell an (Kasten `pool-domains` in [[64-collections]]):

```fuga clean open=pool-domains
(let [q (pool Int :capacity 2)]
  (for-each [x (do (append (pool Int :capacity 2 :domain :cpu) [1 2]))
             y (do (append (pool Int :capacity 2 :domain :cpu) [1 2]))]
    (+ x y)))
```

## Modell

```python
@rule('COLL-20')
def two_pools(facts):
    for node in facts.notes.get('for-eachs', []):
        kinds = kinds_in(node, facts)
        with place(facts):
            if len(kinds) > 1 and known(node, kinds, facts).count('pool') > 1:
                yield Finding('E-SAMMLUNG-04', node.line, 'ein for-each über zwei Pools mit :domain :cpu')
```
