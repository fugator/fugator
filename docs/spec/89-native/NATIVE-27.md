---
type: rule
id: NATIVE-27
title: "Ohne `:snapshot`"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-27 Ohne `:snapshot`

> Ohne `:snapshot` lässt sich der Zustand eines mit `defnative` erklärten Operators nicht sichern.

Satz N27 zu P7 ([[ADR-0131]]). `:snapshot` sagt, dass Fugator seinen Stand sichern und später wiederherstellen kann ([[NATIVE-43]]). Was ohne die Angabe nicht geht: in einer exakten Island stehen ([[NATIVE-34]]), nach einem Neustart weiterrechnen ([[NATIVE-46]]) und nach einem Abbruch beim ersten Versuch mit dem letzten Stand beginnen ([[NATIVE-04]]).

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
```

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque :snapshot)
(fluss 1.0)
```
