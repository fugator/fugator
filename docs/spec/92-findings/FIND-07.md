---
type: rule
id: FIND-07
title: "In der Zeile, in der es beginnt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "kein eigener Code: Jede Regel gibt die Zeile ihres Befunds selbst an"
---
# FIND-07 In der Zeile, in der es beginnt

> Wo eine Regel nichts anderes sagt, steht ein Befund in der Zeile, in der beginnt, was falsch ist; bei einer Bindung, einem Parameter und einem Binder ist das der Name, bei einer Definition und einer Deklaration ihre Klammer.

Satz S4a zu P4 ([[ADR-0109]]). Bei einem Ausdruck ist es die Zeile, in der er beginnt, hier das `if` ([[IF-01]]):

```fuga finding=E-FORM-02@2
(+ 1
   (if true
     2))
```

Bei einer Bindung ist es der Name, auch wo ihr Ausdruck in der nächsten Zeile steht ([[LET-02]], [[CYCLE-01]], [[LET-10]]):

```fuga finding=E-NAME-02@1
(let [a 1 a
      2]
  a)
```

```fuga finding=E-KAUSAL-01@1
(let [a
      (+ a 1)]
  a)
```

```fuga finding=E-NAME-04@1
(let [if
      1]
  2)
```

Bei einem Parameter ebenso ([[FN-07]]):

```fuga finding=E-NAME-02@2
(let [f (fn [x
             x] 1)]
  (f 1 2))
```

Bei einer Definition ist es ihre Klammer, auch wo der Name in der nächsten Zeile steht ([[DEFOP-10]] für ihre Parameter, [[NR-36]] für ihren Namen):

```fuga finding=E-NAME-02@2
(defop f [] -> Int 1)
(defop
  f [] -> Int 2)
(f)
```

Den Namen einer Form darf auch eine Definition nicht nehmen, und dort sagt [[LET-10]] die Zeile selbst: am Namen. Bei einem Record steht daneben der Befund aus [[REC-13]], an der Klammer:

```fuga finding=E-NAME-04@2
(defop
  if
  [] -> Int 1)
2
```

```fuga finding=E-NAME-04@1,E-NAME-04@2
(defrecord
  if
  (x Int))
2
```

Was bei den Typen falsch ist, sagen [[TYPE-26]] bis [[TYPE-29]], beim Lesen [[READ-24]] und [[READ-25]], bei einem Kreis [[CYCLE-04]].
