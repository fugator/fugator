---
type: rule
id: COLL-35
title: "Fehlt ein Durchlauf eines fold, fehlt der fold"
status: decided
source: "ne-abschluss.md 5.2b Regel 4"
decisions:
  - "[[ADR-0052]]"
implementation: "jeder Aufruf braucht alles, was er rechnet (`evaluate` in [[20-expressions]])"
---
# COLL-35 Fehlt ein Durchlauf eines `fold`, fehlt der `fold`

> Fehlt ein Durchlauf eines `fold`, fehlt der `fold`.

Der vierte Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Scheitert der Delegate für ein Element, hat der `fold` in diesem Tick keinen Wert. Hier scheitert er am Element 2 an `raise` ([[FAIL-14]]):

```fuga clean value=_
(fold 0 [1 2 3] (fn [a x] (if (= x 2) (raise "zwei") (+ a x))))
```

Fehlt nichts, ist sein Wert die Summe:

```fuga clean value=6
(fold 0 [1 2 3] (fn [a x] (if (= x 4) (raise "vier") (+ a x))))
```

Was für ein Element eines `for-each` gilt, dessen Körper scheitert, sagt [[EACH-37]].
