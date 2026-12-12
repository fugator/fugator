---
type: rule
id: TICK-04
title: "main ohne Ausdruck ist leer"
status: proposed
decisions:
  - "[[ADR-0038]]"
implementation: "kein eigener Code. Es folgt aus `tick` (TICK-01): Ohne Ausdruck rechnet ein Tick nichts, sein Wert bleibt `None`, und es entsteht keine Zelle. Dass kein Befund kommt, folgt daraus, dass keine Regel einen meldet"
---
# TICK-04 `main` ohne Ausdruck ist leer

> Steht auf oberster Ebene des Wurzelmoduls kein Ausdruck, ist die Island `main` leer: Sie rechnet nichts und hat keinen Zustand, und das ist kein Fehler.

Ohne eine einzige Form hat ein Programm keinen Ausdruck, ob es leer ist oder nur einen Kommentar enthält ([[READ-02]]). Der Prüfer meldet nichts, und das Modell ist bestimmt:

```fuga clean
; nur ein Kommentar
```

Ebenso, wenn auf oberster Ebene nur Definitionen stehen ([[TICK-03]]). Hier meldet der Prüfer auch nichts; das Modell hält aber aus einem anderen Grund an: Niemand ruft `f` auf, und den Körper eines `defop`, den niemand aufruft, rechnet es nie ([[DEFOP-02]], Kasten `signatures`):

```fuga clean open=signatures
(defop f [(x Int)] -> Int x)
```

Im Modell hat ein Tick von `main` ohne Ausdruck keinen Wert; `tick` gibt dafür `None` zurück, einen Wert, den Fuga nicht kennt. Zellen und Wirkungen entstehen keine, auch nicht, wenn im Körper einer Definition ein `prev` steht, denn den Körper rechnet nur ein Aufruf ([[DEFOP-03]]):

```pycon
>>> tick(read(''), {})
(None, {}, [])
>>> tick(read('; nur ein Kommentar'), {})
(None, {}, [])
>>> tick(read('(defop f [(x Int)] -> Int (prev x 0))'), {})
(None, {}, [])
>>> run_program(read('(defop f [(x Int)] -> Int (prev x 0))'), 3)
[None, None, None]
```

Steht ein Ausdruck daneben, ist `main` nicht leer: Es rechnet den Ausdruck in jedem Tick, und das `prev` im Körper des Aufgerufenen hat eine Zelle ([[TICK-01]]):

```fuga clean value=0,1,1
(defop f [(x Int)] -> Int (prev x 0))
(f 1)
```
