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

```fuga clean value=true
(is (Some 1) Some)
```

Als `match` geht `is` auf oberster Ebene über kein Raster und über keinen Wert auf der GPU ([[GPU-30]]), im GPU-Körper über den Wert des Texels:

```fuga finding=E-LIFT-01@3 size=2x1
(defenum Wetter (Trocken) (Nass))
(let [w (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (Trocken) (Nass))))]
  (is w Trocken))
```

```fuga clean value=2x1[true;false] size=2x1
(defenum Wetter (Trocken) (Nass))
(let [w (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (Trocken) (Nass))))]
  (generate (rel 1.0) (fn [p] (is (texel w p.px) Trocken))))
```

Ein Mittelwert ist dazu keine `Option`, und das Muster passt nicht zu ihm:

```fuga finding=E-LIFT-01@1,E-MUSTER-02@1
(is (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) None)
```

Über einem Loch hat auch `is` keinen Wert ([[HOLE-01]]):

```fuga clean value=_ unfinished=1
(is _ None)
```

## Modell

```python
def is_rewritten(node, facts):
    """(is x F) as (match x ((F _ …) true) (_ false)), with one _ for each part of the payload of F."""
    if len(node.items) != 3 or not is_name(node.items[2]):
        return None
    x, case = node.items[1], node.items[2].text
    enum = defined_in(facts).cases.get(case)
    parts = defined_in(facts).enums[enum][1][case] if enum is not None else LIBRARY_PAYLOADS.get(case, ())
    here = node.path
    yes = Seq('(', (case_pattern(node, case, parts), Atom('true', node.line, node.items[2].path)), node.line, node.items[2].path)
    no = Seq('(', (Atom('_', node.line, here), Atom('false', node.line, here)), node.line, here)
    return Seq('(', (Atom('match', node.line, here), x, yes, no), node.line, here)


def value_alone(node):
    """What stands first in an is that is not written as one, but not a name that may be the case."""
    return tuple(i for i in node.items[1:2] if not (is_name(i) and i.text[:1].isupper()))


def case_pattern(node, case, parts):
    """The pattern the rewrite writes for F, with one _ for each part, at the place of F; the branch with it stands
    there too, the other branch and the match at the place of the whole."""
    at = node.items[2].path
    return Seq('(', (Atom(case, node.line, at),) + tuple(Atom('_', node.line, at) for _ in parts), node.line, at)


LIBRARY_PAYLOADS = {'Some': ('der Wert',), 'None': ()}    # the parts of the payloads of the cases the library gives


@scanner('is')
def scan_is(node, scope, owner, facts):
    whole = is_rewritten(node, facts)
    if whole is None:
        facts.malformed.append((node.line, 'is ist nicht als (is wert Fall) geschrieben'))
        return apart(node, value_alone(node), scope, owner, facts)
    facts.note('rewritten-is', (node, whole))
    scan(whole, scope, owner, facts)


@typer('is')
def type_is(node, t):
    return type_of(next(w for n, w in t.facts.notes['rewritten-is'] if n is node), t)


OWN_NEEDS.append('is')    # the case behind the value is no expression


@form('is')
def eval_is(node, env, run):
    """The value of the match: true where the pattern of the case fits, else false; the value is computed once."""
    value = evaluate(node.items[1], env, run)
    return matched(case_pattern(node, node.items[2].text, value.payload), value) is not None
```
