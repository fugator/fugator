---
type: rule
id: GPU-73
title: "Ein Volumen kommt nicht zurück"
status: proposed
diagnostic: E-GPU-18
decisions:
  - "[[ADR-0129]]"
---
# GPU-73 Ein Volumen kommt nicht zurück

> `readback` eines Volumens ist `E-GPU-18`.

Satz N5 ([[ADR-0129]]), Karte zu [[NR-78]]: „Ein ganzes Volumen bleibt ein Fehler.“ Der Ausweg in der Meldung ist ein Aggregat oder eine Textur, die eine Schicht des Volumens liest:

```fuga finding=E-GPU-18@1
(readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0)
```

```fuga clean value=0.0,1.0
(readback (mean (generate (vox 2 1 1) (fn [p] 1.0)) :else 0.0) 0.0)
```

Auch wo der Lauf das `readback` nie erreicht ([[IF-03]]):

```fuga finding=E-GPU-18@1
(if false (readback (generate (vox 2 1 1) (fn [p] 1.0)) 0.0) 0.0)
```

Eine Schicht als Textur kommt zurück wie jede Textur ([[GPU-51]], [[GPU-60]]):

```fuga finding=W-HINWEIS-11@3 open=library
(let [v (generate (vox 2 1 4) (fn [p] 1.0))
      s (generate (pixels 2 1) (fn [p] (texel v (ivec3 p.px.x p.px.y 2))))]
  (readback s 0.0))
```

Zeigt der Text das Volumen nicht, kennen es nur die Typen der Raster, und das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga open=raster-signatures
(let [v (generate (vox 2 1 1) (fn [p] 1.0))
      f (fn [] v)]
  (readback (f) 0.0))
```

## Modell

```python
@rule('GPU-73')
def volume_read_back(facts):
    for node in facts.notes.get('readbacks', []):
        if shown(node.items[1], facts) == 3:
            yield Finding('E-GPU-18', node.line, 'ein Volumen kommt nicht zurück; ein Aggregat oder eine Textur mit einer Schicht')
```
