---
type: rule
id: LIB-63
title: "Mit wie vielen Argumenten der bloße Name eines Operators ruft"
status: decided
decisions:
  - "[[ADR-0176]]"
---
# LIB-63 Mit wie vielen Argumenten der bloße Name eines Operators ruft

> Nimmt ein Operator der Bibliothek verschieden viele Argumente, hat der `fn`, für den sein bloßer Name steht, so viele Parameter, wie sein Ort verlangt.

Satz aus [[ADR-0176]], so wie er bis dahin als Auslegung von `nf-abschluss.md` Abschnitt 3 Punkt 10 stand. Punkt 10 sagt, woher die Typen eines `fn` kommen: „er folgt aus dem Ort, bei einem gebundenen `fn` aus seinem Gebrauch im selben `let`“, und ein benannter Operator passt, wenn „seine positionellen Parameter passen“ ([[FN-31]]). Bei `+`, das zwei oder mehr Argumente nimmt ([[LIB-03]]), folgt aus dem Ort auch, wie viele es sind. Der Delegate von `fold` hat zwei Parameter, der von `sort-by` einen; mit einem Argument kehrt `-` das Vorzeichen um ([[LIB-07]]), und die Liste steht vom größten zum kleinsten:

```fuga clean value=3
(fold 0 [1 2] +)
```

```fuga clean value=[3|2|-1]
(sort-by [3 -1 2] -)
```

An einem Funktionsparameter sagt es dessen Typ, an einem Namen sein Gebrauch, auch unter einem zweiten Namen:

```fuga clean value=6.0
(defop drei [(f (Fn [Float Float Float] Float))] -> Float (f 1.0 2.0 3.0))
(drei *)
```

```fuga clean value=6
(let [f +]
  (f 1 2 3))
```

```fuga clean value=-5,-5
(let [f - g f]
  (g 5))
```

```fuga clean value=45
(let [f +]
  (f 1 2 3 4 5 6 7 8 9))
```

Verlangt der Ort eine Zahl, die der Operator nicht nimmt, hat der `fn` die kleinste, die er nimmt, und passt dort nicht ([[FN-31]]). An einem Aufruf ist es der Fehler, den jeder Aufruf eines `fn` mit falsch vielen Argumenten hat ([[FN-03]]):

```fuga finding=E-TYP-09@1
(sort-by [3 -1 2] *)
```

```fuga finding=E-AUFRUF-01@2
(let [f +]
  (f 1))
```

Ein `fn` hat eine Gestalt ([[FN-10]]). Verlangen zwei Gebräuche verschieden viele, bekommt der spätere `E-TYP-10` ([[TYPE-22]]), auch wo den ersten ein Operator mit dem Namen als Delegate stellt oder beide unter einem zweiten Namen stehen:

```fuga finding=E-TYP-10@3
(let [f +]
  (+ (f 1 2)
     (f 1 2 3)))
```

```fuga finding=E-TYP-10@3
(let [f +]
  (+ (fold 0 [1 2] f)
     (f 1 2 3)))
```

```fuga finding=E-TYP-10@3
(let [f - g f]
  (+ (g 1 2 3)
     (g 1 2)))
```

Das gilt auch, wo ein Ausdruck seinen Typ allein sagt: im `:default` und im `:range` eines Controls ([[SRC-25]]), im Startwert eines `prev` ([[PREV-08]]) und im `Key` eines `Track` ([[LINE-07]]). Der Name ist der des `let` darin, und was der falsche Gebrauch offen lässt, ist kein zweiter Fehler:

```fuga finding=E-TYP-10@4
(Control c :default
  (let [f +]
    (+ (f 1.0 2.0)
       (f 1.0 2.0 3.0))))
(control c)
```

```fuga finding=E-TYP-10@3
(let [n (+ 1 (prev n (let [f +]
                       (+ (f 1 2)
                          (f 1 2 3)))))]
  n)
```

```fuga finding=E-TYP-10@5
(Timeline s
  (Marker m 0:01)
  (Track t
    (Key 0:00 (let [f +] (+ (f 1.0 2.0)
                            (f 1.0 2.0 3.0))))
    (Key 0:01 2.0)))
(track s.t (seconds 0.0))
```

Ein Gebrauch, der keine Funktion verlangt, bekommt auch dort `E-TYP-09`:

```fuga finding=E-TYP-09@3
(Control c :default
  (let [f +]
    (+ f
       (f 1.0 2.0 3.0))))
(control c)
```

Verlangt nichts eine Zahl, bleibt sie ohne Folge:

```fuga clean value=1
(let [f +] 1)
```

## Modell

```python
def numbers_wanted(trees, names):
    """How many arguments the places of each of these names want of a function that stands there: as many as the type has
    that the place expects of a hole there (HOLE-02), and that each use of a name a let binds to it has; more than one
    number where its uses do not fit together."""
    if not names:
        return {}
    facts = gather(in_places(trees, {node.path: Atom('_', node.line, node.path) for node in names}))
    facts.notes = notes_copy(typing(facts).facts.notes['untyped']) | {'expected': {}}
    t = typing(facts)
    out = {}
    for path in (node.path for node in names):
        uses = {u.path for u in uses_through(path, facts)}
        types = [facts.notes['expected'].get(path, ANY)] + [want for wants in (t.met, *t.wanted.values()) for want, node in wants if node.path in uses]
        out[path] = {len(typ.args) - 1 for typ in map(resolved, types) if isinstance(typ, Con) and typ.name == 'Fn'}
    return out
```
