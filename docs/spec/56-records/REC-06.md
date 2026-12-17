---
type: rule
id: REC-06
title: "Angaben am Feld und am Record"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`record_parts` in [[56-records]]; den Befund gibt [[FORM-01]]"
---
# REC-06 Angaben am Feld und am Record

> Ein Feld kann `:else wert` und `:was [alt …]` tragen, ein Record `:version n`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Angaben am Feld: `:else wert`, `:was [alt …]`; am Record `:version n` (W10, E17).“, mit der Quelle kern 2 Nr. 3 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Z1.2 ([[ADR-0063]]). Die Angaben wirken beim Hot-Swap (E17, ND); das Modell kennt keinen Swap und liest sie nur. Mit allen drei Angaben ist der Wert 0.5:

```fuga clean value=0.5
(defrecord Dot :version 2 (id Int) (x Float :else 0.0 :was [px]))
(let [d (Dot :id 1 :x 0.5)]
  d.x)
```

Eine andere Angabe am Feld gibt es nicht; `:default` ist die eines Parameters ([[DEFOP-30]]), und der Prüfer meldet `E-FORM-03` ([[FORM-01]]). So steht es in `20b-wolken-in-zwei-zeilen` (Zeile 7), das deshalb unter `expects` einen Eintrag hat:

```fuga finding=E-FORM-03@1
(defrecord Dot (id Int) (x Float :default 0.0))
```
