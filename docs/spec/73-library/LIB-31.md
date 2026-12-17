---
type: rule
id: LIB-31
title: "Was einen Vektor baut"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-31 Was einen Vektor baut

> `vec2`, `vec3`, `ivec2` und `ivec3` nehmen Zahlen und Vektoren ihrer Art, deren Komponenten zusammen so viele sind, wie ihr Typ hat, oder eine einzige Zahl für jede Komponente.

Satz N31 zu P11 ([[ADR-0088]]); so liest sich K1 Regel 3, die `vec3` unter den Operatoren mit beliebig vielen Argumenten nennt. Eine andere Zahl von Komponenten ist `E-AUFRUF-01` ([[DEFOP-34]]), eine Komponente einer anderen Art `E-TYP-09`.

```fuga clean value=1.0
(let [v (vec2 1 2)] v.x)
```

```fuga clean value=3.0
(let [v (vec3 (vec2 1.0 2.0) 3.0)] v.z)
```

```fuga clean value=0.5
(let [v (vec2 0.5)] v.y)
```

```fuga finding=E-AUFRUF-01@1
(vec2 1.0 2.0 3.0)
```

```fuga finding=E-TYP-09@1
(ivec2 1 2.5)
```

## Modell

```python
BUILDS = {'vec2': VEC2, 'vec3': VEC3, 'ivec2': IVEC2, 'ivec3': IVEC3}
library_calls(*BUILDS)


@typer(*BUILDS)
def type_build(node, t):
    """Numbers and vectors of its kind whose components add up to its number, or one number for every component."""
    head = node.items[0].text
    whole = BUILDS[head]
    kind, n = COMPONENTWISE[whole.name]
    return library_typed(head, node, t, 1, None, lambda args: waiting_type(node, t, args, lambda: built_type(head, whole, kind, n, args, node, t)))


def built_type(head, whole, kind, n, args, node, t):
    count = 0
    for a, item in zip(args, node.items[1:]):
        got = seen(a, t)
        if isinstance(got, Con) and got.name in COMPONENTWISE and COMPONENTWISE[got.name][0] == kind and got != COLOR:
            count += COMPONENTWISE[got.name][1]
        elif t.expect(kind, a, item.line, f'eine Komponente von {head}'):
            count += 1
        else:
            return whole
    if count != n and not (len(args) == 1 and count == 1):
        t.report('E-AUFRUF-01', node.line, f'{head} hat {n} Komponenten, nicht {count}')
    return whole


@form('vec2')
@form('vec3')
@form('ivec2')
@form('ivec3')
def eval_build(node, env, run):
    head = node.items[0].text
    values = library_values(head, node, env, run)
    parts = [c for v in values for c in (components(v) or (v,))]
    n = COMPONENTWISE[BUILDS[head].name][1]
    return Vector(tuple(parts * n if len(parts) == 1 else parts))
```
