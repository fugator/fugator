---
type: rule
id: RASTER-64
title: "Ein defop, den keine Island aufruft"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-64 Ein `defop`, den keine Island aufruft

> Ruft keine Island ein `defop` auf, meldet der Prüfer an seinem Körper kein `E-GROESSE-02`.

Satz S16 aus F6 ([[ADR-0104]], Karte 2; beantwortet [[NR-06]]). Eine Bibliothek ohne Island geht, auch wenn nichts ihre Operatoren aufruft und niemand eine Größe nennt:

```fuga clean
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))
1.0
```

```fuga clean
(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))
1.0
```

Ebenso in einem Modul, das das Wurzelmodul benutzt, ohne den Operator aufzurufen:

```fuga clean
(module haupt)
(use pinsel)
1.0
;; ---
(module pinsel)
(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))
```

Ruft `main` ihn auf, misst er an `main` ([[RASTER-62]], [[RASTER-63]]):

```fuga finding=E-GROESSE-02@1
(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))
(g 1.0)
```

## Modell

```python
READ_ELSEWHERE = []       # functions(node, facts) -> True for what stands in a declaration and computes only where something reads it (chapter 95)


def measured_at_main(node, facts):
    """Is this (rel k) or target measured at the reference size of main: does main reach it, and no other island?"""
    return not in_other_island(node, facts) and not in_uncalled_defop(node, facts) and not any(read(node, facts) for read in READ_ELSEWHERE)
```
