---
type: rule
id: TICK-05
title: "Deklarationen gehören nicht zu main"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Deklaration und hält an ihr an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# TICK-05 Deklarationen gehören nicht zu `main`

> Eine Deklaration auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.

Aus F3, Antwort A ([[ADR-0041]]), als Satz N3. [[TICK-01]] lässt die Ausdrücke auf oberster Ebene die Island `main` bilden, und nach kern 1.4 ist eine Deklaration "ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf". Zu `main` gehört sie trotzdem nicht, gleich wo sie steht: Code rechnet eine Deklaration nicht, er nennt sie beim Namen. Für Definitionen sagt [[ADR-0023]] dasselbe, die Antwort auf [[NR-23]]. Wo außer Definitionen nur Deklarationen stehen, ist `main` leer.

`main` ist hier nur das `output`. Der `Control` davor ist kein Ausdruck von `main` und muss deshalb nicht den Typ `Unit` haben ([[LET-12]]). Das Modell hält heute an `Control` und `output` an:

```fuga clean open=library
(Control helligkeit :default 0.5 :range [0 1])
(output main (fill (rel 1.0) (rgb (control helligkeit) 0.0 0.0)))
```

Auch als letzter Ausdruck gehört die Deklaration nicht zu `main`; `main` ist wieder nur das `output`, und sein Wert ist der des `output`, nicht der `Control`:

```fuga clean open=library
(output main (fill (rel 1.0) (rgb (control helligkeit) 0.0 0.0)))
(Control helligkeit :default 0.5 :range [0 1])
```

Steht außer der Deklaration nichts da, ist `main` leer:

```fuga clean open=library
(Control helligkeit :default 0.5 :range [0 1])
```
