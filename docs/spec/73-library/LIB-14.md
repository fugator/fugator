---
type: rule
id: LIB-14
title: "`min`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-14 `min`

> `(min a b)` ist `b`, wenn `(< b a)` gilt oder `a` NaN ist, und sonst `a`.

Satz N14 zu P4 ([[ADR-0088]]). Bei Gleichstand kommt das erste Argument heraus, wie bei `min-of` ([[COLL-62]]). `min` nimmt zwei Werte eines Typs, an dem `<` rechnet.

```fuga clean value=1
(min 1 2)
```

```fuga clean value=2.5
(min 4 2.5)
```

```fuga clean value=[1.0|1.0]
(let [x (/ 0.0 0.0)] [(min x 1.0) (min 1.0 x)])
```

```fuga finding=E-AUFRUF-01@1
(min 1 2 3)
```

An einem Typ ohne `<` ist es `E-TYP-12`, wie an `(< true false)` ([[IFACE-22]]):

```fuga finding=E-TYP-12@1
(min true false)
```

Kennt der Prüfer den Typ eines Werts erst durch den Gebrauch ([[TYPE-02]]), kann er noch ein Vektor werden, und neben ihm darf eine Zahl stehen ([[LIB-34]]). Darum wartet der Prüfer hier wie bei `+`:

```fuga clean value=1.0
(let [f (fn [a b] (min a b))
      v (f (vec2 1.0 2.0) 1.5)]
  v.x)
```

```fuga clean value=0.5
(let [f (fn [a] (if true (min a 1) (vec2 0.0 0.0)))
      v (f (vec2 0.5 2.0))]
  v.x)
```

```fuga clean value="A"
(let [f (fn [a b] (upper (min a b)))]
  (f "a" "b"))
```

```fuga finding=E-TYP-12@1
(let [f (fn [a b] (min a b))]
  (f true false))
```

Er wartet nur, solange ein Vektor kommen kann. Ist der andere Wert weder Zahl noch Vektor, haben beide seinen Typ, und so auch, wenn der Aufruf etwas anderes geben muss als einen Vektor:

```fuga clean value="z"
(fold "z" [] (fn [a x] (min a x)))
```

```fuga clean value=0
(fold 0 [] (fn [a x] (min a x)))
```

Ein Fehler, den es dann gibt, steht darum auch in einem `fn`, den niemand benutzt ([[FN-09]]):

```fuga finding=E-TYP-12@1
(let [f (fn [a] (min a true))]
  1)
```

```fuga finding=E-TYP-12@1
(let [f (fn [a b] (if (min a b) 1 2))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [a] (upper (min a 1)))]
  1)
```

Ebenso ohne einen Namen im Programm, hier neben einem Control ohne `:default`, das eine Zahl oder ein Vektor sein kann ([[SRC-29]]):

```fuga finding=E-PORT-02@1,E-TYP-09@1
(not (min (control hell) 2))
(Control hell)
```

Neben einer Zahl steht der Befund wie bei `+` an dem Wert, der keine Zahl ist:

```fuga finding=E-TYP-09@2
(let [f (fn [a] (min a 1))]
  (f "a"))
```

## Modell

```python
def type_two(head, node, t):
    """min and max: two values of one type that have < (LIB-14, LIB-15), per component over vectors (LIB-33)."""
    return library_typed(head, node, t, 2, 2, lambda args: number_or_vector(args, node, t, lambda: smaller_or_larger(head, *args, node, t)))


def vector(typ):
    return isinstance(typ, Con) and typ.name in COMPONENTWISE


def number_or_vector(args, node, t, typed):
    """min, max and clamp make the types of their arguments one, but beside a vector a number may stand (LIB-34): with a
    vector there, typed() gives the type of the call once all are known. One that nothing has fixed may still become a
    vector: beside numbers and others like it the call waits until a vector is there or none can come, for an argument
    or the result is known to be something else."""
    def open_yet():
        types = [seen(a, t) for a in args]
        return any(plain(x) for x in types) and all(plain(x) or numeric(x) for x in types)

    def takes(k, typ):
        return arithmetic(typ)

    def later():
        if any(numeric(seen(a, t)) for a in args) and wrong_ones(args, node, t, takes):
            t.give_up(*args)
            return ANY
        return typed() if open_yet() else number_or_vector(args, node, t, typed)
    if any(vector(seen(a, t)) for a in args):
        return waiting_type(node, t, args, typed, takes)
    if not open_yet():
        return typed()
    out = t.var(node.line, left=WAITS)
    out.valued = True
    t.facts.notes.setdefault('waits', []).append((args, out))

    def done():
        got = later()
        if seen(out, t) != ANY:                           # else its place has a finding, and what is wrong with the arguments is one of its own (TYPE-25)
            t.becomes(got, out, node)
    t.soon(done, lambda: not open_yet() or not plain(seen(out, t)) and not vector(seen(out, t)))
    return out


def smaller_or_larger(head, a, b, node, t):
    if vector(seen(a, t)) or vector(seen(b, t)):
        return in_table(head, a, b, node, t)
    if not alike((a, b), node, t):
        return beside(a, b, t)
    ordering(a, node, t)
    return ANY if is_function(seen(a, t)) else a          # two functions have their finding, for neither is smaller (TYPE-30)


def two(head):
    def apply(a, b):
        parts = (components(a), components(b))
        if parts != (None, None):
            return per_component(head, a, b)
        return SCALAR[head](a, b)
    return apply


@form('min')
@form('max')
def eval_two(node, env, run):
    head = node.items[0].text
    return two(head)(*library_values(node, env, run))


TYPERS['min'] = TYPERS['max'] = lambda node, t: type_two(node.items[0].text, node, t)
SCALAR['min'] = lambda a, b: b if is_less(b, a) or a != a else a
```
