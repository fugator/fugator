---
type: rule
id: DEVICE-105
title: "Beim Verschwinden zählt nichts als Nachricht"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`deliver` in [[72-sources]] zählt nur, was eine Zeile mit einem Wert liefert"
---
# DEVICE-105 Beim Verschwinden zählt nichts als Nachricht

> Was ein Gerät beim Verschwinden liefert, zählt für `ready?` und `age` nicht.

Satz N105 ([[ADR-0124]]). Sonst wäre ein Mikrofon, das nie etwas sagte, nach dem Ausstecken `ready?`.

```fuga clean value=false,false,false
(AudioIn mic)
(ready? mic)
;; @ 1 mic :gone
```
