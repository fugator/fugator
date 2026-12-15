---
type: rule
id: DEFOP-27
title: "Keine Überladung nach der Anzahl"
status: decided
source: "K1 Regel 4, Satz 1"
decisions:
  - "[[ADR-0063]]"
implementation: "kein eigener Code: Ein Name hat eine Signatur ([[DEFOP-28]]); die Befunde in [[DEFOP-34]] und [[DEFOP-11]]"
---
# DEFOP-27 Keine Überladung nach der Anzahl

> Es gibt keine Überladung nach der Anzahl der Argumente.

Z1.19 ([[ADR-0063]]), ohne das vorangestellte „Ergänzung:“. `range` nimmt eine Zahl ([[COLL-01]]); mit zweien ist es `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1
(range 0 6)
```

Ein zweiter `defop` desselben Namens mit mehr Parametern ist `E-NAME-02` ([[DEFOP-11]]):

```fuga finding=E-NAME-02@2
(defop f [(x Int)] -> Int x)
(defop f [(x Int) (y Int)] -> Int y)
(f 1)
```
