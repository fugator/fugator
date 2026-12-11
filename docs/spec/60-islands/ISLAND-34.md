---
type: rule
id: ISLAND-34
title: "Die Eingänge des Ticks"
status: decided
source: "kern 7 Nr. 12, erster Satz"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-34 Die Eingänge des Ticks

> Was eine Island liest, sind die "Eingänge des Ticks" aus N1: was in ihrem Kopf steht und was die Operatoren lesen, die sie aufruft (NF Schritt 2, 03.12.2026).

Wortgleich aus kern 7 Nr. 12, wie [[ADR-0056]] unter Z1 ihn zitiert. N1 ist der Vertrag aus `brainstorming/nd-abschluss.md` Block 1: „Jede Island ist nach dem Übersetzen eine reine Schrittfunktion: aus Zustand, Eingängen des Ticks und Werten werden neuer Zustand und Wirkungen.“ Zu den Eingängen einer Island gehört damit, was ihr Kopf unter `:in` nennt ([[PORT-20]]), was ihr Körper mit `port` und `control` liest und ob er `tick-rate` oder `tick-dt` liest, auch wo ein Operator es liest, den sie aufruft. Welche Arten von Eingängen es gibt, zählt NE 8.1 Punkt 3 auf ([[ISLAND-35]]).

`a` ruft den Operator `rate` auf, der `tick-rate` liest; `b` liest den Ausgang von `a` über einen Eingang im Kopf; `main` liest den Ausgang von `b`:

```pycon
>>> text = '''(defop rate [] -> Float tick-rate)
... (defisland a :tick 120 :out [(n Float :init 0.0)] (send (rate) -> n))
... (defisland b :tick 60 :in [(n Float :from a)] :out [(m Float :init 0.0)] (send n -> m))
... (port b m)'''
>>> tick_inputs(read(text))
{'a': ('tick-rate',), 'b': ('in n',), 'main': ('port b m',)}
```
