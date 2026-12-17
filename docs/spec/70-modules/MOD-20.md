---
type: rule
id: MOD-20
title: "Ein Name mit / zwischen zwei Zeichen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`is_prefixed` in [[70-modules]]"
---
# MOD-20 Ein Name mit / zwischen zwei Zeichen

> Ein Name, in dem zwischen zwei Zeichen ein `/` steht, ist ein Name mit Vorsatz `x/name`.

N20 zu F6, Karte 6 ([[ADR-0073]]).

`fx/glow` ist ein Name mit Vorsatz, und kein `use` dieses Moduls nennt `:as fx` ([[MOD-23]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx)
(fx/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

`/` allein steht zwischen keinen zwei Zeichen und bleibt der Operator; ein Blatt, das mit einer Ziffer beginnt, wie `2/60`, ist nach [[READ-08]] kein Name ([[NR-43]]):

```fuga clean value=2
(/ 6 3)
```
