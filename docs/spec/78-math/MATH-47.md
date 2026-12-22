---
type: rule
id: MATH-47
title: "`gradient-map` nimmt Farben"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-47 `gradient-map` nimmt Farben

> `(gradient-map x c₀ c₁ …)` nimmt eine `Float` und zwei oder mehr Farben.

Satz N42 zu Karte 4 ([[ADR-0107]]), in dem Wortlaut, den das Dokument unter der Antwort A nannte: Johannes wählte „A: Farben als Argumente“. Das ist ein Operator mit einer festen Stelle vorn und beliebig vielen am Ende, ohne benannte Parameter, wie `kern.md` K1 Regel 3 ihn zulässt; jeder kann jeden Verlauf schreiben, und die Bibliothek legt keinen fest.

```fuga clean value=[0.5|0.5|0.5|1.0]
(let [c (gradient-map 0.5 (rgb 0 0 0) (rgb 1 1 1))] [c.r c.g c.b c.a])
```

SZ-03 lässt so neue Teilchen weiß glühen und zu Schwarz erkalten; ein Teilchen, das ein Viertel seines Lebens hinter sich hat, ist blassgelb:

```fuga clean value=[1.0|0.8999999761581421|0.20000000298023224|1.0]
(let [c (gradient-map 0.25 (rgb 1 1 1) (rgb 1 0.9 0.2) (rgb 1 0.35 0) (rgb 0.5 0 0) (rgb 0 0 0))] [c.r c.g c.b c.a])
```

Mit nur einer Farbe ist es `E-AUFRUF-01`, wie `(+ 1)` nach [[LIB-03]]; die Zahl der Argumente prüft der Prüfer vor ihren Typen, also auch beim Namen eines Verlaufs und bei einer Liste:

```fuga finding=E-AUFRUF-01@1
(gradient-map 0.5 (rgb 1 0 0))
```

```fuga finding=E-AUFRUF-01@1
(gradient-map 0.5 :fire)
```

```fuga finding=E-AUFRUF-01@1
(gradient-map 0.5 (list (rgb 0 0 0) (rgb 1 1 1)))
```

Ein Keyword an der Stelle einer Farbe ist `E-TYP-09`, ebenso ein `Int` an der Stelle von `x`:

```fuga finding=E-TYP-09@1
(gradient-map 0.5 :fire :ocean)
```

```fuga finding=E-TYP-09@1
(gradient-map 0.5 :fire (rgb 1 1 1))
```

```fuga finding=E-TYP-09@1
(gradient-map (floor-int 0.5) (rgb 0 0 0) (rgb 1 1 1))
```

## Modell

```python
@typer('gradient-map')
def type_gradient_map(node, t):
    args = library_types('gradient-map', node, t, 3, None)
    if args is None:
        return ANY
    float_in(args[0], t, node, 'gradient-map')
    for a in args[1:]:
        t.expect(COLOR, a, node.line, 'gradient-map')
    return COLOR
```
