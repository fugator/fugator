---
type: rule
id: SRC-29
title: "Der Typ eines Controls ohne :default"
status: proposed
decisions:
  - "[[ADR-0150]]"
---
# SRC-29 Der Typ eines Controls ohne `:default`

> Ein Control ohne `:default` hat den Typ, den ihm alle seine Leser zusammen geben; passen zwei nicht zusammen, ist es ein Typfehler.

Satz N17, die Antwort auf [[NR-134]] ([[ADR-0150]]). Steht kein `:default` da, nennt die Deklaration keinen Typ; dann bekommt ihn das Control wie ein Name aus seinen Gebräuchen ([[TYPE-02]]). Hier macht das `:init` ihn zu einem `Float`, und die `2` daneben ist auch einer ([[NUM-07]]):

```fuga clean value=240.0,240.0,240.0
(Control bpm)
(* (control bpm :init 120.0) 2)
```

Mit zählt auch, was ein Leser mit dem Wert tut. An einem Control mit `:default` ändert das nichts ([[SRC-25]]):

```fuga clean value=60.0,60.0,60.0
(Control bpm)
(* (control bpm :init 120) 0.5)
```

```fuga finding=E-TYP-09@2
(Control bpm :default 120)
(* (control bpm :init 120) 0.5)
```

Alle Leser geben ihn zusammen, auch `(port show c)` ([[PORT-26]]). Eine Zahl ohne Punkt an einem Leser ist ein `Float`, wo ein anderer einen verlangt:

```fuga clean value=[0.5|1.0],[0.5|1.0],[0.5|1.0]
(Control c)
[(port show c :init 0.5) (control c :init 1)]
```

```fuga clean value=1.0,1.0,1.0
(Control c)
(defisland a :tick 60 :in [(c Float :from show :init 0.5)] :out [(n Float :init 0.0)]
  (send c -> n))
(control c :init 1)
```

Nennt keiner etwas anderes, ist sie ein `Int` ([[NUM-08]]):

```fuga clean value=3,3,3
(Control c)
(+ (control c :init 1) (control c :init 2))
```

Passen zwei nicht zusammen, steht der Befund am zweiten, auch wo zwei Eingänge ihn verschieden nennen:

```fuga finding=E-TYP-09@3
(Control c)
(let [a (control c :init 0.5)
      b (control c :init true)]
  a)
```

```fuga finding=E-TYP-09@4
(Control c)
(defisland a :tick 60 :in [(c Float :from show :init 0.5)] :out [(n Float :init 0.0)]
  (send c -> n))
(defisland b :tick 60 :in [(c Bool :from show :init true)] :out [(m Bool :init false)]
  (send c -> m))
(if (port b m) (port a n) 9.0)
```

Was dem `:init` eines Lesers am Typ fehlt, darf ein anderer nennen; nennt es keiner, ist es `E-TYP-01`:

```fuga clean value=0,0,0
(Control c)
(let [a (control c :init [])
      b (control c :init [1])]
  (count a))
```

```fuga finding=E-TYP-01@2
(Control c)
(count (control c :init []))
```

Gibt ihm ein Leser ein Enum, braucht ein `match` darüber jeden Fall ([[MATCH-06]]):

```fuga clean value=1,1,1
(defenum Tor (Auf) (Zu))
(Control c)
(match (control c :init (Auf))
  ((Auf) 1)
  ((Zu) 2))
```

```fuga clean value=1 unfinished=3
(defenum Tor (Auf) (Zu))
(Control c)
(match (control c :init (Auf))
  ((Auf) 1))
```

Steht der Fader auf einem Wert dieses Typs, liest ihn jeder Leser; auf einem anderen hält das Modell an, wie an einem Control mit `:default` ([[PORT-17]]):

```fuga clean value=0.5,0.75,0.75
(Control c)
(control c :init 0.5)
;; @ 1 c 0.75
```

```fuga clean open=signatures
(Control c)
(control c :init 0.5)
;; @ 1 c true
```

Auch ein Swap vergleicht diesen Typ: Hat `show` schon etwas gesendet und geben die Leser der neuen Fassung dem Control einen anderen, hält das Modell am Kasten `shapes` an ([[69-swap]]).

```pycon
>>> def swapped(old, new):
...     s = begin(read(old), {}, text=old + '\n;; @ 1 c 5')
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(new), False)
...     return [show_value(v) for _ in range(4) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main']
>>> swapped('(Control c)\n(control c :init 1)', '(Control c)\n(control c :init 3)')
['5', '5']
>>> swapped('(Control c)\n(control c :init 1)', '(Control c)\n(control c :init 3.0)')
Traceback (most recent call last):
Unspecified: shapes: eine Nachricht an c hat den Typ Int, der Port in der neuen Fassung einen anderen
```

Liest niemand das Control, hat es keinen Typ, und jeder Wert darf dort stehen:

```fuga clean value=1,1
(Control c)
1
;; @ 1 c :blau
```

## Modell

Ein Leser ohne `:init` ist hier `E-PORT-02` ([[PORT-30]], [[PORT-07]]), und dass dann nichts den Typ festlegt, ist kein zweiter Befund ([[TYPE-36]]):

```fuga finding=E-PORT-02@2
(Control c)
(+ (control c) 0.5)
```

```fuga finding=E-PORT-02@2
(Control c)
(let [a (control c)]
  (pair a a))
```

```fuga finding=E-PORT-02@2
(Control c)
(pair 1 (port show c))
```

Einen Port, dessen Typ eine Funktion ist, kennt das Modell nicht ([[PORT-17]]), auch wo nur ein Leser das sagt:

```fuga clean open=signatures
(Control c)
(let [f (control c :init (fn [x] (+ x 1)))]
  (f 1))
```

```python
def function_at_control(t):
    """A port whose type is a function the model does not know (PORT-17), also where only a reader says so."""
    for node in t.facts.notes.get('controls', []):
        if has_function(declared_type(node, t)):
            leave_open(t.facts, 'signatures', f'das Control in Zeile {node.line} hat einen Funktionstyp')


AT_LAST.append(function_at_control)


def no_second_finding(t):
    """Where a reader begins with nothing, what hangs on the type of the Control has no finding of its own (TYPE-36)."""
    names, declared = {name for name, line in unstarted_controls(t.facts)}, [entry.node.path for entry, line, reads in unstarted(t.facts)]
    for node in t.facts.notes.get('controls', []):
        if option(read_parts(node, 1)[1], ':default') is None and (node.items[1].text in names or node.path in declared):
            t.at_end.append(lambda typ=declared_type(node, t): t.give_up(typ))


DEFINE.append(no_second_finding)


@functools.lru_cache(maxsize=32)
def control_types(trees):
    """For the run: the type of each Control, by the place of its declaration; none where nobody reads a Control without
    a :default."""
    types = typing(gather(trees)).facts.notes.get('control-types', {})
    return {path: show_type(typ) for path, typ in types.items() if not open_vars(typ)}


TYPED.append(control_types)
```
