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

## Modell

```python
LABELLED['states'] = lambda node, i: i >= len(node.items) - len(states_parts(node)[2])
HOLDING.append('states')
```
