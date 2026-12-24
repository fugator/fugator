---
type: rule
id: NATIVE-38
title: "Der Code passt nicht"
status: decided
implementation: "keiner: Welchen Code Fugator hat, weiß das Modell nicht; `E-NATIV-01` meldet es nie (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-38 Der Code passt nicht

> Passt der Code eines `defnative` nicht zu seiner Signatur, ist es `E-NATIV-01` an der Definition.

Satz N38 zu P8 ([[ADR-0131]]). Die Signatur ist Fuga und sagt, was der Operator nimmt und gibt; gibt der Code etwas anderes, gibt es ihn für Fugator nicht. Wie Fugator beides vergleicht und welche Typen eine Crate oder eine WASM-Datei hat, kommt mit der Engine.

```fuga clean open=native-code
(defnative laenge [(x String)] -> Float
  :crate "fugator-test" :symbol "nimmt_eine_zahl")
(laenge "Fuga")
```
