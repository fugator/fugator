---
type: rule
id: RASTER-24
title: "Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# RASTER-24 Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck

> Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck in diesem Tick.

Satz N23 zu P8, Karte 10 ([[ADR-0058]]). Im Dokument kommt `a` aus `(rel (control zoom))` und `b` aus `(rel 1.0)`; bei zoom 0.5 hat `(+ a b)` keinen Wert. Hier wechselt `k` im zweiten Tick: Im ersten haben beide Raster die Größe 2 × 1, im zweiten hat das erste 1 × 1. Was ein Ausdruck ist, der scheitert, kennt das Modell nicht (Kasten `failure` in [[50-fn]]):

```fuga clean value=2x1[3.0;3.0] ticks=1 size=4x2
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 0.25)]
  (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 2.0))))
```

```fuga clean open=failure ticks=2 size=4x2
(let [t (+ (prev t 0) 1)
      k (if (< t 2) 0.5 0.25)]
  (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 2.0))))
```

Trifft ein Raster aus einer Zelle auf eines derselben Dimension und anderer Größe, scheitert der Ausdruck ebenso; ohne Swap ändert sich seine Größe in der Zelle nur mit der Bezugsgröße ([[RASTER-76]]). Schreibt der Text in eine Zelle ein Raster anderer Dimension als ihr Startwert, sieht der Prüfer zwei Raster, deren Typen er nicht kennt, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures ticks=2 size=2x1
(let [v (generate (vox 2 1 1) (fn [p] 1.0))
      r (prev v (generate (rel 1.0) (fn [p] 2.0)))]
  (+ r (generate (rel 1.0) (fn [p] 1.0))))
```

## Modell

```python
def common_size(rasters, what):
    """The size over which a texel operator computes: that of its rasters with dimensions. Where two differ, the
    expression fails, also where one of them comes from a cell (RASTER-76)."""
    sized = [r for r in rasters if r.size]
    if len({r.size for r in sized}) > 1:
        not_modelled('failure', f'{what} über Raster verschiedener Größe')
    return sized[0].size if sized else ()
```
