---
type: rule
id: LETTER-45
title: "Eine Zeile ohne Text"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "kein eigener Code: Was mit einem Aufruf geschieht, der scheitert, rechnet das Modell nicht (Kasten `failure`)"
---
# LETTER-45 Eine Zeile ohne Text

> Hat `s` keinen Wert, ist `(hud b s)` das Bild `b`.

Satz N45 zu P8 ([[ADR-0161]]), nach der Entscheidung vom 02.12.2026 (`ne-abschluss.md` 5.2b, Präzisierung 10). Ein Fehler in dieser Zeile hält das Bild nicht an: Mit drei Namen und dem fünften gäbe es `b` ohne Zeile und ohne Feld. Das Modell hält an, wo der Aufruf scheitert:

```fuga clean open=failure size=4x2
(let [namen ["Anna" "Ben" "Cem"]]
  (hud (text "a") (at! namen 5)))
```
