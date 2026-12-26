---
type: rule
id: SWAP-63
title: "Ein Bild mit einem anderen Typ"
status: interpretation
source: "Auslegung von Schritt 4, Satz 4 (N2 bis N5) mit E17 Regel 3, Spalte „Flüchtig“, und N15 Punkt 4 in `nd-abschluss.md`: „Flüchtiges verliert, was nicht passt.“"
---
# SWAP-63 Ein Bild mit einem anderen Typ

> Hat eine Zelle auf der GPU in der neuen Fassung einen anderen Typ, beginnt sie neu.

Schritt 4 nimmt eine Zelle nur bei verträglichem Typ, „sonst entscheidet E17“ ([[SWAP-11]]). E17 Regel 3 sagt es für ein Feld eines Records: „Feldtyp geändert“ heißt bei Flüchtigem „Zelle beginnt neu“; für die Zelle als Ganzes sagt es kein Satz. Umgerechnet wird nicht: Zum Nachbild in `20b-hotswap-nachher` (N20.5) steht als Vorschlag „nie stillschweigend wandeln“, und kein Satz sagt etwas anderes. Das ist dieser Fall im Kleinen, aus einem grauen Nachbild wird ein farbiges:

```fuga clean value=1x1[1.0],1x1[2.0],1x1[0.0],1x1[0.0] size=1x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [s (prev s (fill (rel 1.0) (rgb 0.0 0.0 0.0)))]
  (luma s))
```

Ein Zuordnungshinweis ändert daran nichts, auch nicht für das Bild, das ein Draht in eine neue Definition bringt ([[SWAP-56]]):

```fuga clean value=1x1[1.0],1x1[2.0],1x1[0.0] size=1x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(Moved [main s] [main farbe])
(let [farbe (prev farbe (fill (rel 1.0) (rgb 0.0 0.0 0.0)))]
  (luma farbe))
```

```fuga clean value=1x1[1.0],1x1[1.0],1x1[1.0],1x1[0.5] size=1x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      rest (- s (prev s (fill (rel 1.0) 0.0)))]
  rest)
;; === swap 3
(Moved [main rest] [main rest g rest])
(defop g [(bild (Texture Color))] -> (Texture Float)
  (let [rest (luma (prev bild (fill (rel 1.0) (rgb 0.5 0.5 0.5))))] rest))
(let [s (+ (prev s (fill (rel 1.0) (rgb 0.0 0.0 0.0))) (fill (rel 1.0) (rgb 1.0 1.0 1.0)))
      rest (g s)]
  rest)
```

Das gilt auch für ein Bild mit einem Weg in die Logik ([[SWAP-59]]), aber dort ist es ein Verlust („Neubeginn wegen eines Typs, der sich nicht umrechnen lässt“, B1 Regel 2) und braucht `confirm`:

```fuga clean value=0.0,1.0,3.0,6.0 size=1x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (mean s :else 0.0) 0.0))]
  n)
;; === swap 2
(let [s (prev s (fill (rel 1.0) (rgb 0.0 0.0 0.0)))
      n (+ (prev n 0.0) (readback (mean (luma s) :else 0.0) 0.0))]
  n)
```

Auch ein `GpuValue` im Wert eines `fill` beginnt neu, statt das Modell anzuhalten:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[0.5;0.5] size=2x1
(fill (rel 1.0) (let [m (+ (prev m (mean (fill (rel 1.0) 0.0) :else 0.0)) 1.0)] m))
;; === swap 2
(fill (rel 1.0) (let [m (prev m (mean (fill (rel 1.0) (vec2 0.5 0.5)) :else (vec2 0.0 0.0)))] m.x))
```

Ändert der Swap die Definition eines Records, der im Texel steht, entscheidet E17 über jedes Feld; das kennt das Modell nicht (Kasten `shapes`):

```fuga clean open=shapes size=1x1 ticks=4
(defrecord Spur (hell Float))
(let [s (prev s (fill (rel 1.0) (Spur :hell 1.0)))]
  s)
;; === swap 2
(defrecord Spur (hell Float) (rest Float))
(let [s (prev s (fill (rel 1.0) (Spur :hell 1.0 :rest 0.0)))]
  s)
```

## Modell

```python
def fits_there(here, there, state, p):
    """Does a cell on the GPU have the same type in B, and stay there (SWAP-65)? Where a hole leaves the type open or the definition
    of a type in it changes, E17 decides (box shapes)."""
    if leaves_gpu(here, there, state.get(here), p):
        return False
    ta, tb = cell_type(here, p.a), cell_type(there, p.b)
    if None in (ta, tb) or ta == tb or ANY.name in ta or ANY.name in tb:
        type_stays(p, here, there)
        return True
    return False
```
