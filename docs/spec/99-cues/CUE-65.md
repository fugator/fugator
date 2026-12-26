---
type: rule
id: CUE-65
title: "Was ausfällt, steht am Pult"
status: proposed
decisions:
  - "[[ADR-0177]]"
implementation: "Meldungen des Hosts zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]])"
---
# CUE-65 Was ausfällt, steht am Pult

> Der Host meldet am Pult mit seiner Zeile jeden Wert, der bei einem `Go`, einem Swap, einem Regler oder einer Aktion so ausfällt.

Satz N4 ([[ADR-0177]]), die Antwort auf [[NR-238]]: Der Cue läuft, und wer am Pult sitzt, sieht, was an ihm fehlt. Dazu gehört auch ein `:default` oder eine Grenze von `:range`, die fehlt, wenn ein `Go` oder ein Regler sie braucht, und eine Zahl, die ein `Send` nicht loswird. Hier ist es die Zeile 2:

```fuga clean value=0.25,0.25,0.25
(Control w :default 0.25)
(Cues M (Cue 1 :set {w (/ 0.0 0.0)}))
(control w)
;; @ 0 (Go M)
```
