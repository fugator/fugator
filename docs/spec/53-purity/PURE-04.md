---
type: rule
id: PURE-04
title: "Ein for-each ohne Zustand im Körper ist rein"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Ein `for-each` ohne Zustand im Körper legt keine Zelle an, und im `fn` meldet [[FN-02]] nur, was eine anlegt"
---
# PURE-04 Ein `for-each` ohne Zustand im Körper ist rein

> Ein `for-each` ohne Zustand im Körper ist rein;

Der vierte Satz von Z1 ([[ADR-0042]]) bis zum Strichpunkt. Er fährt fort: „so steht er im Korpus in einem Delegate von `fold` (`15-strich-leben`) und im `:expect` eines `Test`.“ `kern.md` 3 Nr. 1 und W3 Regel 2 zählen nur einen „`for-each` mit Zustand im Körper“ zu den Zellen ([[PURE-01]]).

Im `fn` ist dieser `for-each` erlaubt:

```fuga clean value=[2|4|6]
(let [f (fn [xs] (for-each [x xs] (* x 2)))]
  (f (list 1 2 3)))
```

Mit einem `prev` im Körper hat er Zustand, und [[PURE-01]] verlangt E-REIN-01 in Zeile 1. Über den Parameter `xs` hielte das Modell dazu an, weil es ohne Typen nicht weiß, ob `xs` ein Pool ist, über dem `check` nicht warnt ([[COLL-57]]); darum läuft der `for-each` hier über eine Liste im `fn`:

```fuga finding=E-REIN-01@1
(let [f (fn [] (for-each [x (list 1 2 3)] (prev x 0)))]
  (f))
```
