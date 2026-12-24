---
type: rule
id: NATIVE-45
title: "Was ein Swap verlieren darf"
status: decided
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-45 Was ein Swap verlieren darf

> Für den Verlust bei einem Swap zählt eine Instanz wie eine Zelle auf der CPU, mit `:domain :gpu` wie eine auf der GPU.

Satz N45 zu P9 ([[ADR-0131]]). Nach [[SWAP-12]] braucht eine Bestätigung, was nicht flüchtig ist, und was flüchtig ist, folgt dem Typ der Zelle (B1 Regel 1). Eine Instanz hat keinen, denn hineinsehen kann niemand; darum entscheidet, wo sie rechnet. Auf der CPU ist sie nicht flüchtig, auf der GPU ist sie es, mit denselben Ausnahmen wie jede Zelle dort (Kasten `gpu-state` in [[69-swap]]).

Dieser Swap braucht eine Bestätigung; stünde an `fluss` auch `:domain :gpu`, bräuchte er keine:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(fluss 1.0)
;; === swap 3
1.0
```
