---
type: rule
id: RAND-08
title: "random ohne Lage im Delegate von generate"
status: decided
diagnostic: E-ZUFALL-01
decisions:
  - "[[ADR-0092]]"
---
# RAND-08 `random` ohne Lage im Delegate von `generate`

> Liest kein Salz eines `random` im Delegate von `generate` den ersten Parameter des Delegates, ist es `E-ZUFALL-01`.

Satz N51 ([[ADR-0092]]) im Wortlaut des Nachtrags vom 19.12.2026, 12:20 UTC; `:fragment` kommt mit `draw` im Paket „Zeichnen in 3D“ dazu. Aus E8 und E9: „Im Pixel-Delegate ist die Pixel-Position als Salz nötig.“ Ohne Salz gäbe jedes Texel dieselbe Zahl (P14):

```fuga finding=E-ZUFALL-01@1 size=2x1
(generate (rel 1.0) (fn [p] (random 1)))
```

Auch wenn ein `let` den Delegate bindet ([[67-rasters]]), und für `random2` und `random3`, die je Komponente `random` sind ([[RAND-01]]):

```fuga finding=E-ZUFALL-01@1 size=2x1
(let [g (fn [p] (random))] (generate (rel 1.0) g))
```

```fuga finding=E-ZUFALL-01@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (random2 1)] v.x)))
```

Liest das Salz den Parameter, auch über einen Namen, den ein `let` im Delegate an ihn bindet, ist es keiner:

```fuga clean value=2x1[0.6064758896827698;0.6306046843528748] size=2x1
(generate (rel 1.0) (fn [p] (let [i p.px.x] (random i))))
```

Wer ein ganzes Bild mit derselben Zahl will, rechnet sie außerhalb und fängt sie ein (P14):

```fuga clean value=2x1[0.8279865980148315;0.8279865980148315] size=2x1
(let [r (random 1)] (generate (rel 1.0) (fn [p] r)))
```

## Modell

```python
def reads_first(node, fn, facts, seen=()):
    """Does what stands here read the first parameter of the fn, also through a name that a let in the fn binds?"""
    for u in facts.uses:
        b = u.binding
        if b is None or not lies_in(u.path, node.path):
            continue
        if b.place == fn.path and b.index == 0:
            return True
        if b.place != fn.path and lies_in(b.place, fn.path) and (b.place, b.index) not in seen:
            owner = at_place(facts, b.place)
            if built_in(owner, facts) == 'let' and let_parts(owner) is not None and reads_first(
                    let_parts(owner)[1][b.index], fn, facts, seen + ((b.place, b.index),)):
                return True
    return False


@rule('RAND-08')
def random_without_place(facts):
    found = {}
    for g in facts.notes.get('generate', []):
        fn = delegate_fn(g.items[2], facts) if len(g.items) > 2 else None
        for node in calls_of(facts, lambda head: SITES.get(head) == 'random') if fn is not None else ():
            if lies_in(node.path, fn.path) and not any(reads_first(s, fn, facts) for s in node.items[1:]):
                found[node.path] = Finding('E-ZUFALL-01', node.line, f'{node.items[0].text} im Delegate von generate gibt jedem Texel dieselbe Zahl; ein Salz, das den ersten Parameter liest, etwa p.px.x')
    yield from found.values()
```
