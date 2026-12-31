---
type: rule
id: SRC-25
title: "Der Typ eines Controls"
status: proposed
decisions:
  - "[[ADR-0123]]"
---
# SRC-25 Der Typ eines Controls

> Ein Control hat den Typ seines `:default`; was ein Leser damit tut, ändert ihn nicht.

Die Antwort auf [[NR-137]] ([[ADR-0123]]). Gelesen wird der Typ des Ports ([[PORT-17]]), also ist `(control bpm)` hier ein `Float`, und die `2` daneben auch ([[NUM-07]], [[NUM-08]]):

```fuga clean value=240.0,240.0,240.0
(Control bpm :default 120.0)
(* (control bpm) 2)
```

Mit `:default 120` ist `bpm` ein `Int`, auch wenn ein Leser einen `Float` braucht; so ändert keine ferne Zeile, was der Fader sendet:

```fuga finding=E-TYP-09@2
(Control bpm :default 120)
(* (control bpm) 0.5)
```

Die Grenzen von `:range` gehören zur Deklaration und haben den Typ des `:default` ([[SRC-10]]); mit Punkt machen sie auch ihn zu einem `Float`:

```fuga clean value=60.0,60.0,60.0
(Control bpm :default 120 :range [60.0 180.0])
(* (control bpm) 0.5)
```

Jeder Leser liest diesen Typ, auch mit `(port show c)` ([[PORT-26]]) und über einen Namen; ein Eingang mit `:from show` nennt ihn ([[PORT-42]]):

```fuga clean value=240.0,240.0,240.0
(Control bpm :default 120.0)
(* (port show bpm) 2)
```

```fuga clean value=240.0,240.0,240.0
(Control bpm :default 120.0)
(let [b (control bpm)]
  (* b 2))
```

```fuga clean value=0.0,240.0,240.0
(Control bpm :default 120.0)
(defisland a :tick 60 :in [(bpm Float :from show)] :out [(n Float :init 0.0)]
  (send (* bpm 2) -> n))
(port a n)
```

Auch was das Drehbuch an den Fader schickt, hat ihn; was `(None)` offen lässt, sagt das Control:

```fuga clean value=1.0,9.0,9.0
(Control c :default (Some 1.0))
(match (control c) ((Some x) x) ((None) 9.0))
;; @ 1 c (None)
```

Der andere Zweig eines `if` und das andere Element einer Liste haben ihn mit:

```fuga clean value=0.0,0.0,0.0
(Control c :default 0.5)
(if false (control c) 0)
```

```fuga clean value=[0.5|1.0],[0.5|1.0],[0.5|1.0]
(Control c :default 0.5)
[(control c) 1]
```

Zwei Controls können also verschiedene Typen haben, und `<` vergleicht sie dann nicht:

```fuga finding=E-TYP-09@3
(Control a :default 0.5)
(Control b :default 3)
(< (control a) (control b))
```

Ein `:default` muss keine Zahl sein. Hier ist er ein Fall eines Enums, und ein `match` darüber braucht jeden Fall ([[MATCH-06]]); hier ein Record, und `x.r` ist ein `Float`:

```fuga clean value=1,1,1
(defenum Tor (Auf) (Zu))
(Control c :default (Auf))
(match (control c)
  ((Auf) 1)
  ((Zu) 2))
```

```fuga clean value=1,1,1 unfinished=3
(defenum Tor (Auf) (Zu))
(Control c :default (Auf))
(match (control c)
  ((Auf) 1))
```

```fuga clean value=2.0,2.0,2.0
(defrecord Farbe (r Float))
(Control f :default (Farbe :r 1))
(let [x (control f)]
  (* x.r 2))
```

## Modell

Der `:default` legt den Typ allein fest, wie der Startwert eines `prev` den seiner Zelle ([[PREV-08]]): Eine Zahl ohne Punkt ist ein `Int`, wo keine Grenze etwas anderes sagt, auch hinter einem Namen darin, und ein `:default`, dem ein Teil seines Typs fehlt, ist `E-TYP-01`, auch wo ein Leser ihn nennen könnte:

```fuga finding=E-TYP-09@2
(Control c :default (let [x 1] x))
(* (control c) 0.5)
```

```fuga finding=E-TYP-01@1
(Control c :default (None))
(or-else (control c) 1)
```

Deklarieren zwei Controls denselben Namen, ist das `E-NAME-02` ([[PORT-02]]), und ihr Typ sagt nichts. Liest ein `:default` sein eigenes Control, ist es `E-FREI-01` ([[PORT-37]]):

```fuga finding=E-NAME-02@2
(Control a :default 1)
(Control a :default true)
(+ (control a) 1)
```

```fuga finding=E-FREI-01@1
(Control a :default (control a))
```

Einen Port, dessen Typ eine Funktion ist, kennt das Modell nicht ([[PORT-17]]), auch nicht an einem Control:

```fuga clean open=signatures
(defop f [(x Float)] -> Float
  x)
(Control c :default f)
1
```

```python
def control_type(name, t):
    """The type of the Control of this name, which what a reader reads has (PORT-17); where two Controls have the name
    (E-NAME-02), it says nothing."""
    found = [n for n in t.facts.notes.get('controls', []) if n.items[1].text == name]
    return declared_type(found[0], t) if len(found) == 1 else ANY


CONTROL_TYPES.append(control_type)


def declared_type(node, t):
    """The type of the :default, which the bounds of :range have too (SRC-10) and no reader changes; where there is
    none, an open type, which the readers fix (SRC-29)."""
    types = t.facts.notes.setdefault('control-types', {})
    if node.path not in types:
        types[node.path], before = ANY, len(t.facts.notes.get('waits', []))    # while it is read: a :default that reads its own Control is E-FREI-01
        default, bounds = (option(read_parts(node, 1)[1], word) for word in OPTIONS[:2])
        typ = type_of(default, t) if default is not None else t.var(node.line, left=WAITS)
        for b in bounds_of(bounds):
            t.expect(typ, type_of(b, t), b, 'eine Grenze von :range')
        meet_in(node.path, t)
        if has_function(seen(typ, t)):
            leave_open(t.facts, 'signatures', f'das Control in Zeile {node.line} hat einen Funktionstyp')
            typ = ANY
        elif is_blank(bounds):
            t.holes.append(typ)                           # the bounds that come there may make the number a Float (FIND-17)
        elif default is not None:
            fixed_alone(typ, node.path, f'der :default {text_of(default)}', t, before)
        types[node.path] = typ
    return types[node.path]
```
