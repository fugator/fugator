---
type: rule
id: NATIVE-37
title: "Der Code fehlt"
status: decided
implementation: "keiner: Welchen Code Fugator hat, weiß das Modell nicht; `E-NATIV-01` meldet es nie (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-37 Der Code fehlt

> Hat Fugator den Code eines `defnative` nicht, ist es `E-NATIV-01` an der Definition.

Satz N37 zu P8 ([[ADR-0131]]). Der Fehler steht einmal da, nicht an jedem Aufruf. Beim Entwickeln startet das Programm trotzdem, und was den Operator braucht, wartet (`ne-abschluss.md` 6.1b, G3).

Im ersten Bau bringt nur Fugator selbst native Operatoren mit ([[ADR-0131]], Satz N48); jeder andere `defnative` bekommt diesen Fehler. Welchen Code Fugator hat, weiß das Modell nicht. Es lässt die Stelle offen, auch wenn niemand den Operator aufruft (Kasten `native-code` in [[89-native]]):

```fuga clean open=native-code
(defnative barcode [(n Int)] -> Int
  :wasm "plugins/barcode.wasm" :export "detect")
1
```
