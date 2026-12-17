---
type: rule
id: DEFOP-36
title: "Ein Parameter `_` eines `defop` bindet nichts"
status: decided
decisions:
  - "[[ADR-0071]]"
implementation: "kein eigener Code: `scan_defop` ([[52-defop]]), `arguments` ([[DEFOP-02]]) und `define_defops` ([[54-types]]) legen einen Parameter `_` mit seinem Argument und seinem Typ ab wie jeden anderen; `_` ist kein Name ([[READ-08]]), und nichts sucht ihn. [[DEFOP-10]] zählt `_` nicht als Namen"
---
# DEFOP-36 Ein Parameter `_` eines `defop` bindet nichts

> Ein Parameter `_` eines `defop` bindet nichts, und der Operator braucht das Argument dort nicht.

Der Satz N11 aus [[ADR-0071]]; mit [[DEFOP-37]] beantwortet er [[NR-48]] mit Antwort 1 (Karte 4). Für `let` und `fn` sagt dasselbe [[LET-09]], für `for-each` [[LET-15]]. Der Aufruf gibt das Argument, der Körper liest es nicht:

```fuga clean value=1
(defop f [(_ Int)] -> Int 1)
(f 2)
```

`_` ist kein Name ([[READ-08]]); zwei Parameter `_` sind deshalb kein `E-NAME-02` ([[DEFOP-10]]):

```fuga clean value=1
(defop f [(_ Int) (_ Int)] -> Int 1)
(f 1 2)
```

Mit zwei gleichen Namen dagegen schon:

```fuga finding=E-NAME-02@1
(defop f [(a Int) (a Int)] -> Int 1)
(f 1 2)
```

Der Name des Operators gilt weiter; ein Kreis über seinen Aufruf ist `E-KAUSAL-01` wie jeder Kreis ([[ADR-0039]], [[DEFOP-05]]):

```fuga finding=E-KAUSAL-01@2
(defop f [(_ Int)] -> Int 1)
(let [a (f b)
      b (+ a 1)]
  a)
```

Heißt der Operator wie eine Kernform, bleibt das `E-NAME-04` ([[LET-10]]):

```fuga finding=E-NAME-04@1
(defop if [(_ Int)] -> Int 1)
```
