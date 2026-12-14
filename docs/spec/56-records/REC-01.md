---
type: rule
id: REC-01
title: "Nach Feldnamen gebaut"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`build_record` in [[56-records]]; den Befund gibt [[REC-07]]"
---
# REC-01 Nach Feldnamen gebaut

> Ein eigener Record wird nach Feldnamen gebaut, die Paare in beliebiger Reihenfolge; ein unbekanntes Feld und ein Feld zweimal sind Fehler.

Bestätigt als Z4 ([[ADR-0036]]), nach K1 Regeln 2 und 7. Der zweite Satz von Z4 bleibt ohne Regel: "Records der Bibliothek, die positionell gebaut werden, wie `(Step lamp [])`, gehören zu NK." Die Paare stehen in beliebiger Reihenfolge; der Wert ist 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float))
(let [d (Dot :x 0.5 :id 1)]
  d.x)
```

Ein Feld, das `Dot` nicht hat, ist ein Fehler ([[REC-07]]):

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5 :farbe 2)]
  d.x)
```

Ein Feld zweimal ebenso:

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :id 2 :x 0.5)]
  d.x)
```
