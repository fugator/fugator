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

Ein Raster hat einen Typ, den der Prüfer nicht kennt. Steht eines als Wert neben einem anderen, sieht er nicht, ob beide denselben haben, und das Modell hält an wie bei den Elementen einer Liste ([[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(let [r (generate (rel 1.0) (fn [p] 1.0))
      m {"r" r "eins" 1.0}]
  1)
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
    no_function(parts[1], replace(node, items=(node,)), t, 'E-FUNKTION-02', 'hat eine Funktion als Wert')    # one as a key: E-TYP-02
    return map_of(*parts)


def eval_map(node, env, run):
    values = [no_events(evaluate(item, env, run), 'eine Map') for item in node.items]
    return map_value(list(zip(values[0::2], values[1::2])), node)


BRACKETS['{'] = (scan_map, eval_map)
TYPERS['{'] = type_map
```
