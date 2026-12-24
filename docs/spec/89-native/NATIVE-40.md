---
type: rule
id: NATIVE-40
title: "Eine Instanz je Aufrufstelle"
status: decided
implementation: "`CELLS` in [[89-native]]: Der Körper, den `natives_read` dem `defnative` gibt, ist der Ort seiner Zelle"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-40 Eine Instanz je Aufrufstelle

> Ein Aufruf eines Operators mit `:state :opaque` hat eine Instanz an der Stelle, an der ein `defop` seine Zellen hat.

Satz N40 zu Z6 ([[ADR-0131]]). Zwei Aufrufe sind zwei Instanzen ([[DEFOP-03]]), und in einem `for-each` hat jedes Element seine eigene ([[EACH-12]]). Ob an einer Stelle eine liegt, sieht der Prüfer durch die Aufrufe hindurch, wie bei jeder Zelle ([[DEFOP-19]]):

```pycon
>>> facts = gather(read("""(defnative fluss [(x Float)] -> Float :crate "a" :symbol "F" :state :opaque)
... (defop weiter [(x Float)] -> Float (fluss x))
... (weiter 1.0)"""))
>>> way_to_cell(facts.top[1], facts)
'weiter, fluss: nativer Zustand in Zeile 1'
```

Damit gilt für die Instanz, was für Zustand entschieden ist: nicht im Startwert ([[PREV-09]]), nicht im Körper eines `for-each` über Events ([[EACH-32]]), und derselbe Operator an mehreren Stellen, eine davon in einem Zweig, sind mehrere Instanzen ([[EACH-34]]):

```fuga finding=E-REIN-05@3 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "a" :symbol "F" :state :opaque)
(let [a (prev a (fluss 1.0))] a)
```

```fuga clean open=instances
(defnative fluss [(x Float)] -> Float
  :crate "a" :symbol "F" :state :opaque)
(if (entered?) (fluss 1.0) (fluss 2.0))
```
