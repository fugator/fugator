---
type: rule
id: FAIL-06
title: "Fehlt die Bedingung"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`behind` in [[20-expressions]]"
---
# FAIL-06 Fehlt die Bedingung

> Fehlt einer Form ihre Bedingung, hat die Form in diesem Tick keinen Wert; kein Zweig und kein Körper läuft, und nichts wird zurückgesetzt.

Satz S5f, aus Regel 3 in `ne-abschluss.md` 5.2b; das „sie“ dort ist die Bedingung aus [[FAIL-05]]. In Tick 3 läuft kein Zweig, und in Tick 4 ist das kein zweiter Eintritt (Regel 5: „Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte“; [[EACH-38]]):

```fuga clean value=100,2,_,4,5
(let [t (+ (prev t 0) 1)
      an (if (= t 3) (raise "x") true)]
  (if an (if (entered?) 100 t) 0))
```

Ebenso die Fälle eines `cond`, das für eine Treppe aus `if` steht ([[COND-04]]):

```fuga clean value=100,2,_,4,5
(let [t (+ (prev t 0) 1)]
  (cond ((if (= t 3) (raise "x") false) 0)
        ((< 0 t) (if (entered?) 100 t))
        :else 0))
```

Auch senden darf dann kein Zweig, obwohl ein Aufruf sonst alle seine Teile rechnet ([[INCR-03]]):

```fuga finding=W-HINWEIS-30@2 effects=1->p,2->p,-,1->p
(let [t (+ (prev t 0) 1)]
  (if (= t (if (= t 3) (raise "x") 2))
      (send 2 -> p)
      (send 1 -> p)))
```

Ebenso bei einem `when` ([[EFFECT-18]]):

```fuga finding=W-HINWEIS-30@2 effects=1->p,2->p,-,4->p
(let [t (+ (prev t 0) 1)]
  (when (< 0 (if (= t 3) (raise "x") 2))
    (send t -> p)))
```

Der Körper eines `reset-when` läuft nicht und beginnt auch nicht neu; der Zähler steht einen Tick:

```fuga finding=W-HINWEIS-30@2 value=1,2,_,3,4
(let [t (+ (prev t 0) 1)
      c (if (= t 3) (raise "x") false)]
  (reset-when c (let [n (+ (prev n 0) 1)] n)))
```

Ein `every-when` ohne Bedingung hat in diesem Tick auch den gehaltenen Wert nicht, danach wieder:

```fuga finding=W-HINWEIS-30@2 value=1,1,_,1,1
(let [t (+ (prev t 0) 1)]
  (every-when (if (= t 3) (raise "x") false) t))
```
