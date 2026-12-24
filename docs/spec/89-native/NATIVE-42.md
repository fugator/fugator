---
type: rule
id: NATIVE-42
title: "Nach einem Reset"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-42 Nach einem Reset

> Nach einem Reset gibt eine Instanz eines Operators mit `:deterministic` auf dieselben Eingaben dieselben Werte wie eine neu angelegte.

Satz N42 zu P8 ([[ADR-0131]]). [[RESET-02]] sagt, dass auch der Zustand in nativen Operatoren neu beginnt; dieser Satz sagt, woran man es sieht. Ob der Operator dafür seinen Speicher leert oder Fugator ihn freigibt und neu anlegt, ist gleich. An einem Operator ohne `:deterministic` lässt es sich nicht prüfen, denn schon zwei neue Instanzen dürfen verschieden rechnen.

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque :deterministic)
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 5) (fluss 1.0)))
```
