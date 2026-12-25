---
type: rule
id: COLL-33
title: "Was filter und iterate ergeben"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# COLL-33 Was `filter` und `iterate` ergeben

> `filter` ergibt die Elemente, für die sein Delegate wahr ist, in ihrer Reihenfolge, und `iterate` ergibt dasselbe wie ein `fold` über `(range n)`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 5). Davor stand hier der zweite Satz von Z12 ([[ADR-0052]]), ein Satz über das Modell: „Im Modell sind `filter` und `iterate` über `fold` geschrieben, `iterate` als `fold` über `(range n)`.“ Seine Quelle ist E2 in `korpus/befunde.md`: „`filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.“ So rechnet das Modell beides weiter (`folded` unten); was eine Engine tut, sagt nur der Satz oben. Über einen Pool leert `filter` Plätze, ohne zu verschieben ([[COLL-36]]), über eine `Seq` ergibt es eine `Seq` ([[COLL-09]]), und über einen Pool auf der GPU geht es, wo `fold` nur auf der CPU läuft ([[COLL-38]], [[GPU-34]]).

`filter` behält die Reihenfolge:

```fuga clean value=[3|2]
(filter [3 1 2] (fn [x] (< 1 x)))
```

```fuga clean value=8
(iterate 1 3 (fn [s i] (* s 2)))
```

Ein `filter` und ein `fold`, der behält, was die Bedingung erfüllt, ergeben über eine Liste dasselbe (die Beispiele kamen von [[COLL-31]], das mit [[ADR-0080]] wegfiel):

```fuga clean value=[2|3]
(filter [1 2 3] (fn [x] (< 1 x)))
```

```fuga clean value=[2|3]
(fold (list Int) [1 2 3] (fn [a x] (if (< 1 x) (append a [x]) a)))
```

## Modell

Über einen Pool leert `filter` die Plätze, deren Element die Bedingung nicht erfüllt, und lässt die anderen, wo sie sind, mit ihrer Generation ([[COLL-36]]).

```python
@form('filter')
def eval_filter(node, env, run):
    xs, keep = [evaluate(a, env, run) for a in call_parts(node)[0]]

    def step(kept, m):
        return kept + [m] if call(keep, [m[1]], run, node) else kept
    kept = folded([], members(xs, node), step)
    if isinstance(xs, Pool):
        places = [i for i, v in kept]
        return type(xs)(tuple(v if i in places else EMPTY for i, v in enumerate(xs.places)), xs.fills,
                        tuple(i for i in xs.filled if i in places), xs.ring, xs.gpu)
    values = [v for i, v in kept]
    return events_at(type(xs), values, [xs.at[i] for i, v in kept]) if isinstance(xs, Events) else type(xs)(values)


@form('iterate')
def eval_iterate(node, env, run):
    start, n, f = [evaluate(a, env, run) for a in call_parts(node)[0]]
    return folded(start, range(steps(node, n, env, run)), lambda s, i: call(f, [s, i], run, node))
```
