---
type: rule
id: NATIVE-01
title: "`delay` ist ein nativer Operator"
status: decided
implementation: "`step_delay` in [[NATIVE-06]]"
source: "kern 4.1 Nr. 9"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-01 `delay` ist ein nativer Operator

> Lange Verzögerungen über den nativen Operator `delay`.

Aus `kern.md` 4.1 Nr. 9, wörtlich ([[ADR-0131]], Satz N1). Einen Tick zurück geht `prev`, ein paar Ticks `history` ([[STATE-29]]); `delay` geht eine Zeit zurück. Was es gibt, sagen [[NATIVE-06]] bis [[NATIVE-11]].

„Nativ“ heißt hier: Fugator bringt `delay` mit und darf es bauen, wie es will. Wo eine Regel von einem nativen Operator spricht, zählt es als einer, so je Element auf der GPU ([[GPU-35]]). Sein Zustand ist aber kein fremder Speicher, sondern ein gewöhnlicher Wert ([[NATIVE-09]]), und was nur für Operatoren gilt, die mit `defnative` erklärt sind, gilt für `delay` nicht: Es darf in einer exakten Island stehen, und es überlebt einen Neustart mit `:resume`.

```fuga clean value=1,1,1,1,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (delay t 0.05))
```

```fuga clean value=0,1,1,1,1,2,3,4
(defisland welt :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (delay t 0.05) -> n)))
(port welt n)
```
