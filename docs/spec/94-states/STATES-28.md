---
type: rule
id: STATES-28
title: "Der Name einer Gruppe"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# STATES-28 Der Name einer Gruppe

> Für den Swap heißt eine Gruppe nach ihrem Muster wie der Zweig eines `match` nach seinem Fall.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2), zu R4. Ein neuer Pfeil ändert keine Zelle: Mitten in Rot kommt einer dazu, und Rot läuft mit seiner Zeit weiter ([[SWAP-18]]).

```fuga clean value=1,1,1,1,2,2,1
(defenum Ampel (Rot) (Gruen))
(let [a (states (Rot) ((Rot) (to (Gruen) :after 0.0666)) ((Gruen) (to (Rot) :after 0.0333)))]
  (match a ((Rot) 1) ((Gruen) 2)))
;; === swap 2
(defenum Ampel (Rot) (Gruen))
(let [n 3
      a (states (Rot)
          (_ (to (Rot) :when (> n 3)))
          ((Rot) (to (Gruen) :after 0.0666)) ((Gruen) (to (Rot) :after 0.0333)))]
  (match a ((Rot) 1) ((Gruen) 2)))
```

Was hinter den Zeilen einer Gruppe steht, bleibt bei ihr, auch wenn die Gruppen ihre Plätze tauschen ([[SWAP-09]]). In `(A)` zählt die Zeit zwei Ticks und geht nach dem Swap weiter:

```fuga clean value=1,1,1,1,2
(defenum Z (A) (B))
(match (states (A)
         ((A) (to (B) :when (> (time-true true) (seconds 0.05))))
         ((B) (to (A) :when (> (time-true true) (seconds 0.05)))))
  ((A) 1) ((B) 2))
;; === swap 2
(defenum Z (A) (B))
(match (states (A)
         ((B) (to (A) :when (> (time-true true) (seconds 0.05))))
         ((A) (to (B) :when (> (time-true true) (seconds 0.05)))))
  ((A) 1) ((B) 2))
```

Fehlt eine Gruppe mit Zustand in der neuen Fassung, geht er verloren, und der Swap braucht eine Bestätigung ([[SWAP-12]]); eine ohne Zustand darf weg:

```fuga clean value=1,1,1,2,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when (> (time-true true) (seconds 0.034))))) ((A) 1) ((B) 2))
;; === swap 2
(defenum Z (A) (B))
(match (states (A) ((B) (to (B) :when false))) ((A) 1) ((B) 2))
```

```fuga clean value=1,1,1,1,1
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :after 0.05)) ((B) (to (A) :when false))) ((A) 1) ((B) 2))
;; === swap 2
(defenum Z (A) (B))
(match (states (A) ((B) (to (B) :when false))) ((A) 1) ((B) 2))
```

Auch ein Zuordnungshinweis nennt sie so ([[SWAP-41]]). Aus zwei Zählern in `(A)` werden zwei mit neuen Namen und neuem Schritt; `m` zählt von den zwölf weiter, bei denen `l` stand, und `o` von den zwei von `k`:

```fuga clean value=1,1,1,1 effects=-,-,17->p;9->q,22->p;16->q
(defenum Z (A) (B))
(let [s (states (A)
          ((A) (to (B) :when (let [k (+ (prev k 0) 1) l (+ (prev l 10) 1)] (> (+ k l) 99)))))]
  (match s ((A) 1) ((B) 2)))
;; === swap 2
(Moved [main s (A) l] [main s (A) m])
(Moved [main s (A) k] [main s (A) o])
(defenum Z (A) (B))
(let [s (states (A)
          ((A) (to (B) :when (let [m (+ (prev m 0) 5)
                                   o (+ (prev o 0) 7)]
                               (do (send m -> p) (send o -> q) false)))))]
  (match s ((A) 1) ((B) 2)))
```

Stehen zwei `states` ohne Namen nebeneinander, behält jedes, was in ihm steht, auch wenn im ersten ein `prev` dazukommt ([[SWAP-20]]). Das neue liest seinen Startwert null, und das zweite `states` liest nach dem Swap seine 20 weiter:

```fuga finding=W-ZUSTAND-03@4,W-ZUSTAND-03@5,W-ZUSTAND-03@10,W-ZUSTAND-03@10,W-ZUSTAND-03@11 value=0,0,0,0 effects=0->p;0->q,1->p;10->q,2->p;20->q,9006->p;60->q
(defenum Z (A) (B))
(defop f [(z Z)] -> Int 0)
(let [n (+ (prev n 0) 1)]
  (+ (f (states (A) ((A) (to (B) :when (do (send (prev (* 1 n) 0) -> p) false)))))
     (f (states (A) ((A) (to (B) :when (do (send (prev (* 10 n) 0) -> q) false)))))))
;; === swap 2
(defenum Z (A) (B))
(defop f [(z Z)] -> Int 0)
(let [n (+ (prev n 0) 1)]
  (+ (f (states (A) ((A) (to (B) :when (do (send (+ (prev (* 2 n) 0) (* 1000 (prev (* 3 n) 0))) -> p) false)))))
     (f (states (A) ((A) (to (B) :when (do (send (prev (* 20 n) 0) -> q) false)))))))
```

## Modell

```python
LABELLED['states'] = lambda node, i: i >= len(node.items) - len(states_parts(node)[2])
HOLDING.append('states')
```
