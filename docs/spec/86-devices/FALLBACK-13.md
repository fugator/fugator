---
type: rule
id: FALLBACK-13
title: "Alle Noten aus"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "noch keine: Das Modell zeigt, was ein Programm sendet, nicht was auf dem Synthesizer klingt"
---
# FALLBACK-13 Alle Noten aus

> Sendet eine Island an ein Gerät der Art `MidiOut` und rechnet sie eine Sekunde lang nicht, oder fehlt ihrem `send` so lange der Wert, endet dort jede gehaltene Note.

Satz S14m zu P14 ([[ADR-0125]]). Eine Note, die ein `NoteOn` begann, klingt, bis ein `NoteOff` kommt; bleibt es wegen eines Fehlers aus, klingt sie sonst weiter. `ne-abschluss.md` 6.3 Punkt 7 sagt „nach kurzer Zeit "alle Noten aus"“ und nennt keine Zahl; die Sekunde ist neu.

```fuga finding=W-HINWEIS-30@3 value=(),_,_
(MidiOut synth :device "K3")
(let [n (+ (prev n 0) 1)]
  (send (if (= n 1) (NoteOn 60 0.5) (raise "kaputt")) -> synth))
```

Von Hand: Der Ton beginnt in Tick 0, und danach fehlt dem `send` in jedem Tick der Wert. Eine Sekunde nach Tick 0 endet der Ton. Sendet eine Island nur nichts, weil gerade nichts zu spielen ist, fehlt kein Wert, und eine lange Note klingt weiter.
