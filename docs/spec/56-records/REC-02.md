---
type: rule
id: REC-02
title: "Der Konstruktor ist vollständig"
status: proposed
diagnostic: E-TYP-04
decisions:
  - "[[ADR-0036]]"
  - "[[ADR-0063]]"
implementation: "`build_record` in [[56-records]]; den Befund gibt [[REC-07]]"
---
# REC-02 Der Konstruktor ist vollständig

> Der Konstruktor eines Records ist vollständig, auch wenn ein Feld `:else` trägt: `(Dot :id 1 :pos p)` ist ein Fehler, wenn `Dot` ein Feld `(width Float :else 1.0)` hat.

Bestätigt als Z2 ([[ADR-0036]]), nach E17 Regel 4 in `korpus/befunde.md`: "Der Konstruktor bleibt vollständig: `:else` ist kein Wert für vergessene Felder". `:else` füllt ein Feld beim Hot-Swap, nicht im Konstruktor. Der zweite Satz von Z2 sagt, dass der Gutfall G06 der Probe (`probe/v2/neu/gut/G06-enum-und-record.fuga`) das Gegenteil erwartet und irrt; die Datei bleibt, wie sie ist. Hier fehlt `width`, und das ist ein Fehler:

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float) (width Float :else 1.0))
(let [d (Dot :id 1 :x 0.5)]
  d.x)
```

Mit allen Feldern ist der Wert 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float) (width Float :else 1.0))
(let [d (Dot :id 1 :x 0.5 :width 2.0)]
  d.x)
```
