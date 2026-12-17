---
type: rule
id: PORT-10
title: "Mehrere Schreiber"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0080]]"
implementation: "kein eigener Code: An einen Ausgang sendet nur seine Island; mehrere Schreiber gibt es nur über `:to`, und dort hält das Modell am Kasten `sources` in [[61-ports]]"
---
# PORT-10 Mehrere Schreiber

> Mehrere Schreiber sind an einem Wert-Port ein Fehler und an einem Event-Port erlaubt.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.“, mit der Quelle korpus/befunde.md E15. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 7 sagt: „Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele (E15, F20).“ Wer ein Schreiber ist und welcher Code gilt, sagt [[PORT-11]]. An denselben Port schreiben zwei Islands nur über `:to` (F20, G07); dort hält das Modell am Kasten `sources`.

Der Fall G07 der Probe, ohne `module` und `use`: zwei Islands senden an denselben Event-Port `mix`:

```fuga clean open=sources
(defisland a :tick 60 :out [(ton (Events Float) :to mix)] (send 0.5 -> ton))
(defisland b :tick 60 :out [(ton (Events Float) :to mix)] (send 0.7 -> ton))
```

Der Fall F20: dasselbe an einem Wert-Port:

```fuga clean open=sources
(defisland a :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.5 -> pegel))
(defisland b :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.7 -> pegel))
```

Mehrere `send` einer Island an ihren eigenen Ausgang sind ein Schreiber ([[PORT-12]]):

```fuga clean value=0.0,2.0,2.0
(defisland a :tick 120 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(port a p)
```
