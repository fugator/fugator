---
type: rule
id: COLL-35
title: "Fehlt ein Durchlauf eines fold, fehlt der fold"
status: decided
source: "ne-abschluss.md 5.2b Regel 4"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Das Modell kennt keinen Ausdruck ohne Wert (Kasten `failure` in [[50-fn]])"
---
# COLL-35 Fehlt ein Durchlauf eines `fold`, fehlt der `fold`

> Fehlt ein Durchlauf eines `fold`, fehlt der `fold`.

Der vierte Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Scheitert der Delegate für ein Element, hat der `fold` in diesem Tick keinen Wert. Hier scheitert er am Element 2 an `raise`; Scheitern kennt das Modell nicht, und `raise` gehört nicht zu seinen Formen:

```fuga clean open=library
(fold 0 [1 2 3] (fn [a x] (if (= x 2) (raise x) (+ a x))))
```

Was für ein Element eines `for-each` gilt, dessen Körper scheitert, sagt [[EACH-37]].
