---
type: rule
id: PORT-10
title: "Mehrere Schreiber"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0080]]"
implementation: "kein eigener Code: An einen Ausgang sendet nur seine Island; mehrere Schreiber gibt es nur über `:to`, und an einem Ausgang für Bild, Ton oder Licht meldet sie [[PORT-46]]"
---
# PORT-10 Mehrere Schreiber

> Mehrere Schreiber sind an einem Wert-Port ein Fehler und an einem Event-Port erlaubt.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.“, mit der Quelle korpus/befunde.md E15. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 7 sagt: „Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele (E15, F20).“ Wer ein Schreiber ist und welcher Code gilt, sagt [[PORT-11]]. An denselben Port schreiben zwei Islands nur über `:to` (F20, G07).

Der Fall G07 der Probe, ohne `module` und `use`: zwei Islands senden an denselben Event-Port `mix`, den hier niemand deklariert ([[PORT-45]]):

```fuga finding=E-PORT-04@1,E-PORT-04@2
(defisland a :tick 60 :out [(ton (Events Float) :to mix)] (send 0.5 -> ton))
(defisland b :tick 60 :out [(ton (Events Float) :to mix)] (send 0.7 -> ton))
```

Ist `mix` ein Gerät, das Nachrichten nimmt, darf das jede Island:

```fuga clean value=() ticks=1
(OscOut mix :address "10.0.0.5" :port 53000)
(defisland a :tick 60 :out [(ton (Events OscMessage) :to mix)] (send (osc "/ton" 0.5) -> ton))
(defisland b :tick 60 :out [(ton (Events OscMessage) :to mix)] (send (osc "/ton" 0.7) -> ton))
(nothing)
```

Der Fall F20: dasselbe an einem Wert-Port. Auch hier deklariert niemand `mix`; was ein Ausgang für Ton dazu sagt, zeigt [[PORT-11]]:

```fuga finding=E-PORT-04@1,E-PORT-04@2
(defisland a :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.5 -> pegel))
(defisland b :tick 60 :out [(pegel Float :init 0.0 :to mix)] (send 0.7 -> pegel))
```

Mehrere `send` einer Island an ihren eigenen Ausgang sind ein Schreiber ([[PORT-12]]):

```fuga clean value=0.0,2.0,2.0
(defisland a :tick 120 :out [(p Float :init 0.0)]
  (let [_ (send 1.0 -> p)] (send 2.0 -> p)))
(port a p)
```
