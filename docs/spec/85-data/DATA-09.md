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

```fuga clean value=0
(defop groesse [(m (Map String Int))] -> Int (count (entries m)))
(groesse {})
```

Ein Wert, der eine Funktion ist, ist hier derselbe Fehler wie ein solches Element einer Liste ([[FN-27]]):

```fuga finding=E-FUNKTION-02@1
(let [m {"a" (fn [x] (+ x 1))}] 1)
```

In einer Deklaration wie `(Preset calm {wobble 0.0})` ist es dieselbe Klammer, aber nicht dieselbe Bedeutung; was sie dort heißt, sagt die Deklaration (P8), und die kennt das Modell nicht ([[REC-15]]).

Steht eine Map in einem `let`, wird sie wie eine Liste nur neu gebaut, wenn sich ihre Eingänge ändern ([[INCR-07]], Z4).

## Modell

```python
def scan_map(node, scope, owner, facts):
    if len(node.items) % 2:
        facts.malformed.append((node.line, '{…} hat zu einem Schlüssel keinen Wert'))    # DATA-10
        return
    facts.note('maps', node)
    for item in node.items:
        scan(item, scope, owner, facts)


def type_map(node, t):
    if not any(n is node for n in t.facts.notes.get('maps', [])):
        return ANY                                        # E-FORM-03 (DATA-10)
    parts = []
    for items, what in ((node.items[0::2], 'ein Schlüssel der Map'), (node.items[1::2], 'ein Wert der Map')):
        one = t.var(node.line)
        t.unknown_beside(items, node.line, what)
        for item in items:
            t.expect(one, type_of(item, t), item.line, what)
        parts.append(one)
    key(parts[0], node, t)
    return no_function(map_of(*parts), node, t, 'E-FUNKTION-02', 'hat eine Funktion als Wert')


def eval_map(node, env, run):
    values = [no_events(evaluate(item, env, run), 'eine Map') for item in node.items]
    return MapValue(tuple(dict(zip(values[0::2], values[1::2])).items()))    # a dict keeps the first place and the last value (DATA-11)


BRACKETS['{'] = (scan_map, eval_map)
TYPERS['{'] = type_map
```
