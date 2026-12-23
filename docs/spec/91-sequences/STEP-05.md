---
type: rule
id: STEP-05
title: "Schritt für Schritt"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-05 Schritt für Schritt

> Steht in einem `let`, `do`, `if`, `when` oder `match` ein Schritt desselben Ablaufs, der warten kann, geht der Ablauf darin Schritt für Schritt und wählt einen Zweig einmal, wenn er ankommt.

S5 des Pakets ([[ADR-0134]], P6). In Tick 0 ist `n` kleiner als 1, und der Ablauf nimmt den ersten Zweig. In Tick 3 ist `n` 3, er bleibt aber in ihm:

```fuga clean effects=-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< n 1)
      (do (wait 0.05) (send 1 -> p))
      (do (send 2 -> p) (wait 0.05)))))
```

```fuga clean effects=2->p,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (> n 1)
      (do (wait 0.05) (send 1 -> p))
      (do (send 2 -> p) (wait 0.05)))
    (send 3 -> p)))
```

Ist die Bedingung eines `when` falsch, geht er dahinter weiter:

```fuga clean effects=-,-,-,1->p;3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (when (< n 1) (wait 0.05) ) (when (= n 3) (send 1 -> p)) (send 3 -> p)))
```

```fuga clean effects=3->p,-,-
(let [n (+ (prev n -1) 1)]
  (sequence (when (> n 1) (wait 0.05)) (send 3 -> p)))
```

Ein Muster bindet seine Namen einmal, bei der Ankunft; sie halten wie die Namen eines `let` ([[STEP-22]]):

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (if (< n 1) (Some n) (None))
      ((Some y) (do (wait 0.05) (send y -> p)))
      ((None) (send 9 -> p)))))
```

```fuga clean effects=9->p,-,-,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (if (> n 1) (Some n) (None))
      ((Some y) (do (wait 0.05) (send y -> p)))
      ((None) (send 9 -> p)))))
```

Ein Warteschritt in der Bedingung zählt ebenso als Schritt, der warten kann; mit seiner Antwort wählt der Ablauf ([[STEP-13]]). Eine Kette aus `|>`, die in einem `do` endet, ist dieses `do` ([[REWRITE-02]]):

```fuga clean effects=-,-,-,2->p,-
(sequence (|> (wait 0.05) (do (send 2 -> p))))
```

Was in keinem Zweig warten kann, ist eine Handlung ([[STEP-06]]).

Fehlt dem `match` ein Zweig, ist es unfertig wie sonst auch ([[MATCH-06]]):

```fuga clean value=() unfinished=1
(sequence (match (Some 1) ((Some x) (wait 1.0))))
```

## Modell

```python
def go_if(node, ago, env, run):
    """An if, and a when, whose second way has no steps."""
    condition, *branches = node.items[1:]
    if ago is None and not still_in(condition, run):
        return through([b for b in branches if still_in(b, run)], None, env, run)
    end = go(condition, ago, env, run)
    if isinstance(end, Stands):
        return end
    return through(branches[:1] if end.answer else branches[1:], end.ago, env, run)


def go_do(node, ago, env, run):
    if head_of(node) == '|>':                            # a chain that ends in a do (REWRITE-02)
        node = chained(node, env)
    return through(node.items[1:], ago, env, run)


def go_match(node, ago, env, run):
    value, branches = match_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    if ago is None and not still_in(value, run):
        k = next(k for k in range(len(branches)) if still_in(node.items[2:][k], run))
        got = [run.cells[(branch_place(node, k), n.text)] for n in pattern_names(branches[k][0])]
    else:
        end = go(value, ago, env, run)
        if isinstance(end, Stands):
            return end
        fitting = [(k, got) for k, (pattern, e) in enumerate(branches) if (got := matched(pattern, end.answer)) is not None]
        if not fitting:                                   # the branch is still missing (MATCH-07): it comes to the value again
            run.fresh[(value.path, BEFORE)] = True
            return Stands(NoValue('_', True))
        (k, got), ago = fitting[0], end.ago
    pattern, e = branches[k]
    for n, v in zip(pattern_names(pattern), got):
        inner.places[n.text] = branch_place(node, k)
        hold((branch_place(node, k), n.text), v, inner, run)
    return through([e], ago, inner, run)
```
