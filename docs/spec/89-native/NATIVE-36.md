---
type: rule
id: NATIVE-36
title: "Ohne Zustand rein"
status: decided
implementation: "[[PURE-39]] und [[DEFOP-19]] an dem `defop`, den `natives_read` in [[89-native]] aus dem `defnative` macht"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-36 Ohne Zustand rein

> Ohne `:state :opaque` ist ein mit `defnative` erklärter Operator rein.

Satz N36 zu W2 ([[ADR-0131]]). Eine Wirkung hat er nicht ([[NATIVE-39]]), also bleibt nur der Zustand ([[PURE-05]]). `:pure` muss dafür nicht dastehen, denn „Ob ein Operator rein und ob er umgebungsfrei ist, leitet der Compiler ab.“ ([[PURE-39]]). Er darf stehen, wo Reinheit verlangt ist: unter `:pure`, in einem `fn`, im Startwert eines `prev`:

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(defop g [(x Float)] -> Float :pure (f x))
(let [h (fn [x] (f x))
      a (prev a (g (h 1.0)))]
  a)
```
