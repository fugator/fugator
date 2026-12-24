---
type: rule
id: MOD-25
title: "Ausdrücke auf oberster Ebene anderer Module"
status: decided
diagnostic: E-MODUL-03
decisions:
  - "[[ADR-0073]]"
---
# MOD-25 Ausdrücke auf oberster Ebene anderer Module

> Einen Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, meldet der Prüfer mit `E-MODUL-03`, außer er ist `module`, `use`, eine Definition oder eine Deklaration.

N25 zu F7, Karte 7 ([[ADR-0073]]).

`deko` hat in Zeile 7 einen Ausdruck auf oberster Ebene:

```fuga finding=E-MODUL-03@7
(module haupt)
(use deko)
(hell)
;; ---
(module deko)
(defop hell [] -> Float 0.5)
(* (hell) 2.0)
```

Als Wurzelmodul seines eigenen Programms ist `deko` richtig:

```fuga clean value=1.0
(module deko)
(defop hell [] -> Float 0.5)
(* (hell) 2.0)
```

`derive` ist es nur, solange kein `defop` so heißt ([[LET-11]]), auch keiner, den `use` bringt:

```fuga finding=E-MODUL-03@6
(module haupt)
(use deko)
;; ---
(module deko)
(use hilf)
(derive 3)
;; ---
(module hilf)
(defop derive [(x Int)] -> Int x)
```

`defop-` ist kein Kopf einer Definition (F8):

```fuga finding=E-MODUL-03@8
(module haupt)
(use fx)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
(defop- weich [(x Float)] -> Float x)
```

## Modell

```python
@rule('MOD-25')
def expression_elsewhere(facts):
    for m in facts.modules.program if facts.modules else ():
        for tree in m.dropped:
            yield Finding('E-MODUL-03', tree.line, f'nur das Wurzelmodul hat Ausdrücke auf oberster Ebene; das Modul {m.name} ist es nicht')
```
