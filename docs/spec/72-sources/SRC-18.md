---
type: rule
id: SRC-18
title: ":owner ändert nichts am Rechnen"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`option_stops` in [[72-sources]] kennt `:owner` mit einem Schlüsselwort dahinter, und `control_value` liest es nicht"
---
# SRC-18 `:owner` ändert nichts am Rechnen

> `:owner` ändert nichts an dem, was ein Programm rechnet.

Aus P5 ([[ADR-0090]]), als Satz N18: Wer ein Control bewegen darf, sagt NK; die Show-Engine rechnet Controls, und wer sie bedient, gehört ihr ([[PORT-24]]). Hinter `:owner` steht ein Schlüsselwort; eine andere Form, etwa der Name `betreiber` im alten 12-kunde, hält am Kasten `library` an.

```fuga clean value=0.5,0.5,0.5
(Control farbe :default 0.5 :owner :painter)
(control farbe)
```

```fuga open=library
(Control farbe :default 0.5 :owner betreiber)
(control farbe)
```
