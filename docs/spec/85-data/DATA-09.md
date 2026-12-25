---
type: rule
id: DATA-09
title: "Die Map in geschweiften Klammern"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-09 Die Map in geschweiften Klammern

> In einem Ausdruck ist `{k v …}` die Map, die zu jedem Schlüssel `k` den Wert `v` dahinter hält.

Satz N30 zu P8 ([[ADR-0112]]): Schlüssel und Wert stehen abwechselnd, beide sind Ausdrücke.

```fuga clean value=2
(or-else (get {"a" 1 "b" 2} "b") 0)
```

```fuga clean value=9
(let [n 3] (or-else (get {n (* n n)} 3) 0))
```

Wie das Modell eine Map zeigt:

```pycon
>>> show_value(run_program(read('{"a" 1 "b" 2}'), 1)[0])
'{"a" 1 "b" 2}'
```

Die Schlüssel haben einen Typ und die Werte haben einen, wie die Elemente einer Liste ([[COLL-05]]); eine Zahl ohne Punkt neben einer `Float` ist eine `Float` ([[NUM-08]]):

```fuga clean value=1.0
(or-else (get {"a" 1 "b" 2.0} "a") 0.0)
```

```fuga finding=E-TYP-09@1
(let [m {"a" 1 "b" true}] 1)
```

Eine leere Map braucht wie `[]` eine Stelle, die ihren Typ festlegt ([[TYPE-13]]):

```fuga finding=E-TYP-01@1
(let [m {}] 1)
```

Der Befund steht an der leeren Map, nicht am Aufruf, der sie nimmt ([[TYPE-29]]):

```fuga finding=E-TYP-01@2
(let [m
      {}]
  (count (keys m)))
```

```fuga clean value=0
(defop groesse [(m (Map String Int))] -> Int (count (entries m)))
(groesse {})
```

Eine Zelle, die leer beginnt, hat keine solche Stelle, und für eine Map gibt es nichts, was `(list Int)` für eine Liste ist ([[COLL-05]]):

```fuga finding=E-TYP-01@1
(let [m (put (prev m {}) "a" 1)] m)
```

Ein `defop`, dessen Signatur den Typ nennt, gibt sie ihr:

```fuga clean value=1,2
(defop leer [] -> (Map String Int) {})
(let [m (put (prev m (leer)) "a" (+ 1 (or-else (get (prev m (leer)) "a") 0)))]
  (or-else (get m "a") 0))
```

Ein Wert, der eine Funktion ist, ist hier derselbe Fehler wie ein solches Element einer Liste ([[FN-27]]):

```fuga finding=E-FUNKTION-02@1
(let [m {"a" (fn [x] (+ x 1))}] 1)
```

Als Schlüssel ist eine Funktion `E-TYP-02`, wie jeder Wert, dessen Typ kein Schlüssel ist ([[DATA-08]]):

```fuga finding=E-TYP-02@1
(let [m {(fn [x] (+ x 1)) "a"}] 1)
```

Ein Raster aus `Float` und ein `Float` haben zwei Typen; steht eines als Wert neben dem anderen, ist der spätere falsch wie bei den Elementen einer Liste ([[TYPE-27]]):

```fuga finding=E-TYP-09@2 size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))
      m {"r" r "eins" 1.0}]
  1)
```

In einer Deklaration wie `(Preset calm {wobble 0.0})` ist es dieselbe Klammer, aber nicht dieselbe Bedeutung; was sie dort heißt, sagt die Deklaration (P8), und die kennt das Modell nicht ([[REC-15]]).

Steht eine Map in einem `let`, wird sie wie eine Liste nur neu gebaut, wenn sich ihre Eingänge ändern ([[INCR-07]], Z4). Ändert sich einer in jedem Tick, gibt es denselben Hinweis wie bei einer Liste ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@1 value=0.0,0.01666666753590107
(let [m {"zeit" (seconds now)}] (or-else (get m "zeit") 9.0))
```

## Modell

```python
def scan_map(node, scope, owner, facts):
    if len(node.items) % 2:
        facts.malformed.append((node.line, '{…} hat zu einem Schlüssel keinen Wert'))    # DATA-10
        return apart(node, node.items, scope, owner, facts)
    facts.note('maps', node)
    for item in node.items:
        scan(item, scope, owner, facts)


def type_map(node, t):
    parts = []
    for items, what in ((node.items[0::2], 'ein Schlüssel der Map'), (node.items[1::2], 'ein Wert der Map')):
        one = t.var(node.line, left=None if items else 'empty')
        types = [type_of(item, t) for item in items]
        for got, whole, item in zip(types, as_one(types), items):
            fits = t.expect(one, whole, item, what)
            if fits and what == 'ein Wert der Map':
                no_function(got, item, t, 'E-FUNKTION-02', one)    # one as a key: E-TYP-02
        parts.append(one)
    key(parts[0], node, t)
    return map_of(*parts)


def eval_map(node, env, run):
    values = [no_events(evaluate(item, env, run), 'eine Map') for item in node.items]
    return map_value(list(zip(values[0::2], values[1::2])))


BRACKETS['{'] = (scan_map, eval_map)
TYPERS['{'] = type_map
```
