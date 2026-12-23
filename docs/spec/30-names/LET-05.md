---
type: rule
id: LET-05
title: "Wert"
status: decided
decisions:
  - "[[ADR-0003]]"
source: "kern 2 Nr. 12 (K4)"
---
# LET-05 Wert

> Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`.

```fuga clean value=6
(let [a 2
      b (* a 3)]
  b)
```

## Modell

Eine Bindung, die niemand brauchen muss, wartet, bis jemand ihren Namen liest ([[INCR-01]]); welche das sind, gibt der Prüfer dem Lauf mit den Typen mit (`waiting` in [[71-incremental]]). Liest jemand den Namen, rechnet sie dort, wo sie steht, einmal im Tick. Eine Bindung an `_`, die wartet, liest niemand; sie rechnet nie ([[LET-16]]).

```python
WAITS = 'waits'           # the run's types name each binding that waits until someone needs it (INCR-01)
WAITED = []               # functions(run), told that a binding begins to wait in this run (chapter 71)


class Waiting:
    """A binding no one has needed in this tick yet: computed where it stands, once, when someone needs it."""
    def __init__(self, expression, env, run, cell):
        self.expression, self.env, self.run, self.cell = expression, env, run, cell
        self.done, self.value = False, None

    def needed(self):
        if not self.done:
            self.value, self.done = tried(evaluate, self.expression, self.env, self.run), True
            kept_in(self.cell, self.value, self.run)
        return self.value


def needed(value, node, called, run):
    return value.needed() if isinstance(value, Waiting) else value


MEANINGS.append(needed)


@form('let')
def eval_let(node, env, run):
    names, exprs, body = let_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    for n in names:
        if not is_blank(n):                               # _ binds nothing (LET-09)
            inner.places[n.text] = node.path              # prev may look at any name of this let
    for n, e in zip(names, exprs):
        if run.types.get((WAITS, written(e.path))):
            for note in WAITED:
                note(run)
            if not is_blank(n):
                inner.values[n.text] = Waiting(e, Env(dict(inner.values), inner.places), run, (node.path, n.text))
            continue
        value = tried(evaluate, e, inner, run)            # a name without a value disturbs nothing until someone needs it (FAIL-08)
        if not is_blank(n):
            inner.values[n.text] = value
            kept_in((node.path, n.text), value, run)
    return evaluate_body(body, inner, run)


OWN_NEEDS.append('let')
```
