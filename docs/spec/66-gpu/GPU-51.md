---
type: rule
id: GPU-51
title: "Was readback liefert"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`type_readback` und `eval_readback` in [[66-gpu]] und [[GPU-53]]; `Image` kennt das Modell nicht."
---
# GPU-51 Was readback liefert

> Was ein `readback` liefert, hat nach seinen Dimensionen einen Typ: mit null Dimensionen einen Wert, mit einer ein `Array`, aus einer Textur ein `Image`, mit einem Hinweis auf die Kosten und auf `:scale`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`).“, mit der Quelle E10, Readback. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.50). Ein Wert mit null Dimensionen kommt als Wert zurück, wie in [[GPU-49]]. Ein Raster mit einer Dimension bildet das Modell nicht; es kommt mit den Typen mit Größe. Eine Textur kommt als `Image`, einen Typ der Bibliothek, den das Modell nicht kennt (Kasten `library` in [[20-expressions]]); den Hinweis auf die Kosten gibt [[GPU-60]]:

```fuga finding=W-HINWEIS-11@2 open=library size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback a 0.0))
```

Ein Pool auf der GPU kommt als Liste zurück ([[GPU-71]]), und ein Volumen ist `E-GPU-18` ([[GPU-73]]). Ein Wert der CPU ist kein Wert auf der GPU ([[GPU-85]]):

```fuga finding=E-TYP-09@1
(readback 1.0 0.0)
```

```fuga open=library size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      f (fn [] a)]
  (readback (f) 0.0))
```

Ein Volumen bleibt auch dann ein Fehler, wenn ein Aufruf es bringt:

```fuga finding=E-GPU-18@3 size=2x1
(let [v (generate (vox 2 1 1) (fn [p] 1.0))
      f (fn [] v)]
  (readback (f) 0.0))
```

Auch wo der Lauf das `readback` nie erreicht; einen Pool liest es zurück:

```fuga finding=E-GPU-18@1
(readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0)
```

```fuga finding=E-GPU-18@1
(if false (readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0) 0.0)
```

```fuga finding=W-HINWEIS-11@1 value=[],[]
(readback (pool Float :capacity 2) (list Float))
```

Ein Pool auf der CPU ist ein Wert der CPU, auch wo erst ein Aufruf ihn bringt; als Sammlung, wo ein Wert stehen soll, ist er `E-TYP-06` ([[TYPE-24]]):

```fuga finding=E-TYP-06@2
(let [h (fn [q] q)]
  (readback (h (pool Float :capacity 2 :domain :cpu)) 0.0))
```

## Modell

```python
SMALLER = []              # functions(texture, k) -> the smaller texture that :scale k reads back (chapter 67)


def back(value, node, k):
    """What a readback gives for what g gave, with k behind :scale: the texel of a value with no dimension (GPU-51), of
    a pool its living elements (GPU-71). A texture gives an Image, which the model does not know; the stop shows its texels."""
    if isinstance(value, Pool):
        return Items(elements(value, node))
    if not value.size:
        return value.texels[0]
    for smaller in SMALLER if k is not None else ():
        value = smaller(value, k)
    not_modelled('library', f'readback in Zeile {node.line} gibt ein Image aus {show_value(value)}')
```
