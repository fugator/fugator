---
type: rule
id: DEVICE-16
title: "Was nichts liefert, ist kein Lebenszeichen"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Aus einer solchen Nachricht macht der Host keine Zeile des Drehbuchs; `delivered` in [[DEVICE-03]] gibt für sie nichts"
---
# DEVICE-16 Was nichts liefert, ist kein Lebenszeichen

> Eine Nachricht, aus der weder ein Wert noch ein Event wird, zählt für `ok?`, `ready?` und `age` nicht.

Satz N16 zu P2 ([[ADR-0124]]). Eine Nachricht mit falschen Argumenten oder einer Adresse, die kein Eintrag nennt, und die 0 eines Knopfs lassen `ok?`, `ready?` und `age`, wie sie sind. Im Modell steht in einem Drehbuch darum nur, was wirklich geliefert wird; hier kam bis Tick 3 nichts:

```fuga clean value=false,false,false,true
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(ready? sensor)
;; @ 5 sensor abstand 0.5
```
