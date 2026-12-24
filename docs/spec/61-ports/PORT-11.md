---
type: rule
id: PORT-11
title: "Schreiber eines Wert-Ports"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Zwei Schreiber gibt es nur über `:to`, und `E-PORT-01` meldet dort [[PORT-46]]"
---
# PORT-11 Schreiber eines Wert-Ports

> Schreiber eines Wert-Ports ist eine Island; senden zwei Islands an denselben Wert-Port, meldet der Prüfer `E-PORT-01`.

Aus F9, Folge 1 ([[ADR-0056]]), als Satz N22. Eine Island schreibt im Körper nur an ihre eigenen Ausgänge ([[PORT-13]]); an denselben Port schreiben zwei Islands nur über `:to` an einem Ausgang, wie in F20. `mix` deklariert hier niemand, und das ist der Fehler ([[PORT-45]]):

```fuga finding=E-PORT-04@1,E-PORT-04@2
(defisland a :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.5 -> pegel))
(defisland b :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.7 -> pegel))
```

Mit einem Ausgang, den es gibt, ist es `E-PORT-01` ([[PORT-46]]):

```fuga finding=E-PORT-01@3
(AudioOut boxen)
(defisland a :tick 48000 :block 256 :out [(pegel Float :init 0.0 :to boxen)] (send 0.5 -> pegel))
(defisland b :tick 48000 :block 256 :out [(pegel Float :init 0.0 :to boxen)] (send 0.7 -> pegel))
```

Die erste Zeile von F9: Eine Island, die zweimal an denselben Wert-Port sendet, ist ein Schreiber, und das Programm ist gültig:

```fuga clean value=0.0,2.0,2.0
(defisland a :tick 120 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(port a p)
```
