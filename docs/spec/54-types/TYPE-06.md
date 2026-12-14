---
type: rule
id: TYPE-06
title: "Ein Loch passt an jede Stelle"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`typed` im Prüfer der Typen ([[54-types]]): Ein Loch hat den Typ, den seine Stelle erwartet, und ein Name, der an ein Loch gebunden ist, ebenso"
---
# TYPE-06 Ein Loch passt an jede Stelle

> Ein Loch passt an jede Stelle, auch über einen Namen, der an ein Loch gebunden ist: `(rgb _ 0 0)` und `(let [x _] (+ x 0.5))` sind gültig und haben keinen Wert.

Bestätigt als Z9 ([[ADR-0036]]). kern 2 Nr. 13 sagt vom Loch: "es ist keine Kernform und kein Fehler"; `ne-abschluss.md` 6.1a F3: "Nach außen hat die Baustelle den Typ, den ihre Umgebung erwartet". Beide Programme sind gültig und haben keinen Wert. Das Modell kennt `rgb` nicht, und an einem Loch hält es an, statt einen Wert zu geben (Kasten `holes` in [[20-expressions]]):

```fuga clean open=library
(rgb _ 0 0)
```

```fuga clean open=holes
(let [x _]
  (+ x 0.5))
```

Auch als Bedingung eines `if` passt ein Loch, obwohl dort ein `Bool` stehen muss ([[IF-04]]); das Programm ist gültig und hat keinen Wert:

```fuga clean open=holes
(if _ 1 2)
```
