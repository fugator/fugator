---
type: rule
id: DATA-26
title: "`at`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-26 `at`

> `(at xs i)` ist `(Some x)` mit dem Element `x` am Platz `i` der Liste `xs`, von 0 an gezählt, und `(None)`, wenn es den Platz nicht gibt.

Satz N41 zu W2 ([[ADR-0112]]).

```fuga clean value=20
(or-else (at [10 20 30] 1) 0)
```

```fuga clean value=true
(is-none (at [10 20 30] 3))
```

```fuga clean value=true
(is-none (at [10 20 30] -1))
```

```fuga finding=E-TYP-09@1
(or-else (at [10 20 30] 1.5) 0)
```

```fuga finding=E-AUFRUF-01@1
(or-else (at [10 20 30] 1 :else 0) 0)
```

Eine Angabe ohne Wert; `(list Int)` ist eine leere Liste ([[COLL-05]]):

```fuga finding=E-AUFRUF-01@1
(at (list Int) 0 :clamp)
```

## Modell

```python
PLACE_IN = Signature('at', [LIST_T, INT], {}, option(T), {'t': T})
EDGE_PLACES = {':clamp': lambda i, n: min(max(i, 0), n - 1), ':wrap': lambda i, n: i % n}    # DATA-27


def no_word_of(words, node, facts):
    """Is this none of the words? A hole may become one (TYPE-35), and a name read before its binding has its finding
    already (TYPE-36)."""
    early = any(u.path == node.path and u.how == 'forward' for u in facts.uses)
    return text_of(node) not in words and not is_blank(node) and not early


@scanner('at')
def scan_at(node, scope, owner, facts):
    for item in node.items[1:]:
        if not is_keyword(item):
            scan(item, scope, owner, facts)


@typer('at')
def type_at_place(node, t):
    parts = named_call('at', node, t, 2, (), (':edge',))
    if parts is None:
        return ANY
    args, options = parts
    if ':edge' in options:
        edge = options[':edge']
        if no_word_of(EDGE_PLACES, edge, t.facts):             # DATA-29
            t.report('E-TYP-09', edge.line, f'die Randregel {text_of(edge)} an at; {" oder ".join(EDGE_PLACES)}')
            t.give_up(type_of(edge, t))
    return call_with(PLACE_IN, replace(node, items=node.items[:3]), t, pure=True)


@form('at')
def eval_at(node, env, run):
    args, options = call_parts(node)
    xs, i = [evaluate(a, env, run) for a in args]
    found = elements(xs, node)
    if ':edge' in options and found:                     # an empty list has no place, with an edge rule either (DATA-28)
        i = EDGE_PLACES[text_of(options[':edge'])](i, len(found))
    return some_or_none([x for k, x in enumerate(found) if k == i])
```
