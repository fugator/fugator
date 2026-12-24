---
type: rule
id: NATIVE-35
title: "`:pure` neben Zustand"
status: decided
diagnostic: E-REIN-06
implementation: "[[PURE-19]] an dem `defop`, den `natives_read` in [[89-native]] aus dem `defnative` macht"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-35 `:pure` neben Zustand

> `:pure` neben `:state :opaque` ist `E-REIN-06` an der Definition.

Satz N35 zu W2 ([[ADR-0131]]). [[PURE-43]] nennt `:pure` am `defnative` eine geprüfte Zusage, und in den fremden Code kann Fugator nicht hineinsehen. Geprüft wird darum gegen die anderen Angaben, wie der Körper eines `defop` unter `:pure` ([[PURE-19]]). Dass der Code sich daran hält, nimmt [[AN-01]] an.

```fuga finding=E-REIN-06@1 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :pure :state :opaque)
1
```

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f"
  :pure)
1
```

Ein `defop` mit `:pure`, der einen mit Zustand aufruft, bekommt den Befund am Aufruf:

```fuga finding=E-REIN-06@4 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :state :opaque)
(defop g [(x Float)] -> Float :pure
  (f x))
1
```
