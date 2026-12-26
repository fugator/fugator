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

Der Satz gilt auch, wo erst der Typ sagt, dass es eine Liste ist. Bringt ein Aufruf eines `fn` sie, ist das Argument der Fehler ([[TYPE-32]]); im `defop` nennt die Signatur sie, und der Fehler steht im Körper:

```fuga finding=E-SAMMLUNG-05@3
(let [f (fn [ys] (for-each [p (pool Int :capacity 1 :domain :cpu) y ys] p))]
  (f
    [1]))
```

```fuga finding=E-SAMMLUNG-05@2
(defop f [(ys (List Int))] -> Int
  (count (for-each [p (pool Int :capacity 1 :domain :cpu) y ys] p)))
(f [1])
```

Ist der `for-each` auch ohne den Aufruf falsch, bleibt der Fehler an ihm:

```fuga finding=E-SAMMLUNG-05@2
(let [f (fn [ys]
          (for-each [p (pool Int :capacity 1 :domain :cpu) l [1] y ys] p))]
  (f
    [1]))
```

Ebenso neben Events:

```fuga finding=E-SAMMLUNG-05@4
(Pen stift)
(let [f (fn [ys] (for-each [e (port stift pen) y ys] y))]
  (f
    [1]))
```

Stehen neben Events ein Pool und eine Liste, ist es ein Fehler, nicht zwei:

```fuga finding=E-SAMMLUNG-05@2
(Pen stift)
(for-each [e (port stift pen) p (pool Int :capacity 1 :domain :cpu) y [1]] y)
```

## Modell

```python
@rule('COLL-21')
def pool_beside(facts):
    for node in facts.notes.get('for-eachs', []):
        kinds = kinds_in(node, facts)
        with place(facts):
            events = [shows_events(c, facts) for name, c in each_parts(node)[0]] if len(kinds) > 1 else []
            if any(events):
                yield Finding('E-SAMMLUNG-05', line_beside(node, events, lambda beside: len(beside) > 1 and any(beside), facts),
                              'neben Events steht eine zweite Sammlung; ein for-each geht über Events allein')
                continue
            if None in events:
                leave_open(facts, 'signatures', f'ob eine der Sammlungen des for-each in Zeile {node.line} Events sind')
            line = len(kinds) > 1 and line_beside(node, known(node, kinds, facts), pool_and_list, facts)
            if line:
                yield Finding('E-SAMMLUNG-05', line, 'neben einem Pool steht eine Liste oder Seq; :index oder (prev p.feld start) statt dessen')


def pool_and_list(kinds):
    return POOLS & {*kinds} and {'list', 'seq'} & {*kinds}
```
