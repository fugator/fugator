---
type: rule
id: SWAP-62
title: "Was flüchtig ist und keinen Platz findet"
status: proposed
implementation: "`swap` in [[69-swap]]: Was keinen Platz findet, kommt nicht in die Zellen der neuen Fassung, und was `transient` in [[SWAP-58]] nennt, zählt nicht als Verlust."
source: "nd-abschluss.md N2 bis N5, Schritt 6"
---
# SWAP-62 Was flüchtig ist und keinen Platz findet

> Flüchtiges beginnt neu.

Schritt 6, Satz 2. Es beginnt mit seinem Startwert, wie jede neue Zelle ([[SWAP-13]]), und der Swap braucht dafür keine Bestätigung. Hier heißt das Nachbild anders und rechnet auch anders; weder die Stelle noch der Inhalts-Hash ([[SWAP-60]]) findet es wieder:

```fuga finding=W-HINWEIS-39@4 value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[0.5;0.5],2x1[0.75;0.75] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [spur (+ (* 0.5 (prev spur (fill (rel 1.0) 0.0))) 0.5)]
  spur)
```

Was nicht flüchtig ist, behält daneben seinen Stand; `t` zählt weiter:

```fuga finding=W-HINWEIS-39@6 value=2x1[2.0;2.0],2x1[4.0;4.0],2x1[3.5;3.5] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  (+ s t))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      spur (+ (* 0.5 (prev spur (fill (rel 1.0) 0.0))) 0.5)]
  (+ spur t))
```

Ein `readback`, das neu beginnt, gibt im ersten Tick seinen Startwert ([[GPU-59]]):

```fuga clean value=0.0,3.0,3.0,0.5,8.0 size=2x1
(let [m (mean (fill (rel 1.0) 3.0) :else 0.0)]
  (readback m 0.0))
;; === swap 3
(let [summe (sum (fill (rel 1.0) 4.0))]
  (readback summe 0.5))
```
