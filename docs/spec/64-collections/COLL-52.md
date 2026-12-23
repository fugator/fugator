---
type: rule
id: COLL-52
title: "sum und mean addieren Nachbarn paarweise"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-52 `sum` und `mean` addieren Nachbarn paarweise

> `sum` und `mean` addieren Nachbarn paarweise, Stufe für Stufe, und ein übriges letztes Element geht unverändert eine Stufe höher.

N19 ([[ADR-0052]], P7): erst das erste Element mit dem zweiten, das dritte mit dem vierten und so fort, dann die Summen ebenso. `Float` ist binary32 ([[ADR-0017]]), und die Reihenfolge ändert die Bits. Das Beispiel aus dem Dokument: `100000000.0` plus `1.0` bleibt in binary32 `100000000.0`, und es kommt 0.0 heraus; von links nach rechts käme 1.0 heraus:

```fuga clean value=0.0
(sum (list 100000000.0 1.0 -100000000.0 1.0))
```

```fuga clean value=6
(sum (list 1 2 3))
```

Bei drei Elementen geht das dritte eine Stufe höher und wird zur Summe der ersten beiden addiert; zuerst `-100000000.0` und `1.0` zu addieren ergäbe 0.0:

```fuga clean value=1.0
(sum (list 100000000.0 -100000000.0 1.0))
```

Steht erst im Lauf eine Zahl neben einem Vektor, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]): `+` nähme die Zahl zu jeder Komponente ([[LIB-33]]), aber eine Liste trägt nur einen Typ ([[COLL-05]]):

```fuga clean open=raster-signatures
(generate (vox 2 1 1)
          (fn [p] (let [s (sum (for-each [i (range 2)] (if (< i 1) p.uvw p.uvw.x)))] s.x)))
```

Über eine leere Sammlung ist die Summe 0 ([[COLL-50]]), bei Vektoren und Farben 0 in jeder Komponente und jedem Kanal ([[COLL-72]]).

## Modell

```python
def tree(values, combine):
    """Neighbours in pairs, level by level; a last one left over goes up a level unchanged."""
    while len(values) > 1:
        values = [combine(values[i], values[i + 1]) if i + 1 < len(values) else values[i] for i in range(0, len(values), 2)]
    return values[0]


def added(head, vs):
    """The sum of these elements, which have one type (COLL-05). Where the checker does not see it (p), + compares
    what it adds; only a number beside a vector, which + takes, is no list (COLL-71)."""
    if any(type(v) in INSIDE for v in vs) and not all(type(v) in INSIDE for v in vs):
        not_modelled('raster-signatures', f'{head} über ' + ' und '.join(show_value(v) for v in vs))
    return tree(vs, lambda a, b: apply_operator('+', [a, b]))


@form('sum')
def eval_sum(node, env, run):
    vs, _ = aggregated(node, env, run)
    if vs:
        return added('sum', vs)
    typ = run.types[written(node.path)]
    if typ not in SUMMED:
        not_modelled('raster-signatures', f'sum über nichts in Zeile {node.line}: Den Typ der Elemente sieht der Prüfer nicht')
    return SUMMED[typ]
```
