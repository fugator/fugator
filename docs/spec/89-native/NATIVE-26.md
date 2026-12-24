---
type: rule
id: NATIVE-26
title: "Ohne `:state :opaque`"
status: decided
implementation: "`native_state` in [[89-native]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-26 Ohne `:state :opaque`

> Ohne `:state :opaque` hat ein mit `defnative` erklärter Operator keinen Zustand.

Satz N26 zu P7 ([[ADR-0131]]); „Er“ heißt dort der Operator, der mit `defnative` erklärt ist. Ein `fn` darf ihn aufrufen:

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(let [g (fn [x] (f x))] (g 1.0))
```

Mit der Angabe hat er nativen Zustand ([[PURE-01]]), und es ist `E-REIN-01` ([[FN-13]]):

```fuga finding=E-REIN-01@3 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :state :opaque)
(let [g (fn [x] (f x))] (g 1.0))
```

Ob er sich doch etwas merkt, sieht niemand; dass er es nicht tut, nimmt [[AN-01]] an.
