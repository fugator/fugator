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

Liest der Delegate den Parameter anderswo, das Salz aber nicht, ist es einer, auch wenn das Salz einen Namen liest, den ein `let` im Delegate oder außerhalb bindet:

```fuga finding=E-ZUFALL-01@1 size=2x1
(generate (rel 1.0) (fn [p] (+ p.uv.x (random 1))))
```

```fuga finding=E-ZUFALL-01@1 size=2x1
(generate (rel 1.0) (fn [p] (let [i 1] (random i))))
```

```fuga finding=E-ZUFALL-01@1 size=2x1
(let [a (+ (prev a 0) 1)] (generate (rel 1.0) (fn [p] (random a))))
```

Liest das Salz einen Namen, den im Delegate etwas anderes als ein `let` bindet, etwa den Parameter eines `fn` darin, liest es, was der Aufruf ihm gibt; dem folgt das Modell nicht und hält an (Kasten `salt-reads`). Hier gibt [[FN-20]] dazu seinen Hinweis:

> [!missing] salt-reads
> Ob das Salz eines `random` im Delegate von `generate` dessen ersten Parameter liest, wenn es einen Namen liest, den im Delegate etwas anderes als ein `let` bindet, etwa den Parameter eines `fn` oder das Element eines `for-each`. Das Modell folgt keinem Aufruf und keinem Element und hält dort an.

```fuga finding=W-HINWEIS-03@1 open=salt-reads size=2x1
(generate (rel 1.0) (fn [p] (let [g (fn [j] (random j))] (g p.px.x))))
```

Ebenso über einen Namen, den ein `let` daran bindet, und neben einem Salz, das den Parameter nicht liest:

```fuga finding=W-HINWEIS-03@1 open=salt-reads size=2x1
(generate (rel 1.0) (fn [p] (let [g (fn [j] (let [i j] (random i)))] (g p.px.x))))
```

```fuga finding=W-HINWEIS-03@1 open=salt-reads size=2x1
(generate (rel 1.0) (fn [p] (let [g (fn [j] (random j 1))] (g p.px.x))))
```

Wer ein ganzes Bild mit derselben Zahl will, rechnet sie außerhalb und fängt sie ein (P14):

```fuga clean value=2x1[0.8279865980148315;0.8279865980148315] size=2x1
(let [r (random 1)] (generate (rel 1.0) (fn [p] r)))
```

Wo ein Loch steht, kann der erste Parameter noch hinein; das ist kein Fehler ([[TYPE-07]]):

```fuga clean value=_ size=3x1 unfinished=1
(generate (rel 1.0) (fn [p] (random _)))
```

```fuga clean value=_ size=3x1 unfinished=1
(generate (rel 1.0) (fn [p] (let [i _] (random i))))
```

## Modell

```python
def reads_first(node, fn, facts, seen=()):
    """Does what stands here read the first parameter of the fn, also through a name that a let in the fn binds? None
    where it reads a name that something else in the fn binds: the model follows no call and no element. What a hole
    will read, nobody knows yet: it is no fault (TYPE-07)."""
    if any(lies_in(hole.path, node.path) for hole in facts.notes.get('holes', [])):
        return True
    unknown = False
    for u in facts.uses:
        b = u.binding
        if b is None or not lies_in(u.path, node.path):
            continue
        if b.place == fn.path and b.index == 0:
            return True
        if b.place != fn.path and lies_in(b.place, fn.path) and (b.place, b.index) not in seen:
            owner = at_place(facts, b.place)
            parts = let_parts(owner) if built_in(owner, facts) == 'let' else None
            if parts is None:
                unknown = True
                continue
            found = reads_first(parts[1][b.index], fn, facts, seen + ((b.place, b.index),))
            if found:
                return True
            unknown = unknown or found is None
    return None if unknown else False


@rule('RAND-08')
def random_without_place(facts):
    found = {}
    for g in facts.notes.get('generate', []):
        fn = delegate_fn(g.items[2], facts) if len(g.items) > 2 else None
        for node in calls_of(facts, lambda head: SITES.get(head) == 'random') if fn is not None else ():
            if not lies_in(node.path, fn.path):
                continue
            reads = [reads_first(s, fn, facts) for s in node.items[1:]]
            if None in reads and True not in reads:
                leave_open(facts, 'salt-reads', f'ob das Salz in Zeile {node.line} den ersten Parameter liest')
            elif True not in reads:
                found[node.path] = Finding('E-ZUFALL-01', node.line, f'{node.items[0].text} im Delegate von generate gibt jedem Texel dieselbe Zahl; ein Salz, das den ersten Parameter liest, etwa p.px.x')
    yield from found.values()
```
