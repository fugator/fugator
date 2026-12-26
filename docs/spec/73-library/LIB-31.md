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

Auch `p.uv` im Delegate von `generate` ([[RASTER-09]]) ist ein Vektor aus zwei `Float` und bringt zwei Komponenten:

```fuga clean value=2x1[0.5;0.5] size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec3 p.uv 0.5)] v.z)))
```

Mehr Argumente als Komponenten sind es zu viele, was `p.uv.x` auch ist:

```fuga finding=E-AUFRUF-01@1 size=2x1
(generate (rel 1.0) (fn [p] (let [v (vec2 p.uv.x 0.5 1.0)] v.y)))
```

Ein `Vec2` sind zwei Komponenten, nicht drei:

```fuga finding=E-AUFRUF-01@1
(vec3 (vec2 1.0 2.0))
```

Aus einem Fehler folgt kein zweiter: Die Zahl in `(sum 1)` ist keine Sammlung, und die 1 daneben bleibt eine Komponente, wie neben jedem anderen Argument:

```fuga finding=E-TYP-07@1
(vec2 1 (sum 1))
```

Nimmt der Fehler einem Argument seinen Typ, könnte es ein Vektor sein, und dass Komponenten fehlen, steht nicht fest. Hier braucht `texel` ein Raster ([[RASTER-83]]), und das bleibt der einzige Befund:

```fuga finding=E-TYP-09@1
(vec3 (texel 1 2) 0.5)
```

Ein Argument, das kein Typ neben einem anderen haben darf, ist falsch, was das andere auch wird; das meldet der Prüfer auch in einem `fn`, den niemand benutzt ([[FN-09]]):

```fuga finding=E-TYP-09@1
(let [f (fn [y] (vec2 true y))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [y] (ivec2 0.5 y))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [y] (vec3 (ivec2 1 2) y))]
  1)
```

Eine Zahl oder ein Vektor seiner Art kann neben `y` stehen, denn `y` kann eine Komponente sein oder ein Vektor; legt nichts `y` fest, bleibt es ohne Befund:

```fuga clean value=1
(let [f (fn [y] (vec2 1.0 y))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (vec2 1 y))]
  1)
```

```fuga clean value=1
(let [f (fn [y] (vec3 (vec2 1.0 2.0) y))]
  1)
```

Dasselbe sagt der Prüfer, wo erst `if` den Typ von `r` festlegt. Ist `r` hier ein `Vec3`, hat `vec3` zu viele Komponenten, ist es ein `Float`, zu wenige; ohne Aufruf legt nichts ihn fest, und der Prüfer sagt nichts:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(let [f (fn [r] (if true r (vec3 r 2.0)))]
  (f 1.0))
```

```fuga clean value=1
(let [f (fn [r] (if true r (vec3 r 2.0)))]
  1)
```

## Modell

```python
BUILDS = {'vec2': VEC2, 'vec3': VEC3, 'ivec2': IVEC2, 'ivec3': IVEC3}
library_calls(*BUILDS)
ALWAYS.update(BUILDS)


@typer(*BUILDS)
def type_build(node, t):
    """Numbers and vectors of its kind whose components add up to its number, or one number for every component."""
    head = node.items[0].text
    whole = BUILDS[head]
    kind, n = COMPONENTWISE[whole.name]
    return library_typed(head, node, t, 1, None, lambda args: built_type(head, whole, kind, n, args, node, t),
                         lambda k, x: isinstance(x, Var) or x == kind or of_kind(x, kind))


def of_kind(typ, kind):
    """A vector whose components are of this kind (a Color and a Stereo are none)."""
    return isinstance(typ, Con) and typ.name in COMPONENTWISE and COMPONENTWISE[typ.name][0] == kind and COMPONENTWISE[typ.name][1] is not None


def built_type(head, whole, kind, n, args, node, t):
    vectors = [of_kind(seen(a, t), kind) for a in args]
    count = sum(COMPONENTWISE[seen(a, t).name][1] if vector else 1 for a, vector in zip(args, vectors))    # 1 also where it is not of this kind: that is its only fault
    unseen = any(seen(a, t) == ANY for a in args)
    if count != n and not (len(args) == 1 and count == 1) and not (unseen and count < n):     # an argument of any type may be a vector
        t.miscalled(node, f'{head} hat {n} Komponenten, nicht {count}')
        return whole                                      # and nothing of its arguments (FIND-16)
    for a, vector, item in zip(args, vectors, node.items[1:]):
        if not vector:
            t.expect(kind, a, item, f'eine Komponente von {head}')
    return whole


@form('vec2')
@form('vec3')
@form('ivec2')
@form('ivec3')
def eval_build(node, env, run):
    head = node.items[0].text
    values = library_values(node, env, run)
    parts = [c for v in values for c in (components(v) or (v,))]
    return Vector(tuple(copies(parts[0], COMPONENTWISE[BUILDS[head].name][1]) if len(parts) == 1 else parts))
```
