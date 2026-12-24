---
type: rule
id: DATA-11
title: "Derselbe Schlüssel zweimal"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_map` in [[DATA-09]]"
---
# DATA-11 Derselbe Schlüssel zweimal

> Kommt in `{…}` ein Schlüssel mehrmals vor, gilt der letzte Wert am Platz des ersten, und die Runtime warnt.

Satz N32 zu P8 ([[ADR-0112]]), wie `ne-abschluss.md` es für doppelte Schlüssel sagt: „festgelegtes Ergebnis, Warnung zur Laufzeit“. Die Warnung zeigt das Modell nicht, wie die von [[COLL-24]].

```fuga clean value=[3|2]
(for-each [[k v] (entries {"a" 1 "b" 2 "a" 3})] v)
```

```fuga clean value=["a"|"b"]
(keys {"a" 1 "b" 2 "a" 3})
```
