---
type: rule
id: MATCH-07
title: "Kein Wert bei einem fehlenden Fall"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`covered` und `eval_match` in [[58-match]] halten an (Kasten `holes` in [[20-expressions]])"
---
# MATCH-07 Kein Wert bei einem fehlenden Fall

> Trifft der Wert einen fehlenden Fall, hat das `match` in diesem Tick keinen Wert, und `check` führt die fehlenden Fälle als unfertig.

Bestätigt als Z12 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F2: "`check` führt sie als unfertig, mit dem erwarteten Typ." `check` ist dort und hier die Prüfung eines Programms durch Fugator, nicht `python model/spec.py check`. Der Wert ist `(Aus)`, für den kein Zweig da ist; das `match` hat keinen Wert, und `check` führt `(Aus)` als unfertig:

```fuga clean open=holes
(defenum Modus (Ruhe) (Wild) (Aus))
(match (Aus)
  ((Ruhe) 0)
  ((Wild) 1))
```
