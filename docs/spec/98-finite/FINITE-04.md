---
type: rule
id: FINITE-04
title: "Was `is-nan`, `finite?` und `finite` nehmen"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-04 Was `is-nan`, `finite?` und `finite` nehmen

> `x` ist an allen dreien eine `Float`, ein Vektor aus `Float` oder eine `Color` und `ersatz` vom selben Typ; sonst ist es `E-TYP-09`.

Satz N23 zu P2 ([[ADR-0162]]); „allen dreien“ sind `is-nan`, `finite?` und `finite`. Eine `Int` ist immer endlich, und wer nach ihr fragt, hat sich vertan:

```fuga finding=E-TYP-09@1
(is-nan (count [1 2]))
```

```fuga finding=E-TYP-09@1
(finite? (ivec2 1 2))
```

```fuga finding=E-TYP-09@1
(finite? true)
```

Eine Zahl ohne Punkt ist hier eine `Float` ([[NUM-08]]), auch über einen Namen ([[TYPE-02]]):

```fuga clean value=[false|true|true]
(let [n 1] [(is-nan n) (finite? 2) (finite? n)])
```

```fuga clean value=1.0
(finite 1 0)
```

Auch dort, wo ein Loch oder erst ein Aufruf sagt, was `x` ist ([[FIND-17]]):

```fuga clean value=_ unfinished=1
(finite _ 0)
```

```fuga finding=E-TYP-09@1 unfinished=1
(finite _ true)
```

```fuga clean value=1.0
(let [f (fn [x] (finite x 0))] (f 1.0))
```

```fuga finding=E-TYP-09@1
(finite 1.0 true)
```

```fuga finding=E-TYP-09@1
(finite (vec2 1.0 2.0) 0.0)
```

Was mit einer Sammlung ist, sagt [[COLL-03]]:

```fuga finding=E-TYP-06@1
(is-nan [1.0])
```

In einem `fn` wartet der Aufruf, bis der Typ bekannt ist ([[LIB-34]]):

```fuga clean value=true
(let [f (fn [x] (is-nan x))] (f (vec2 1.0 (/ 0.0 0.0))))
```

```fuga clean value=[0.0|0.0]
(let [f (fn [x] (finite x (vec2 0.0 0.0))) v (f (vec2 1.0 (/ 0.0 0.0)))] [v.x v.y])
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (finite x true))] 1)
```

```fuga finding=E-AUFRUF-01@1
(finite 1.0)
```

```fuga finding=E-AUFRUF-01@1
(finite 1.0 2.0 3.0)
```

```fuga finding=E-AUFRUF-01@1
(is-nan 1.0 2.0)
```

Auch dann geben `is-nan` und `finite?` ein `Bool` ([[TYPE-30]]), und das passt hier nicht zur `1.0`:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1,E-AUFRUF-01@2,E-TYP-09@2
(let [a (if true 1.0 (is-nan 1.0 2.0))
      b (if true 1.0 (finite? 1.0 2.0))]
  1)
```

Und neben einem Loch: Mit jedem Ausdruck an seiner Stelle wäre es ein `Bool` oder ein Raster davon ([[TYPE-35]]), also nie eine `1`, nie ein Schritt in einem Ablauf und nie etwas, wonach `finite?` fragen könnte:

```fuga finding=E-TYP-09@1,E-TYP-09@2 unfinished=1,2
(let [a (try (finite? _) :else 1)
      b (try (is-nan _) :else 1)]
  1)
```

```fuga finding=E-TYP-08@1,E-TYP-09@1 unfinished=1
(sequence (finite? (finite? _)))
```

```fuga finding=E-TYP-08@2,E-TYP-09@2 unfinished=2
(let [z 1]
  (sequence (is-nan (is-nan _))))
```

`finite` gibt neben einem Loch, was das andere Argument ist; stehen dort zwei Löcher, kann es jeder der Typen sein, die `x` haben darf, und nur die:

```fuga clean value=_ unfinished=1
[(finite _ (vec2 1.0 2.0)) (vec2 1.0 2.0)]
```

```fuga clean value=_ unfinished=1,1
[(finite _ _) (vec2 1.0 2.0)]
```

```fuga clean value=_ unfinished=1,1
(luma (finite _ _))
```

```fuga finding=E-TYP-09@1 unfinished=1,1
(defop f [] -> Int (finite _ _))
```

Ein Argument mit einem Befund bekommt keinen zweiten:

```fuga finding=E-TYP-09@1
(is-nan (+ 1 true))
```

## Modell

```python
library_calls('is-nan', 'finite?', 'finite')


def of_floats(typ):
    """A Float, or a type of the library whose components are Floats: a vector or Color."""
    return typ == FLOAT or isinstance(typ, Con) and COMPONENTWISE.get(typ.name, (None,))[0] == FLOAT


def open_number(typ):
    """A number without a point whose type nothing has fixed: it becomes a Float where one stands beside it (NUM-08)."""
    return isinstance(typ, Var) and typ.number


def type_of_floats(node, t, args, takes=None):
    """The type of x, the first of these arguments, once it is known; what may be anything stays so (TYPE-35)."""
    def typed():
        head, typ = node.items[0].text, seen(args[0], t)
        if of_floats(typ) or typ == ANY:
            return typ
        if from_library(typ):
            return mismatched(head, typ, argument(node, 0), t)
        return float_in(typ, t, node, head)
    return waiting_type(node, t, args, typed, takes)


@typer('is-nan', 'finite?')
def type_asked(node, t):
    library_typed(node.items[0].text, node, t, 1, 1, lambda args: type_of_floats(node, t, args))
    return BOOL


@typer('finite')
def type_finite(node, t):
    """x and what stands in for it have one type from the start: so a hole at one of them is what the other is (TYPE-35)."""
    def takes(k, typ):
        return of_floats(typ) or open_number(typ)

    def typed(args):
        if any(plain(seen(a, t)) for a in args) and wrong_ones(args, node, t, takes) or not alike(args, node, t):
            return ANY
        return type_of_floats(node, t, args, takes)
    return library_typed('finite', node, t, 2, 2, typed)


for name in ('is-nan', 'finite?', 'finite'):              # over rasters texel by texel, like the names of LIB-59
    TYPERS[name] = typed_over_rasters(TYPERS[name])
    FORMS[name] = computed_over_rasters(FORMS[name])
```
