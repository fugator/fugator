---
type: rule
id: PORT-11
title: "Schreiber eines Wert-Ports"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "noch keine: Zwei Schreiber gibt es nur über `:to`, und dort hält das Modell am Kasten `sources` in [[61-ports]]"
---
# PORT-11 Schreiber eines Wert-Ports

> Schreiber eines Wert-Ports ist eine Island; senden zwei Islands an denselben Wert-Port, meldet der Prüfer `E-PORT-01`.

Aus F9, Folge 1 ([[ADR-0056]]), als Satz N22. Eine Island schreibt im Körper nur an ihre eigenen Ausgänge ([[PORT-13]]); an denselben Port schreiben zwei Islands nur über `:to` an einem Ausgang, wie in F20, und dort hält das Modell am Kasten `sources`. Den Fehler zeigt das Modell deshalb noch an keinem Programm.

```fuga clean open=sources
(defisland a :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.5 -> pegel))
(defisland b :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.7 -> pegel))
```

Die erste Zeile von F9: Eine Island, die zweimal an denselben Wert-Port sendet, ist ein Schreiber, und das Programm ist gültig:

```fuga clean value=0.0,2.0,2.0
(defisland a :tick 120 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(port a p)
```
