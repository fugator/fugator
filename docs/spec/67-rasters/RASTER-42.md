---
type: rule
id: RASTER-42
title: "Die Randregel gilt je Lesezugriff"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# RASTER-42 Die Randregel gilt je Lesezugriff

> Jeder Lesezugriff auf ein Raster hat eine Randregel: `:edge :clamp`, das ohne Angabe gilt, `:zero`, `:wrap` oder `:mirror`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Randregel pro Lesezugriff: `:edge :clamp` (Standard), `:zero`, `:wrap`, `:mirror`.“, mit der Quelle E9 Regel 3. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E9 Regel 3, wörtlich ([[ADR-0058]], Z1.21). In den Beispielen zu den Randregeln ist `r` das Volumen `[10 20 30]` aus dem Dokument, 3 × 1 × 1 groß; `texel` liest es an einer Lage aus `ivec3`. Ohne `:edge` gilt `:clamp`:

```fuga clean value=gpu[10]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0)))
```

```fuga clean value=gpu[0]
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0) :edge :zero))
```

Eine andere Randregel kennen die Typen nicht:

```fuga clean open=raster-signatures
(let [r (generate (vox 3 1 1) (fn [p] (* 10 (+ p.px.x 1))))]
  (texel r (ivec3 -1 0 0) :edge :frei))
```

Was ein Texel ist, der in jeder Richtung liegt, zählt die Zeilenfolge ([[RASTER-55]]): Im Würfel 2 × 2 × 2 mit `x + 2y + 4z` liegt bei (1, 1, 1) die 7 und bei (1, 0, 1) die 5:

```fuga clean value=gpu[7]
(let [w (generate (vox 2 2 2) (fn [p] (+ p.px.x (+ (* 2 p.px.y) (* 4 p.px.z)))))]
  (texel w (ivec3 1 1 1)))
```

```fuga clean value=gpu[5]
(let [w (generate (vox 2 2 2) (fn [p] (+ p.px.x (+ (* 2 p.px.y) (* 4 p.px.z)))))]
  (texel w (ivec3 1 0 1)))
```

Ein Volumen aus einem Texel liest außerhalb mit `:zero` die Null:

```fuga clean value=gpu[0]
(texel (generate (vox 1 1 1) (fn [p] 7)) (ivec3 1 0 0) :edge :zero)
```

## Modell

```python
def edge_of(options, node):
    """The edge rule of a reading: :clamp without :edge."""
    edge = text_of(options[':edge']) if ':edge' in options else ':clamp'
    if edge not in EDGES:
        not_modelled('raster-signatures', f'die Randregel {edge} in Zeile {node.line}')
    return edge


def texel_at(r, place, edge, run=None):
    """The texel of a raster at a place; outside the raster as the edge rule says, None from it meaning the neutral value
    (neutral in RASTER-69). A raster of cases is read as it is; only a texel with 16 bits stops (known_texels)."""
    if not (r.texels and isinstance(r.texels[0], Case)):
        known_texels(r, f'texel und sample mit der Randregel {edge}')
    index, step = 0, 1
    for i, n in zip(place, r.size):
        j = EDGES[edge](i, n)
        if j is None:
            return neutral(r, run)
        index, step = index + j * step, step * n
    return r.texels[index]
```
