---
type: rule
id: LAG-30
title: "Ohne eigenen Rückstand"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`paced` in [[68-lag]]: Ohne eine Zeile `:stands` beginnt jeder Tick, wenn er fällig ist"
---
# LAG-30 Ohne eigenen Rückstand

> `run` und das Nachspielen einer Aufnahme haben keinen Rückstand von sich aus; sie rechnen jeden Tick, den das Drehbuch nicht ausfallen lässt.

Satz D3 ([[ADR-0181]]). Wer einen Film rechnen lässt, bekommt jedes Bild, gleich wie lange es dauert. Auch das Modell rechnet so: Ohne eine Zeile mit `:stands` fällt kein Tick aus.

```fuga clean value=0,1,2,3
(round-int (* 60.0 (seconds now)))
```
