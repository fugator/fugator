---
type: rule
id: STEP-22
title: "Ein Name hält"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-22 Ein Name hält

> In einem `let` nach STEP-05 rechnet der Ablauf eine Bindung nach der anderen, jede, wenn er an ihr ankommt, und der Name behält diesen Wert.

S22 des Pakets ([[ADR-0134]], Karte 3), dort „nach S5“. Die Wand bekommt die Farbe vom Regler, drei Bilder später der Boden dieselbe, obwohl jemand den Regler bewegt hat; `n` steht für den Regler:

```fuga clean effects=0->wand,-,-,0->boden,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [farbe n]
      (send farbe -> wand)
      (wait 0.05)
      (send farbe -> boden))))
```

An `b` kommt er hier erst nach dem Warten an:

```fuga clean effects=-,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [a (wait-for (= n 3) :timeout 1.0)
          b n]
      (send b -> p))))
```

Der Name gilt in seinem `let`, auch in einem `stay`, und verdeckt einen gleichen von außen; eine Bindung sieht die vor ihr:

```fuga clean effects=5->p,5->p,-,6->p,5->p
(let [x 5]
  (sequence
    (stay (send x -> p) :for 0.03)
    (let [_ (wait 0.0) x (+ x 1)] (send x -> p) (wait 0.0))
    (send x -> p)))
```

Ein `prev` auf den Namen liest in dem Tick, in dem er an der Bindung ankommt, den Startwert, danach den Wert, den der Name hält:

```fuga clean effects=9->p,0->p,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [x n]
      (stay (send (prev x 9) -> p) :for 0.05))))
```

Ein `prev` auf den Namen liest seine Zelle wie sonst ([[PREV-02]]), auch wo ein Muster ihn bindet und außerhalb ein anderes `x` steht; im ersten Tick steht darin noch nichts:

```fuga clean value=5,55,55
(let [x 9]
  (sequence (match (Some 5) ((Some x) (stay (+ x (* 10 (prev x 0))))) ((None) (stay 0)))))
```

## Modell

```python
def go_let(node, ago, env, run):
    names, exprs, body = let_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    for n in names:
        if not is_blank(n):
            inner.places[n.text] = node.path              # a prev on the name reads its cell (PREV-02)
    for n, e in zip(names, exprs):
        cell = (node.path, n.text)
        if ago is None and not still_in(e, run):
            if is_blank(n):
                continue
            if cell in run.cells:
                still_held(cell, inner, run)
                continue
            value = tried(evaluate, e, inner, run)        # STEP-35
        else:
            end = go(e, ago, inner, run)
            if isinstance(end, Stands):
                return end
            ago, value = end.ago, end.answer
        if not is_blank(n):
            hold(cell, value, inner, run)
    return through(body, ago, inner, run)


def hold(cell, value, env, run):
    """The name keeps this value."""
    env.values[cell[1]] = kept_in(cell, no_events(value, f'ein Ablauf hält {cell[1]}'), run)


def still_held(cell, env, run):
    """The name goes on giving what it keeps, also where a prev looks back at it (STEP-60)."""
    env.values[cell[1]], run.fresh[cell] = from_cell(run.cells[cell]), run.cells[cell]
```
