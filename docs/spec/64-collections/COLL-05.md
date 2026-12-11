---
type: rule
id: COLL-05
title: "[a b c] ist eine Liste"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-05 `[a b c]` ist eine Liste

> In einem Ausdruck ist `[a b c]` die Liste `(list a b c)`.

N22 ([[ADR-0052]], P9). Angaben von Deklarationen und Definitionen regelt der Satz nicht, nur Ausdrücke:

```fuga clean value=3
(count [1 2 3])
```

```fuga clean value=[1|2|3]
[1 2 3]
```

```fuga clean value=[1|2|3]
(list 1 2 3)
```

Die Elemente sind Ausdrücke wie die Argumente von `list`; ein `prev` über einem Ausdruck ohne Namen bekommt auch dort den Hinweis aus [[PREV-05]]:

```fuga finding=W-ZUSTAND-03@1 value=[0],[3]
[(prev (+ 1 2) 0)]
```

Eine leere Liste trägt ihren Typ: `(list Int)` ist eine leere Liste aus `Int`, wie im Startwert von [[PREV-08]]:

```fuga clean value=0
(count (list Int))
```

Ohne Typ bekommt eine leere Liste ihren Typ aus dem Gebrauch, wie jeder Ausdruck (P9 im Dokument des Pakets, nach [[ADR-0036]] F1). Im Startwert eines `prev` reicht das nicht: Dort verlangt [[PREV-08]] den Typ, und das Dokument gab `E-TYP-01`. Das Modell kennt die Codes der Typen nicht und hält an:

```fuga clean open=signatures
(let [xs (prev xs [])]
  xs)
```

Legt auch der Gebrauch den Typ nicht fest, ist offen, was gilt ([[NR-39]]):

```fuga clean open=NR-39
(count [])
```

Was eine Liste aus `Int` und `Float` ist, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(count [1 2.0])
```

## Modell

`[a b c]` und `(list a b c)` rechnen dasselbe. Wo eine leere Liste keinen Typ trägt, hält das Modell an: am Startwert eines `prev` mit dem Kasten `signatures`, anderswo an [[NR-39]]. Ob der Gebrauch den Typ festlegt, sieht das Modell nicht, weil es die Typen nicht kennt. Es nennt darum [[NR-39]] auch dort, wo der Gebrauch den Typ festlegt und das Urteil nur an den Typen hängt (Kasten `signatures`), etwa in `(append [] [1])`.

```python
def make_list(args, env, run, node):
    """(list a b c) and [a b c]: the values in their order; (list Int) is an empty list of Int."""
    if len(args) == 1 and is_name(args[0]) and args[0].text in KINDS and args[0].text not in env.places:
        return list_of(KINDS[args[0].text])(())
    return items([evaluate(a, env, run) for a in args], f'die Liste in Zeile {node.line}')


@form('list')
def eval_list(node, env, run):
    return make_list(call_parts(node)[0], env, run, node)


def eval_vector(node, env, run):
    return make_list(node.items, env, run, node)


BRACKETS['['] = (scan_vector, eval_vector)


@rule('COLL-05')
def empty_list(facts):
    """A list without a type: at the start of a prev PREV-08 asks for it; elsewhere its use may fix it, which the model does not see, or nothing does (NR-39)."""
    starts = [p.start.path for p in facts.notes.get('prevs', []) if p.start is not None]
    empty = [n for n in facts.notes.get('vectors', []) if not n.items]
    empty += [n for n in facts.notes.get('operations', []) if n.items[0].text == 'list' and len(n.items) == 1]
    for node in empty:
        if node.path in starts:
            not_modelled('signatures', f'leerer Startwert ohne Typ in Zeile {node.line}')
        open_question('NR-39', f'leere Liste ohne Typ in Zeile {node.line}')
    return []
```
