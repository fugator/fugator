---
type: rule
id: TYPE-07
title: "Was vom Loch abhängt"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen (Kasten `signatures` in [[20-expressions]])"
---
# TYPE-07 Was vom Loch abhängt

> Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.

Bestätigt als Z9 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F3: "wo keiner erwartet wird, ist der Typ unbekannt, und was davon abhängt, wird nicht weiter geprüft und meldet keine Folgefehler". "Das Modell" meint in diesem Satz den Prüfer, also was Fugator beim Übersetzen prüft, wie F3 es sagt; das ausführbare Modell sagt, was dabei herauskommen muss. Hier erwartet nichts einen Typ für `p`. Ob `p` ein Feld `farbe` hat, wird deshalb nicht geprüft, und das Programm ist gültig, ohne Wert:

```fuga clean open=library
(let [p _]
  p.farbe)
```

Ist `p` ein `Int`, hat es kein Feld `farbe`, und das ist ein Fehler ([[REC-04]]). Das Modell kennt keine Feldpfade und hält an:

```fuga clean open=values
(let [p 1]
  p.farbe)
```
