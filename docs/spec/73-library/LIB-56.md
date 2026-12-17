---
type: rule
id: LIB-56
title: "`is` ist eine Umschreibung"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-56 `is` ist eine Umschreibung

> `(is x F)` ist `(match x ((F _ …) true) (_ false))`, mit einem `_` für jeden Teil der Nutzlast von `F`.

Satz N56, die Antwort A auf Karte 4 ([[ADR-0088]]). Ein Fall eines anderen Typs ist ein Fehler wie im `match` ([[MATCH-04]]).

```fuga clean value=true
(defenum Wetter (Trocken) (Nass))
(is (Trocken) Trocken)
```

```fuga clean value=false
(defenum Wetter (Trocken) (Nass))
(is (Nass) Trocken)
```

```fuga clean value=true
(defenum Modus (Zeige Int) (Aus))
(is (Zeige 3) Zeige)
```

```fuga clean value=false
(is (first [1 2]) None)
```

```fuga finding=E-MUSTER-02@3
(defenum Wetter (Trocken) (Nass))
(defenum Modus (Zeige Int) (Aus))
(is (Aus) Trocken)
```

## Modell

```python
def is_rewritten(node, facts):
    """(is x F) as (match x ((F _ …) true) (_ false)), with one _ for each part of the payload of F."""
    if len(node.items) != 3 or not is_name(node.items[2]):
        return None
    x, case = node.items[1], node.items[2].text
    enum = defined_in(facts).cases.get(case)
    size = len(defined_in(facts).enums[enum][1][case]) if enum is not None else LIBRARY_PAYLOADS.get(case, 0)
    return written_match(node, x, case, size)


def written_match(node, x, case, size):
    """The match the rewrite writes. Each part it adds stands at a place of the written (is x F): the branch with F at
    the place of F, the other at the place of the whole."""
    here, at = node.path, node.items[2].path
    pattern = Seq('(', (Atom(case, node.line, at),) + tuple(Atom('_', node.line, at) for k in range(size)), node.line, at)
    yes = Seq('(', (pattern, Atom('true', node.line, at)), node.line, at)
    no = Seq('(', (Atom('_', node.line, here), Atom('false', node.line, here)), node.line, here)
    return Seq('(', (Atom('match', node.line, node.items[0].path), x, yes, no), node.line, here)


LIBRARY_PAYLOADS = {'Some': 1, 'None': 0}


@scanner('is')
def scan_is(node, scope, owner, facts):
    whole = is_rewritten(node, facts)
    if whole is None:
        facts.malformed.append((node.line, 'is ist nicht als (is wert Fall) geschrieben'))
        return
    facts.note('rewritten-is', (node, whole))
    scan(whole, scope, owner, facts)


@typer('is')
def type_is(node, t):
    whole = next((w for n, w in t.facts.notes.get('rewritten-is', []) if n is node), None)
    return ANY if whole is None else type_of(whole, t)


@form('is')
def eval_is(node, env, run):
    """The value of the match: true where the pattern of the case fits, else false; the value is computed once."""
    value = evaluate(node.items[1], env, run)
    size = len(value.payload) if isinstance(value, Case) else 0
    yes = written_match(node, node.items[1], node.items[2].text, size).items[2]
    return matched(yes.items[0], value) is not None
```
