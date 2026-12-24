---
type: rule
id: LET-11
title: "Umschreibungen, `try` und `frame` sind Namen"
status: decided
decisions:
  - "[[ADR-0040]]"
implementation: "am Kopf jedes Aufrufs ([[20-expressions]]): Nur die siebzehn Kernformen meinen dort immer die Form; jeden anderen Kopf, auch einen, den das Modell als Form liest, verdeckt eine Bindung in Sicht, und `lookup_let` ([[LET-03]]) findet sie im ganzen `let`"
---
# LET-11 Umschreibungen, `try` und `frame` sind Namen

> Die Köpfe der Umschreibungen aus kern 1.2, `try` und `frame` sind Namen wie die der Bibliothek: Eine Bindung verdeckt sie.

Die Köpfe aus kern 1.2 sind `when`, `hold-when`, `every`, `xfade`, `derive` und die Pipe `|>` (K2). `prev` gehört nicht dazu, obwohl kern 1.2 auch `(prev x start :reset c)` führt: Diese Schreibweise bringt keinen eigenen Kopf, ihr Kopf ist die Kernform `prev` ([[LET-10]]). `try` kam mit dem Nachtrag vom 02.12.2026 zu kern 1.1, und `frame` führt kern 1.1 getrennt. Keiner von ihnen gehört zu den siebzehn Kernformen ([[LET-10]]). Ein Zähler darf deshalb `frame` heißen:

```fuga clean value=1,2,3
(let [frame (+ (prev frame 0) 1)]
  frame)
```

`prev` dagegen bindet kein Programm:

```fuga finding=E-NAME-04@1
(let [prev 1]
  prev)
```

Am Kopf eines Aufrufs meint der Name die Bindung, nicht die Umschreibung:

```fuga clean value=1
(let [when (fn [x] x)]
  (when 1))
```

Ebenso bei `every`, das das Modell auflöst. Ohne Bindung ist `(every 2 t)` die Umschreibung ([[EVERY-14]]) und läuft in jedem zweiten Tick; mit Bindung ist es der Aufruf des `fn`, der in jedem Tick `t` gibt:

```fuga clean value=1,1,3
(let [t (+ (prev t 0) 1)]
  (every 2 t))
```

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)
      every (fn [n k] k)]
  (every 2 t))
```

Mit einer Zahl als Körper sieht man den Unterschied nicht; beide geben 3:

```fuga clean value=3
(every 2 3)
```

```fuga clean value=3
(let [every (fn [n k] k)]
  (every 2 3))
```

Wie einen Namen der Bibliothek verdeckt die Bindung den Namen im ganzen `let` ([[LET-08]]). Vor ihr ist er ein Vorwärtsverweis, und den gibt es nur in `prev` und `readback` ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [a (every 2 3)
      every (fn [n k] k)]
  a)
```

Ein Parameter verdeckt ihn im Körper ([[DEFOP-13]]):

```fuga clean value=4
(let [f (fn [try] try)]
  (f 4))
```

```fuga clean value=2
(defop f [(xfade Int)] -> Int xfade)
(f 2)
```

Heißt ein `defop` so, meint der Name den `defop` ([[DEFOP-08]]). Was eine Umschreibung selbst einsetzt, verdeckt keine Bindung ([[REWRITE-01]]).

Auch `derive`: Mit einem `defop` dieses Namens ist `(derive 3)` ein Aufruf und gehört zu `main`, ohne ihn eine Definition ([[TICK-03]]):

```fuga clean value=3
(defop derive [(x Int)] -> Int x)
(derive 3)
```

Steht danach noch ein Ausdruck, fehlt dem Aufruf wie jedem anderen vor dem letzten der Typ `Unit` ([[LET-12]]):

```fuga finding=E-TYP-08@2
(defop derive [(x Int)] -> Int x)
(derive 3)
1
```
