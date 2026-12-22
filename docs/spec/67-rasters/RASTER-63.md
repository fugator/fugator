---
type: rule
id: RASTER-63
title: "Ohne Bezugsgröße der rufenden Island ein Fehler im Körper"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-GROESSE-02
implementation: "`rel_without_size` in [[RASTER-17]] und `target_without_size` in [[DRAW-22]] melden an der Zeile im Körper, wo `main` den `defop` aufruft ([[RASTER-64]])."
---
# RASTER-63 Ohne Bezugsgröße der rufenden Island ein Fehler im Körper

> Hat diese Island keine Bezugsgröße, ist es `E-GROESSE-02` in der Zeile im Körper des `defop`.

Satz S15 aus F6 ([[ADR-0104]], Karte 2; beantwortet [[NR-06]]). Der Befund steht an der Zeile des `draw-strokes` oder des `(rel k)` im Körper, nicht am Aufruf; an den Aufruf rückt ein Befund nur, wo ein Satz es sagt, wie [[GPU-23]] für einen GPU-Körper. `main` hat im Beispiel ohne `size=` keine Bezugsgröße ([[RASTER-15]]):

```fuga finding=E-GROESSE-02@2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))
(striche (list Spur))
```

```fuga finding=E-GROESSE-02@7
(module haupt)
(use pinsel)
(striche (list Spur))
;; ---
(module pinsel)
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))
```

Mit einer Bezugsgröße ist es gültig:

```fuga clean value=1.0 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))
(striche (list Spur))
```
