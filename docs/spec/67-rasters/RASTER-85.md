---
type: rule
id: RASTER-85
title: "Was select nimmt und gibt"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-85 Was select nimmt und gibt

> `select` ist ein Texel-Operator: Es nimmt ein `Bool` und zwei Werte desselben Texel-Typs und gibt einen Wert dieses Typs.

Satz N19 zu Punkt P2 ([[ADR-0111]], ohne Karte). Über Rastern wählt `select` Texel für Texel ([[RASTER-35]]), ohne Raster einen Wert, wie im GPU-Körper:

```fuga clean value=1.0
(select true 1.0 2.0)
```

```fuga clean value=2x1[2.0;1.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (select (< 0.5 a) 1.0 2.0))
```

```fuga clean value=2x1[(Hell);(Dunkel)] size=2x1
(defenum Look (Hell) (Dunkel))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (select (< a 0.5) (Hell) (Dunkel)))
```

Die beiden Werte haben einen Typ, wie die Zweige eines `if` ([[TYPE-04]]), und auch ohne Raster ist er ein Texel-Typ:

```fuga clean value=2x1[1.0;2.5] size=2x1
(select (generate (rel 1.0) (fn [p] (< p.uv.x 0.5))) 1 2.5)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (select (< 0.5 a) 1.0 "x"))
```

```fuga finding=E-TYP-09@1
(select true "a" "b")
```

```fuga finding=E-TYP-09@1
(select 1 1.0 2.0)
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (select a 1.0 2.0))
```

Mit zwei Zweigen wird nur geliftet, was ein Raster ist; ein Vektor neben einer Zahl passt nicht, und ein Befund steht am falschen Argument:

```fuga finding=E-TYP-09@2
(let [v (vec2 1.0 2.0)]
  (select true 1.0 v))
```

```fuga finding=E-TYP-09@2
(select
  1
  1.0 2.0)
```

Fehlt ein Zweig, ist es `E-AUFRUF-01`, und der Prüfer sieht sich die übrigen Argumente für sich an ([[FIND-16]]):

```fuga finding=E-AUFRUF-01@1,E-TYP-09@1
(select (+ 1 true) 1.0)
```

## Modell

```python
@raster_typer('select')
def type_select(node, t):
    args = [type_of(a, t) for a in node.items[1:]]
    condition, one, other = [texel_view(got, t) for got in args]
    t.expect(BOOL, condition, node.items[1], 'die Bedingung von select')
    if not t.expect(one, other, node.items[3], 'die beiden Werte von select'):
        return ANY
    t.known(one, lambda: only_texels(one, node, t))
    return per_texel(one, args, node, t)
```
