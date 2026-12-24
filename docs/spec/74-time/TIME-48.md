---
type: rule
id: TIME-48
title: "Uhrzeit und Datum in hash"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`words` in [[RAND-06]]"
---
# TIME-48 Uhrzeit und Datum in hash

> Ein `WallTime` und eine `TimeOfDay` geben `hash` ihre Mikrosekunden als zwei Wörter, das untere zuerst, ein `Date` die Zahl seiner Tage seit dem 1.1.1970 als eines.

Satz N122 aus dem zweiten Nachtrag des Pakets ([[ADR-0133]]); er ergänzt die Liste, nach der [[RAND-06]] mischt. Halb sieben sind 66 600 000 000 Mikrosekunden, der 22.12.2026 ist der Tag 20 809:

```fuga clean value=true
(= (hash 18:30) (hash -2119476736 15))
```

```fuga clean value=true
(= (hash 2026-12-22) (hash 20809))
```

```fuga clean value=true
(= (hash wall-clock) (hash 1736581184 418621))
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
```
