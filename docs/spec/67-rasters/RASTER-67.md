---
type: rule
id: RASTER-67
title: "Hinter :size eine Größe mit zwei Achsen"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0104]]"
---
# RASTER-67 Hinter `:size` eine Größe mit zwei Achsen

> Hinter `:size` im Kopf einer Island und an einem `Test` steht eine Größe mit zwei Achsen.

Satz S19 aus F7 ([[ADR-0104]], Karte 3, „A: (pixels 640 360)“; beantwortet [[NR-79]]). Was dort sonst steht, hat nicht den Typ, den `:size` erwartet; den Code gibt [[TYPE-04]], wo keine andere Regel einen nennt. Eine Liste ist eine Liste ([[COLL-05]]), ein Volumen hat drei Achsen:

```fuga finding=E-TYP-09@1
(defisland bild :tick 60 :size [640 360] :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-TYP-09@1
(defisland bild :tick 60 :size (vox 2 2 2) :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-TYP-09@1
(defisland bild :tick 60 :size 640 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-TYP-09@2
(defisland bild :tick 60
  :size "640x360" :out [(n Int :init 0)] (send 1 -> n))
```

So geschrieben ist es gültig. Die Bezugsgröße einer Island außer `main` kennt das Modell nicht, und an einer Größe hinter `:size` hält es an (Kasten `island-rasters` in [[67-rasters]]):

```fuga clean open=island-rasters
(defisland bild :tick 60 :size (pixels 640 360) :out [(n Int :init 0)] (send 1 -> n))
```

Was darin steht, liest der Prüfer wie jeden Ausdruck, hier ein `if` ohne zweiten Zweig ([[IF-01]]):

```fuga finding=E-FORM-02@1 open=island-rasters
(defisland bild :tick 60 :size (pixels 640 (if true 360)) :out [(n Int :init 0)] (send 1 -> n))
```

Die Form `Test` gehört zur Bibliothek, die das Modell nicht kennt ([[73-library]]); dort hält es vorher an, wie in `projekt/tests/szenen.fuga` des Korpus:

```fuga clean open=library
(Test zeigt :ticks 60 :size [640 360] :run (fn [] 1.0))
```

## Modell

```python
def no_size(value):
    """A literal, which is never a size: a number, a string, true or false, a keyword, a list or a map in brackets."""
    return (is_number(value) or is_string(value) or is_bool(value) or is_keyword(value)
            or isinstance(value, Seq) and value.open in '[{')


def no_size_at(value, facts):
    """Is this, behind :size at the head of an island, no size with two axes?"""
    source = size_source(value, facts)
    return no_size(value) or source is not None and source.items[0].text == 'vox'


@rule('RASTER-67')
def size_at_island(facts):
    for value in head_sizes(facts):
        if no_size_at(value, facts):
            yield Finding('E-TYP-09', value.line, f'hinter :size steht eine Größe mit zwei Achsen, etwa (pixels 640 360), nicht {text_of(value)}')
```
