---
type: rule
id: DATA-44
title: "Ein Schlüssel mehrmals in `from-entries`"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_from_entries` in [[DATA-43]]"
---
# DATA-44 Ein Schlüssel mehrmals in `from-entries`

> Kommt in `ps` ein Schlüssel mehrmals vor, gilt in `(from-entries ps)` der letzte Wert am Platz des ersten, und die Runtime warnt.

Satz N97 aus Nachtrag 5, zu P22 ([[ADR-0112]]): dasselbe wie in `{…}` ([[DATA-11]]). Die Warnung zeigt das Modell nicht, wie die von [[COLL-24]].

```fuga clean value=[3|2]
(values (from-entries [(pair "a" 1) (pair "b" 2) (pair "a" 3)]))
```

```fuga clean value=["a"|"b"]
(keys (from-entries [(pair "a" 1) (pair "b" 2) (pair "a" 3)]))
```

Wer alle Werte zu einem Schlüssel will, nimmt `group-by` ([[DATA-15]]).
