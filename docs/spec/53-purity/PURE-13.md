---
type: rule
id: PURE-13
title: "Ausdrücke in Deklarationen"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Von den Deklarationen kennt das Modell nur `Control` ([[PORT-29]]) und hält an dessen `:default` an, wo er liest, Zustand hat oder wirkt (Kasten `init-purity` in [[61-ports]]); jede andere Deklaration hält am Kasten `library` in [[20-expressions]]. Für den Ort steht der Kasten `pure-places` in [[53-purity]]"
---
# PURE-13 Ausdrücke in Deklarationen

> Ausdrücke und Delegates in Deklarationen, außer dem Körper einer Deklaration mit eigener Island (`Test … :run`): E-REIN-03 (F35).

Der dritte Punkt der Liste zu P1 ([[ADR-0042]]). `kern.md` 1.4: „Die Daten der Show-Deklarationen sind Werte, Ausdrücke und Delegates darin sind Programm (W8 Regel 3) und müssen rein sein“, mit der Ausnahme „der Körper einer Deklaration, die ihn in einer eigenen Island laufen lässt (`Test … :run`; Schreibweise an NM)“. Lesen bleibt erlaubt ([[FN-25]]), außer wo der Host die Deklaration außerhalb eines Ticks auswertet: Dort verlangt `kern.md` 9.1 sie umgebungsfrei, und welchen Code ein Verstoß dort hat, fragt [[NR-47]].

F35 aus der Probe ohne seine Kopfzeilen: Der Satz verlangt E-REIN-03 am Aufruf von `smooth` in Zeile 2. Das Modell kennt Deklarationen nicht:

```fuga open=library
(Venue Studio
  (Output wand :display 1 :gain (smooth (control helligkeit) 0.2)))

(output wand (fill (rel 1.0) 0.5))
```

G03 aus der Probe: Der Körper von `Test … :run` läuft in einer eigenen Island und darf Zustand haben:

```fuga clean open=library
(Test glaettung-naehert-sich
  :ticks 120 :tick-rate 60
  :run    (smooth 1.0 0.2)
  :expect (fn [trace] (> (last trace) 0.99)))
```
