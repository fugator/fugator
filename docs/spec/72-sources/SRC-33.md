---
type: rule
id: SRC-33
title: "Das Drehbuch gibt nur endliche Werte"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`finite_in_script` in [[72-sources]]"
---
# SRC-33 Das Drehbuch gibt nur endliche Werte

> Das Werkzeug lehnt ein Drehbuch ab, in dem ein Wert nicht endlich ist.

Satz N13 zu W5 ([[ADR-0162]]). Z7 in [[ADR-0090]] sagt: „Keine Quelle liefert NaN“. Ein Drehbuch, das es doch tut, beschreibt etwas, das es nicht gibt ([[DEVICE-41]]); es ist kein Programmfehler, sondern ein falsch geschriebenes Beispiel, und das Werkzeug meldet `CRASH`.

```pycon
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (/ 0.0 0.0)', 'main', 2)
Traceback (most recent call last):
ValueError: Zeile 3: (/ 0.0 0.0) ist nicht endlich und kein Wert des Drehbuchs
```

Auch ein Teil des Werts zählt:

```pycon
>>> text = '(defisland a :tick 60 :in [(xs (List Float) :init [0.0])] :out [(n Int :init 0)] (send (count xs) -> n))\n(port a n)\n;; @ 1 a xs {}'
>>> island_values(text.format('[1.0 2.0]'), 'main', 3)
[0, 1, 2]
>>> island_values(text.format('[1.0 (/ 1.0 0.0)]'), 'main', 3)
Traceback (most recent call last):
ValueError: Zeile 3: [1.0 (/ 1.0 0.0)] ist nicht endlich und kein Wert des Drehbuchs
```
