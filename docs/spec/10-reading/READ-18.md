---
type: rule
id: READ-18
title: "Der Punkt"
status: proposed
decisions:
  - "[[ADR-0051]]"
implementation: "kein eigener Code: `is_number` ([[READ-06]]) und `is_name` und `is_field_path` ([[READ-09]]) lesen nur `.` als Punkt"
---
# READ-18 Der Punkt

> Nur . ist ein Punkt.

Gemeint ist der Punkt in [[READ-06]] und [[READ-09]]. Kein anderes Zeichen ist dort ein Punkt, auch nicht `٫`, das Dezimalzeichen der arabischen Schrift, oder Zeichen, die wie ein Punkt aussehen, etwa der breite Punkt `．`, der Mittelpunkt `·` und der chinesische Punkt `。`. `1٫5` ist also keine Zahl und, weil es mit einer Ziffer beginnt, auch kein Name ([[READ-08]]), sondern ein Blatt wie `08:00`, in einem Ausdruck `E-BLATT-01` ([[READ-20]]); `p٫x` ist ein Name.

```fuga finding=E-BLATT-01@1
(+ 1.0 1٫5)
```

```fuga clean value=2.5
(+ 1.0 1.5)
```

```fuga clean value=3
(let [p٫x 2] (+ p٫x 1))
```

```fuga finding=E-FORM-03@1
(let [p.x 1] p.x)
```

```pycon
>>> [is_number(Atom(t, 1)) for t in ('1.5', '1٫5', '1．5', '1·5')]
[True, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('p.x', 'p٫x', 'p．x', 'p·x', '٫')]
[False, True, True, True, True]
```
