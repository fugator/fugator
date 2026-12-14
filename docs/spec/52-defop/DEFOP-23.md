---
type: rule
id: DEFOP-23
title: "Benannte Parameter"
status: decided
source: "K1 Regel 1, Satz 2"
decisions:
  - "[[ADR-0063]]"
implementation: "`param_parts` in [[52-defop]], der Befund in [[DEFOP-34]]"
---
# DEFOP-23 Benannte Parameter

> Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.

Z1.15 ([[ADR-0063]]). Der Aufruf nennt den Parameter mit seinem Keyword; der Wert ist 1.5:

```fuga clean value=1.5
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(wackeln 1.0 :wobble 0.5)
```

Ein Keyword, das kein Parameter ist, ist `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(wackeln 1.0 :zittern 0.5)
```

Am benannten Parameter wird sein Typ erwartet wie an jedem anderen ([[TYPE-01]]):

```fuga finding=E-TYP-09@2
(defop wackeln [(x Float) :wobble (wobble Float)] -> Float (+ x wobble))
(wackeln 1.0 :wobble true)
```

Dass Keyword und Name gleich sind, sagt [[TYPE-12]].
