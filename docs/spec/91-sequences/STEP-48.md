---
type: rule
id: STEP-48
title: "Ein neues Muster hinter der Stelle"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`names_known` in [[STEP-35]]"
---
# STEP-48 Ein neues Muster hinter der Stelle

> Bindet in der neuen Fassung ein Muster um den laufenden Schritt einen Namen, den die alte dort nicht bindet, ist die Stelle des laufenden ein Verlust.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S35. Den Gegenstand rechnete der Ablauf, als er ankam, und ob er heute noch auf das Muster passt, weiß niemand. Ohne Bestätigung läuft die alte Fassung weiter:

```fuga clean effects=-,-,-,1->p,-
(sequence (wait 0.05) (send 1 -> p))
;; === swap 1
(sequence (match (Some 5) ((Some x) (do (wait 0.05) (send x -> p))) ((None) (nothing))))
```

```fuga clean effects=-,-,-,-,5->p,-
(sequence (wait 0.05) (send 1 -> p))
;; === swap 1 confirm
(sequence (match (Some 5) ((Some x) (do (wait 0.05) (send x -> p))) ((None) (nothing))))
```

Hielt die alte Fassung den Namen schon, geht er mit seinem Wert über:

```fuga clean effects=-,-,-,5->p;1->p,-
(sequence (match (Some 5) ((Some x) (do (wait 0.05) (send x -> p))) ((None) (nothing))))
;; === swap 1
(sequence (match (Some 6) ((Some x) (do (wait 0.05) (send x -> p) (send 1 -> p))) ((None) (nothing))))
```
