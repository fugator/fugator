---
type: rule
id: FIND-11
title: "Der Name ist vergeben"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`definitions` in [[20-expressions]] nennt die Definitionen mit ihrem Namen, auch die falsch geschriebenen"
---
# FIND-11 Der Name ist vergeben

> Der Name, den eine falsch geschriebene Definition oder Deklaration nennt, ist trotzdem vergeben.

Satz S5c zu P5 ([[ADR-0109]]). Die `60.5` ist falsch, und `a` heißt schon das Control ([[MOD-15]]):

```fuga finding=E-FORM-03@2,E-NAME-02@2
(Control a :default 0.0)
(defisland a :tick 60.5 :out [(n Int :init 0)] (send 1 -> n))
(control a)
```

Auch wenn hinter dem Namen nichts mehr steht:

```fuga finding=E-FORM-03@2,E-NAME-02@2
(Control a :default 0.0)
(defisland a)
(control a)
```

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defrecord Form (x Int))
(definterface Form)
1
```

Fehlt einem Record seine letzte Klammer, verschluckt er, was folgt; die Island `takt` gibt es trotzdem:

```fuga finding=E-FORM-03@1
(defrecord Punkt (x Float)
  (defisland takt :tick 60 :out [(n Int :init 0)] (send 1 -> n)))
(port takt n)
```

Ein Ausgang ist keine Definition, auch wenn er `defop` heißt; `Float` ist nicht vergeben:

```fuga clean value=0.0,1.0
(module haupt)
(use fx)
(defisland i :tick 60 :out [(defop Float :init (null))] (send 1.0 -> defop))
(port i defop)
;; ---
(module fx)
(defop null [] -> Float 0.0)
```

Ebenso in einem Modul: `glow` kommt aus `fx` und aus `licht` ([[MOD-12]]), auch wenn es in `fx` nur angefangen ist:

```fuga finding=E-NAME-06@3,E-FORM-03@6
(module haupt)
(use fx licht)
(glow 1.0)
;; ---
(module fx)
(defop glow)
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Ein Operator, einmal falsch und einmal richtig geschrieben:

```fuga finding=E-FORM-03@1,E-NAME-02@2
(defop f [x] -> Int 1)
(defop f [(x Int)] -> Int 2)
(f 1)
```

Den Namen einer Form darf auch eine falsch geschriebene Definition nicht nehmen ([[LET-10]]):

```fuga finding=E-FORM-03@1,E-NAME-04@1
(defop if [x] -> Int 1)
```

Nennt sie keinen Namen, ist keiner vergeben:

```fuga finding=E-FORM-03@1
(defop [] -> Int 1)
2
```

```fuga finding=E-FORM-03@1,E-FORM-03@2,E-FORM-03@3
(defop)
(definterface)
(defrecord)
2
```

```fuga finding=E-FORM-03@1
(defisland)
2
```
