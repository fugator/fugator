---
type: rule
id: FIND-12
title: "Eine falsch geschriebene Form ist ein Loch"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`apart` und `nameless` in [[20-expressions]]; der Typ ist `ANY` ([[54-types]])"
---
# FIND-12 Eine falsch geschriebene Form ist ein Loch

> Eine falsch geschriebene Form und jeder Gebrauch des Namens, den sie nennt, gelten dem Prüfer wie ein Loch.

Satz S5d zu P5 ([[ADR-0109]]). Ein Loch passt an jede Stelle ([[TYPE-06]]). Kein zweiter Befund sagt, dass das `if` keine Zahl ist:

```fuga finding=E-FORM-02@1
(+ (if true) 1)
```

`f` ist falsch geschrieben, und sein Aufruf bekommt keinen Befund, gleich mit welchen Argumenten; was in den Argumenten steht, prüft der Prüfer weiter:

```fuga finding=E-FORM-03@1
(defop f [x] -> Int 1)
(not (f 1 2 3))
```

```fuga finding=E-FORM-03@1,E-TYP-09@2
(defop f [x] -> Int 1)
(f (+ true 1))
```

Ein falsch geschriebenes Interface verlangt nichts, und keine Instanz passt nicht zu ihm; ihre Körper prüft der Prüfer:

```fuga finding=E-FORM-03@1
(definterface Form)
(derive Form Bool)
(defop f [(x t)] -> Int :where [(Form t)] 1)
(f 1)
```

```fuga finding=E-FORM-03@1,E-TYP-09@3
(definterface Form)
(instance Form Float (flaeche [x] (* x x)))
(instance Form Bool (flaeche [x] (+ true 1)))
2
```

Auch einen Halt gibt der Name nicht, denn seine Definition steht ja da, nur falsch geschrieben:

```pycon
>>> def judged(program):
...     findings, undetermined = check_text(program)
...     return [(f.code, f.line) for f in findings], undetermined
>>> judged('(defop f [x] -> Int 1)\n(f 1 2 3)')
([('E-FORM-03', 1)], [])
>>> judged('(definterface Form)\n(derive Form Bool)\n(instance Form Float (flaeche [x] x))\n(defop f [(x t)] -> Int :where [(Form t)] 1)\n(f 1)')
([('E-FORM-03', 1)], [])
>>> judged('(defrecord Punkt x)\n(defop f [(p Punkt)] -> Punkt p)\n1')
([('E-FORM-03', 1)], [])
```
