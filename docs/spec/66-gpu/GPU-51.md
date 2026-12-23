---
type: rule
id: GPU-51
title: "Was readback liefert"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-51 Was readback liefert

> Was ein `readback` liefert, hat nach seinen Dimensionen einen Typ: mit null Dimensionen einen Wert, mit einer ein `Array`, aus einer Textur ein `Image`, mit einem Hinweis auf die Kosten und auf `:scale`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`).“, mit der Quelle E10, Readback. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.50). Ein Wert mit null Dimensionen kommt als Wert zurück, wie in [[GPU-49]]. Ein Raster mit einer Dimension bildet das Modell nicht; es kommt mit den Typen mit Größe. Eine Textur kommt als `Image`, einen Typ der Bibliothek, den das Modell nicht kennt (Kasten `library` in [[20-expressions]]); den Hinweis auf die Kosten gibt [[GPU-60]]:

```fuga finding=W-HINWEIS-11@2 open=library size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback a 0.0))
```

Ein Pool auf der GPU kommt als Liste zurück ([[GPU-71]]), und ein Volumen ist `E-GPU-18` ([[GPU-73]]). Ein Wert der CPU ist kein Wert auf der GPU; was dann gilt, sagen die Typen (Kasten `raster-signatures` in [[67-rasters]]). Das Modell hält dort, beim Prüfen, wo der Text es zeigt, sonst beim Rechnen:

```fuga clean open=raster-signatures
(readback 1.0 0.0)
```

```fuga open=library size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      f (fn [] a)]
  (readback (f) 0.0))
```

Ebenso ein Volumen, das erst beim Rechnen kommt:

```fuga open=raster-signatures size=2x1
(let [v (generate (vox 2 1 1) (fn [p] 1.0))
      f (fn [] v)]
  (readback (f) 0.0))
```

Zeigt der Text das Volumen, meldet es schon der Prüfer, auch wo der Lauf das `readback` nie erreicht; einen Pool liest es zurück:

```fuga finding=E-GPU-18@1
(readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0)
```

```fuga finding=E-GPU-18@1
(if false (readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0) 0.0)
```

```fuga finding=W-HINWEIS-11@1 value=[],[]
(readback (pool Float :capacity 2) (list Float))
```

## Modell

```python
SMALLER = []              # functions(texture, k, node) -> the smaller texture that :scale k reads back (chapter 67)


def back(value, node, k=None):
    """What a readback gives for what g gave, with k behind :scale: the texel of a value with no dimension (GPU-51), of
    a pool its living elements (GPU-71). A texture gives an Image, which the model does not know; the stop shows its texels."""
    if k is not None and not (isinstance(value, Raster) and len(value.size) == 2):
        not_modelled('raster-signatures', f'readback in Zeile {node.line} mit :scale liest keine Textur')
    if isinstance(value, Raster) and not value.size:
        return value.texels[0]
    if isinstance(value, Raster) and len(value.size) == 2:
        for smaller in SMALLER if k is not None else ():
            value = smaller(value, k, node)
        not_modelled('library', f'readback in Zeile {node.line} gibt ein Image aus {show_value(value)}')
    if isinstance(value, Pool) and value.gpu:
        return Items(elements(value, node))
    not_modelled('raster-signatures', f'readback in Zeile {node.line} liest {show_value(value)}, ein Volumen oder einen Wert der CPU')


@rule('GPU-51')
def read_back_what_the_text_shows(facts):
    for node in facts.notes.get('readbacks', []):
        if shown(node.items[1], facts) == 2:
            leave_open(facts, 'library', f'readback in Zeile {node.line} gibt ein Image')
    return []
```
