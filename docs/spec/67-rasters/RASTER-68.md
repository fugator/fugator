---
type: rule
id: RASTER-68
title: "(rel k) hinter :size einer Island"
status: decided
diagnostic: E-GROESSE-02
decisions:
  - "[[ADR-0104]]"
---
# RASTER-68 `(rel k)` hinter `:size` einer Island

> Ein `(rel k)` hinter `:size` im Kopf einer Island ist `E-GROESSE-02`.

Satz S20 aus F7 ([[ADR-0104]], Karte 3; beantwortet [[NR-79]]). Die Island misst `(rel k)` an ihrem eigenen `:size` ([[RASTER-16]]), das es erst gäbe; auch die Bezugsgröße von `main` hilft dort nicht:

```fuga finding=E-GROESSE-02@1
(defisland bild :tick 60 :size (rel 0.5) :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-GROESSE-02@2 size=2x2
(defisland bild :tick 60
  :size (rel 0.5) :out [(n Int :init 0)] (send 1 -> n))
```

Ebenso, wo die Größe aus einem Raster kommt, das `(rel k)` misst:

```fuga finding=E-GROESSE-02@1
(defisland bild :tick 60 :size (size-of (generate (rel 1.0) (fn [p] 1.0))) :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-GROESSE-02@1
(defisland bild :tick 60 :size (|> (rel 1.0) (generate (fn [p] 1.0)) (size-of)) :out [(n Int :init 0)] (send 1 -> n))
```

Eine feste Größe geht ([[RASTER-67]]):

```fuga clean open=island-rasters
(defisland bild :tick 60 :size (pixels 2 2) :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

```python
def rel_at(value, facts):
    """The (rel k) that a size behind :size measures; None where it measures none."""
    source = size_source(value, facts)
    return source if source is not None and source.items[0].text == 'rel' else None


@rule('RASTER-68')
def rel_at_island(facts):
    for value in head_sizes(facts):
        if rel_at(value, facts) is not None:
            yield Finding('E-GROESSE-02', rel_at(value, facts).line, 'die Island misst (rel k) an ihrer Bezugsgröße, die :size erst nennen soll')
```
