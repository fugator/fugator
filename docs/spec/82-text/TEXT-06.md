---
type: rule
id: TEXT-06
title: "`str`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-06 `str`

> `(str a …)` hängt die Texte seiner Argumente, eines oder mehr, in ihrer Folge aneinander.

Satz N6 zu P2 ([[ADR-0112]]).

```fuga clean value="Julia"
(str "Jul" "ia")
```

```pycon
>>> run_program(read('(str 3 " von " 5)'), 1)
['3 von 5']
```

```fuga finding=E-AUFRUF-01@1
(str)
```

## Modell

```python
@typer('str')
def type_str(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    if not args:
        t.miscalled(node, 'str ohne Argument')
    for a, item in zip(args, node.items[1:]):
        with_text('str', a, item, t)
    return STRING


@form('str')
def eval_str(node, env, run):
    return ''.join(shown(v, node) for v in library_values('str', node, env, run))


library_calls('str')
```
