---
type: rule
id: TEXT-23
title: "`join`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-23 `join`

> `(join xs s)` hängt die Strings der Liste `xs` in ihrer Folge aneinander, mit `s` zwischen je zweien.

Satz N18 zu P5 ([[ADR-0112]]).

```pycon
>>> run_program(read('(join ["foyer" "bar" "hof"] ", ")'), 1)
['foyer, bar, hof']
```

```fuga clean value="foyer"
(join ["foyer"] "-")
```

```fuga clean value=""
(join (list String) "-")
```

```fuga finding=E-TYP-09@1
(join [1 2] "-")
```

```fuga finding=E-TYP-07@1
(join "foyer" "-")
```

## Modell

```python
list_signature('join', [list_type(STRING), STRING], STRING)


@form('join')
def eval_join(node, env, run):
    xs, s = library_values('join', node, env, run)
    return s.join(elements(no_events(xs, f'join in Zeile {node.line}'), node))
```
