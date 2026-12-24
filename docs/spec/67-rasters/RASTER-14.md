---
type: rule
id: RASTER-14
title: "Zustand im Delegate von generate"
status: decided
diagnostic: E-LIFT-02
decisions:
  - "[[ADR-0058]]"
---
# RASTER-14 Zustand im Delegate von generate

> Zustand oder eine Wirkung im Delegate von `generate` ist `E-LIFT-02`, und weil der Delegate ein `fn` ist, kommt dessen Code dazu, `E-REIN-01` oder `E-REIN-02`.

Folgerung Z11 ([[ADR-0058]]): Zustand oder eine Wirkung im Delegate von `generate` ist `E-LIFT-02`, und der Delegate ist ein `fn`, also kommt dessen Code dazu ([[FN-02]]). Dass ein Körper, der zwei Stellen zugleich ist, beide Befunde bekommt, sagt [[PURE-56]] ([[ADR-0098]]). Beide stehen an der Zelle:

```fuga finding=E-LIFT-02@1,E-REIN-01@1 size=2x1
(generate (rel 1.0) (fn [p] (let [n (+ (prev n 0.0) 1.0)] n)))
```

Ein Zustand außerhalb des Delegate, den er nur liest, ist erlaubt ([[GPU-13]]):

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0] size=2x1
(let [z (+ (prev z 0.0) 1.0)]
  (generate (rel 1.0) (fn [p] z)))
```

Ruft der Delegate einen Operator mit Zustand auf, hat er Zustand durch ihn; beide Befunde stehen am Aufruf ([[FN-13]]):

```fuga finding=E-LIFT-02@2,E-REIN-01@2 size=2x1
(defop zaehler [] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(generate (rel 1.0) (fn [p] (zaehler)))
```

Ebenso, wenn der Operator selbst nur `(entered?)` liest und der Aufruf in einem eigenen Zweig des Delegate steht; das Bit dieses Zweigs ist Zustand ([[FN-12]]):

```fuga finding=E-LIFT-02@2,E-REIN-01@2
(defop f [(x Float)] -> Float (if (entered?) x 1.0))
(generate (vox 2 1 1) (fn [p] (if (< p.uvw.x 0.5) (f p.uvw.x) 1.0)))
```

Trägt der Delegate einen Namen, ist er derselbe, auch über einen zweiten Namen; beide Befunde stehen wieder an der Zelle:

```fuga finding=E-LIFT-02@1,E-REIN-01@1 size=2x1
(let [f (fn [p] (let [n (+ (prev n 0.0) 1.0)] n))]
  (generate (rel 1.0) f))
```

```fuga finding=E-LIFT-02@1,E-REIN-01@1 size=2x1
(let [f (fn [p] (let [n (+ (prev n 0.0) 1.0)] n))
      g f]
  (generate (rel 1.0) g))
```

Ist der Delegate der bloße Name eines Operators mit Zustand, stehen beide am Namen ([[FN-15]]):

```fuga finding=E-LIFT-02@2,E-REIN-01@2 size=2x1
(defop zaehler [(p t)] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(generate (rel 1.0) zaehler)
```

Ebenso, wenn der Name im Körper des Delegate steht:

```fuga finding=E-LIFT-02@2,E-REIN-01@2 size=2x1
(defop zaehler [] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(generate (rel 1.0) (fn [p] (let [g zaehler] (g))))
```

Eine Wirkung im Delegate meldet das Modell nicht als Zustand; es hält an ihr an wie an jeder Wirkung in einem `fn` (Kasten `effect-purity` in [[62-effects]]). Ein `send` dort ist schon `E-GPU-12` ([[GPU-36]]):

```pycon
>>> facts = gather(read('(generate (rel 1.0) (fn [p] (send 1 -> aus) 1.0))'))
>>> [(f.code, f.line) for f in RULES['GPU-36'](facts)], facts.undetermined
([('E-GPU-12', 1)], ['effect-purity: send in Zeile 1 steht, wo keine Wirkung stehen darf'])
```

## Modell

```python
@rule('RASTER-14')
def state_in_delegate(facts):
    """Where FN-02, FN-12 or FN-13 finds state in the fn that is the delegate of a generate, E-LIFT-02 stands too."""
    delegates = {behind_names(node.items[2], facts).path for node in facts.notes.get('generate', []) if len(node.items) > 2}
    only = replace(facts, notes={**facts.notes, 'fns': [(f, o) for f, o in facts.notes.get('fns', []) if f.path in delegates]})
    named = [use for use, defop in bare_operator_names(facts) if use.path in delegates and way_to_cell(defop, facts) is not None]
    for f in [*state_in_fn(only), *reading_call_in_branch_of_fn(only), *stateful_call_in_fn(only), *named]:
        yield Finding('E-LIFT-02', f.line, 'der Delegate von generate rechnet je Texel und hat keinen Zustand')
```
