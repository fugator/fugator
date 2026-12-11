---
type: rule
id: EACH-19
title: "Ausblenden über retain"
status: decided
source: "kern 4.5 Nr. 2 (E3)"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: `retain` gehört zur Bibliothek, und welche Operatoren auf Listen sie hat, entscheidet NM (Kasten `library` in [[20-expressions]])"
---
# EACH-19 Ausblenden über `retain`

> Ausblenden über `retain`.

Der zweite Satz von kern 4.5 Nr. 2, wörtlich ([[ADR-0052]], Z15). E3 sagt es so: „Ausblenden über Bibliotheks-Operator `retain`.“ Wer Elemente aus dem Ergebnis nehmen will, ohne dass ihr Zustand endet, nimmt `retain`; was er genau tut, gehört mit den anderen Operatoren auf Listen zu NM. Das Modell kennt ihn nicht:

```fuga clean open=library
(for-each [x (retain [1 2 3] (fn [x] (< 1 x)))]
  (prev x 0))
```
