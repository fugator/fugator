---
type: rule
id: NATIVE-28
title: "Ohne `:deterministic`"
status: decided
implementation: "`native_options` in [[89-native]] liest die Angabe, [[NATIVE-33]] fragt danach"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-28 Ohne `:deterministic`

> Ohne `:deterministic` gilt ein mit `defnative` erklärter Operator als nicht deterministisch.

Satz N28 zu P7 ([[ADR-0131]]). `:deterministic` sagt: Dieselben Eingaben, bei einem mit Zustand vom Anlegen an, geben auf jedem Rechner dieselben Bits. Ohne die Angabe darf er in keiner exakten Island stehen ([[NATIVE-33]]), und die Zusage, dass Stehenlassen nichts ändert, nimmt ihn aus ([[ZS-30]]).

Neben `:pure` steht sie nicht umsonst: Rein heißt ohne Zustand und ohne Wirkung ([[PURE-05]]), und ein reiner Operator kann trotzdem auf zwei Rechnern im letzten Bit verschieden rechnen.

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure)
(rausche 1.0)
```
