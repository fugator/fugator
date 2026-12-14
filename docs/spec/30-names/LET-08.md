---
type: rule
id: LET-08
title: "Verdeckt im ganzen `let`"
status: proposed
decisions:
  - "[[ADR-0031]]"
implementation: "in `lookup_let` ([[LET-03]]) und am Kopf jedes Aufrufs ([[20-expressions]]): Was ein Name ohne Bindung meint, steht in keiner Bindung des Programms, also findet die Suche die Bindung des `let` überall darin; nur die Namen der siebzehn Kernformen meinen am Kopf eines Aufrufs immer die Form ([[LET-10]])"
---
# LET-08 Verdeckt im ganzen `let`

> Eine Bindung verdeckt im ganzen `let`, was derselbe Name ohne Bindung meint.

Ohne Bindung meint ein Name etwas, wenn er eingebaut ist oder aus der Bibliothek kommt: die Operatoren und Werte, die kern 1.3 beim Namen nennt, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die Namen der Bibliothek. Dazu gehören auch die Köpfe der Umschreibungen, `try` und `frame` ([[LET-11]]), nicht aber die Namen der siebzehn Kernformen; die bindet kein Programm ([[LET-10]]). Der Satz beantwortet [[NR-31]]. Vor seiner Bindung im selben `let` ist ein solcher Name damit kein äußerer Name im Sinn von [[LET-06]], sondern ein Vorwärtsverweis, und den gibt es nur in `prev` und `readback` ([[LET-03]]):

```fuga finding=E-NAME-01@1
(let [a (not true)
      not false]
  a)
```

Ebenso für einen Wert aus kern 1.3:

```fuga finding=E-NAME-01@1
(let [a now
      now 5]
  a)
```

Ebenso für einen Namen der Bibliothek, hier einen aus kern 4.4 Nr. 6:

```fuga finding=E-NAME-01@1
(let [a (rising true)
      rising (fn [x] x)]
  a)
```

Bindet das `let` einen anderen Namen, meint `not` den eingebauten Operator:

```fuga clean value=false
(let [a (not true)
      nicht false]
  a)
```

Im ganzen `let` heißt auch: in einem `let` oder `fn` in einer früheren Bindung,

```fuga finding=E-NAME-01@1
(let [a (let [b (entered?)] b)
      entered? true]
  a)
```

```fuga finding=E-NAME-01@1
(let [f (fn [x] (not x))
      not (fn [x] x)]
  (f true))
```

und im Ausdruck der Bindung selbst. Dort ist der Name ein Kreis, und der Prüfer meldet den Kreis ([[CYCLE-02]]):

```fuga finding=E-KAUSAL-01@1
(let [not (fn [x] (not x))]
  (not true))
```

Im Körper gilt die Bindung ohnehin:

```fuga clean value=true
(let [not (fn [x] x)]
  (not true))
```

Ein `prev` darf auf die Bindung nach vorn blicken, auch auf die eigene. Ein Zähler darf deshalb wie ein eingebauter Name heißen:

```fuga clean value=1,2,3
(let [count (+ (prev count 0) 1)]
  count)
```

```fuga clean value=false,true,true
(let [a (prev entered? false)
      entered? true]
  a)
```

Verdeckt wird nur im `let`, das bindet. Außerhalb eines inneren `let`, das `not` bindet, meint `not` weiter den eingebauten Operator:

```fuga clean value=false
(let [a (not true)
      b (let [not (fn [x] x)] (not true))]
  a)
```

Der Satz spricht nur davon, was der Name ohne Bindung meint. Bindet das Programm ihn weiter außen, ist diese Bindung der äußere Name, und vor der inneren Bindung gilt sie ([[LET-06]]):

```fuga clean value=11,11
(let [entered? (fn [] 5)]
  (let [a (entered?)
        entered? (fn [] 6)]
    (+ a (entered?))))
```
