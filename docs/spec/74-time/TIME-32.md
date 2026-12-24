---
type: rule
id: TIME-32
title: "TimeOfDay minus TimeOfDay"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`wall_pair` und `wall_value` in [[TIME-29]]"
---
# TIME-32 TimeOfDay minus TimeOfDay

> Zwei `TimeOfDay` voneinander abgezogen ergeben eine `Duration`, negativ, wenn die zweite später ist.

Satz N104 zu P3 ([[ADR-0133]]). Wie viele Minuten noch bis 18 Uhr:

```fuga clean value=12.0
(/ (seconds (- 18:00 17:48)) 60.0)
```

```fuga clean value=-720.0
(seconds (- 17:48 18:00))
```

Eine Uhrzeit plus eine Dauer gibt es nicht; über Mitternacht hinweg wüsste niemand, welcher Tag gemeint ist:

```fuga finding=E-TYP-09@1
(+ 18:00 (seconds 60.0))
```

```fuga finding=E-TYP-09@1
(- 2026-12-24 2026-12-22)
```

Auch in einem `fn`, der noch nicht weiß, womit er rechnet ([[FN-09]]):

```fuga clean value=1800.0
(let [f (fn [c] (- c 18:00))]
  (seconds (f 18:30)))
```
