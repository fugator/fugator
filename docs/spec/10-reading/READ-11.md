---
type: rule
id: READ-11
title: "Ein Feld ist keine Bindung"
status: proposed
decisions:
  - "[[ADR-0040]]"
implementation: "noch keine: Maps, Records und Feldpfade kennt das Modell noch nicht (Kasten `values` in [[20-expressions]]); [[LET-10]] liest nur, was das Programm bindet"
---
# READ-11 Ein Feld ist keine Bindung

> Ein Feld eines Records ist keine Bindung im Programm: Beim Bauen heißt es mit einem Keyword, beim Lesen steht es hinter dem Punkt eines Feldpfads.

"Ein Blatt, das mit `:` beginnt, ist ein Keyword." ([[READ-03]]) Ein Feld darf deshalb heißen wie eine Kernform, und [[LET-10]] meldet nichts; so bleiben Felder wie `:when` und `:every` gültig, etwa in `korpus/03-foyer.fuga` und `korpus/11-zwei-rechner.fuga`. Das Modell hält an, weil es weder Maps noch Feldpfade kennt:

```fuga clean open=values
(let [p {:if 1}]
  p)
```

```fuga clean open=values
(let [p 1]
  p.if)
```
