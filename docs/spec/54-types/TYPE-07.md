---
type: rule
id: TYPE-07
title: "Was vom Loch abhängt"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`typed` im Prüfer der Typen ([[54-types]]): Was an einem Loch hängt, bekommt keinen Typ, der einen Befund gäbe"
---
# TYPE-07 Was vom Loch abhängt

> Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.

Bestätigt als Z9 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F3: "wo keiner erwartet wird, ist der Typ unbekannt, und was davon abhängt, wird nicht weiter geprüft und meldet keine Folgefehler". "Das Modell" meint in diesem Satz den Prüfer, also was Fugator beim Übersetzen prüft, wie F3 es sagt; das ausführbare Modell sagt, was dabei herauskommen muss. Hier erwartet nichts einen Typ für `p`. Ob `p` ein Feld `farbe` hat, wird deshalb nicht geprüft, und das Programm ist gültig, ohne Wert:

```fuga clean value=_ unfinished=1
(let [p _]
  p.farbe)
```

Ist `p` ein `Int`, hat es kein Feld `farbe`, und das ist ein Fehler ([[REC-04]]):

```fuga finding=E-TYP-11@2
(let [p 1]
  p.farbe)
```
