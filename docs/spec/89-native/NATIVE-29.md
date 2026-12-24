---
type: rule
id: NATIVE-29
title: "Ohne `:total`"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-29 Ohne `:total`

> Ohne `:total` kann ein mit `defnative` erklärter Operator scheitern.

Satz N29 zu P7 ([[ADR-0131]]), aus `ne-abschluss.md` 3: „native Operatoren können scheitern, wenn sie es nicht ausschließen“. `:total` schließt es aus. Was gilt, wenn ein Ausdruck scheitert, gehört zu den Fehlern (Kasten `failure` in [[20-expressions]]).

```fuga clean open=native-code
(defnative teile [(x Float) (y Float)] -> Float
  :crate "fugator-test" :symbol "teile")
(teile 1.0 0.0)
```
