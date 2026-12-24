---
type: rule
id: STATE-32
title: "Hinweis: `history` im Körper eines `every-when`"
status: decided
diagnostic: W-HINWEIS-22
decisions:
  - "[[ADR-0113]]"
---
# STATE-32 Hinweis: `history` im Körper eines `every-when`

> Steht `history` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.

Satz N32 zu P9 ([[ADR-0113]]), aus E14: „Lint: `history` oder `delay` im Körper auf einem äußeren Namen.“ Es merkt sich dort nur, was es in den Ticks sah, in denen der Körper lief:

```fuga finding=W-HINWEIS-22@2 value=[1|1],[2|1],[2|1],[4|2],[4|2]
(let [t (+ (prev t 0) 1)]
  (every-when (= 0 (mod t 2)) (history t :depth 2)))
```

Neben dem Namen gebunden, sieht es jeden Tick:

```fuga clean value=[1|1],[2|1],[2|1],[4|3],[4|3]
(let [t (+ (prev t 0) 1)
      h (history t :depth 2)]
  (every-when (= 0 (mod t 2)) h))
```

Ebenso im Körper eines `every`, und auch über einem Feld eines äußeren Namens:

```fuga finding=W-HINWEIS-22@2 value=[1|1],[1|1],[3|1]
(let [t (+ (prev t 0) 1)]
  (every 2 (history t :depth 2)))
```

```fuga finding=W-HINWEIS-22@3 value=[1.0|1.0]
(let [t (+ (prev t 0.0) 1.0)
      v (vec2 t 0.0)]
  (every 2 (history v.x :depth 2)))
```

Kein Hinweis an einem Namen, den der Körper selbst bindet, und in der Bedingung:

```fuga clean value=[2|2],[2|2],[6|2]
(let [t (+ (prev t 0) 1)]
  (every 2 (let [d (* 2 t)] (history d :depth 2))))
```

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when (= 9 (count (history t :depth 2))) t))
```

Von zwei `every-when` um das `history` zählt jedes, außerhalb dessen der Name gebunden ist; der Hinweis kommt einmal:

```fuga finding=W-HINWEIS-22@3 value=[1|1]
(let [t (+ (prev t 0) 1)]
  (every 2 (every 2
    (history t :depth 2))))
```

## Modell

```python
def seen_while_it_runs(facts, head):
    """W-HINWEIS-22 at each call of this operator in the body of an every-when on a name bound outside it."""
    bodies = [e for w in facts.notes.get('every-whens', []) for e in every_when_parts(w)[1]]
    for node, x in over(facts, head):
        use = next((u for u in facts.uses if u.path == x.path and u.binding is not None), None)
        if use and any(lies_in(node.path, b.path) and not lies_in(use.binding.place, b.path) for b in bodies):
            yield Finding('W-HINWEIS-22', node.line, f'{head} sieht {use.name} nur in den Ticks, in denen der Körper läuft; '
                                                     'binde es außen, neben dem Namen')


@rule('STATE-32')
def history_of_an_outer_name(facts):
    return seen_while_it_runs(facts, 'history')
```
