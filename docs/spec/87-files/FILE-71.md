---
type: rule
id: FILE-71
title: "`age` an einer Quelle"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`since_heard` in [[86-devices]]"
---
# FILE-71 `age` an einer Quelle

> `(age q)` ist an ihr die Zeit, seit ihr letzter Inhalt angekommen ist.

Satz N71 zu P14 ([[ADR-0133]]). Zu P14. In Ticks von `show`; der Inhalt von Zeile 4 kommt in Tick 3 von `main` an, zwei Ticks nach dem, in dem er kam:

```fuga clean value=0,2,4,2,4
(File a :file "a.json" :type Int :else 1 :watch true)
(round-int (* 120.0 (seconds (age a))))
;; @ 0 a 2
;; @ 4 a 3
```

Dass die Datei verschwindet, ist kein Inhalt; davor zählt die Zeit, seit die Quelle im Programm steht ([[DEVICE-48]]):

```fuga clean value=0,2,4,6
(File a :file "a.json" :type Int :else 1 :watch true)
(round-int (* 120.0 (seconds (age a))))
;; @ 0 a 2
;; @ 2 a :gone
;; @ 4 a :unreadable
```

```fuga clean value=0,2,4
(File a :file "a.json" :type Int :else 1 :watch true)
(round-int (* 120.0 (seconds (age a))))
```
