---
type: rule
id: RESET-07
title: "Die Bedingung ist ein Bool"
status: interpretation
source: "Auslegung von „eine Bedingung `c`“ ([[RESET-01]], [[ADR-0080]]) nach [[IF-04]]; ein Beispiel dazu steht in [[ADR-0063]] unter „Beispiele, die nicht im Dokument standen“"
implementation: "`condition_type` im Prüfer der Typen ([[54-types]]), der Befund in [[TYPE-04]]"
---
# RESET-07 Die Bedingung ist ein `Bool`

> Die Bedingung von `reset-when` ist ein `Bool`; anderes ist ein Fehler.

Eine Auslegung nach [[IF-04]], das dasselbe für `if` sagt. [[RESET-01]] spricht nur von „einer Bedingung `c`“. Der Eintrag in [[ADR-0063]] hält zu [[54-types]] schon ein Beispiel fest, `(reset-when 1 2)` mit `E-TYP-09` ([[TYPE-04]]); den Satz dazu gab es nicht.

Eine Zahl ist keine Bedingung. Der Befund steht an ihr, hier in Zeile 2, und nicht am Kopf der Form:

```fuga finding=E-TYP-09@2
(reset-when
  1
  2)
```

Mit einem `Bool` rechnet die Form. `t = 3` ist in Tick 3 wahr, und die Zählung beginnt dort neu:

```fuga clean value=1,2,1,2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [n (+ (prev n 0) 1)] n)))
```

Ein Raster als Bedingung hat seinen eigenen Code, `E-LIFT-01` ([[RASTER-41]]).

Events sind kein `Bool`, auch wenn sie nach einem Cue klingen. Sie sind eine Sammlung, also ist es `E-TYP-06` ([[COLL-03]]):

```fuga finding=E-TYP-06@3
(defisland takt :tick 60 :out [(e (Events Int))]
  (send 1 -> e))
(reset-when (port takt e) 2)
```

Ob in diesem Tick etwas ankam, sagt ihre Anzahl ([[COLL-74]]), bei einem Trigger `fired?` ([[SRC-20]]). Nach Tick 1 kommt in jedem Tick ein Event, und die Zählung beginnt jedes Mal neu:

```fuga clean value=1,1,1
(defisland takt :tick 60 :out [(e (Events Int))]
  (send 1 -> e))
(reset-when (> (count (port takt e)) 0)
  (let [n (+ (prev n 0) 1)] n))
```

Ein Loch passt auch hier ([[TYPE-06]]):

```fuga clean unfinished=1
(reset-when _ 2)
```
