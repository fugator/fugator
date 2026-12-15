---
type: rule
id: COLL-02
title: "Eine Sammlung, wo ein Element erwartet wird, ist ein Fehler"
status: decided
source: "kern 5.2 Nr. 3 (W4)"
decisions:
  - "[[ADR-0052]]"
implementation: "`mismatch` in [[54-types]]: eine Sammlung, wo ein Element erwartet wird; den Befund gibt [[COLL-03]]"
---
# COLL-02 Eine Sammlung, wo ein Element erwartet wird, ist ein Fehler

> Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each`.

kern 5.2 Nr. 3, wörtlich ([[ADR-0052]], Z15). Welcher Fehler das ist, sagt [[COLL-03]]: `E-TYP-06`. Ob ein Operator ein Element erwartet, sagt seine Signatur ([[54-types]]):

```fuga finding=E-TYP-06@1
(+ [1 2] 1)
```

```fuga finding=E-TYP-06@2
(let [xs [1 2]]
  (* xs 2))
```

Mit `for-each`, wie der Vorschlag sagt, ist die Rechnung bestimmt:

```fuga clean value=[2|3]
(for-each [x [1 2]] (+ x 1))
```
