---
type: rule
id: EVERY-26
title: "Die Bedingung ist ein Bool"
status: interpretation
source: "Auslegung von „eine Bedingung `c`“ ([[EVERY-01]], [[ADR-0080]]) nach [[IF-04]]; ein Beispiel dazu steht in [[EVERY-02]]"
implementation: "`condition_type` im Prüfer der Typen ([[54-types]]), der Befund in [[TYPE-04]]"
---
# EVERY-26 Die Bedingung ist ein `Bool`

> Die Bedingung von `every-when` ist ein `Bool`; anderes ist ein Fehler.

Eine Auslegung nach [[IF-04]], das dasselbe für `if` sagt, wie [[RESET-07]] für `reset-when`. [[EVERY-01]] spricht nur von „einer Bedingung `c`“; [[EVERY-02]] zeigt `(every-when 1 2)` mit `E-TYP-09`, ohne dass ein Satz es sagt.

Eine Zahl heißt nicht „jeder so vielte Tick“; das schreibt man `(every 2 …)`. Der Befund steht an der Zahl:

```fuga finding=E-TYP-09@2
(every-when
  2
  1)
```

Ein Raster als Bedingung hat seinen eigenen Code, `E-LIFT-01` ([[RASTER-41]]).

Mit einem `Bool` rechnet die Form. `t > 2` ist ab Tick 3 wahr, und bis dahin hält sie den Wert aus Tick 1:

```fuga clean value=1,1,3,4
(let [t (+ (prev t 0) 1)]
  (every-when (> t 2) t))
```

Ein Loch passt auch hier ([[TYPE-06]]):

```fuga clean unfinished=1
(every-when _ 2)
```
