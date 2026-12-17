---
type: rule
id: FADE-41
title: "Elemente einer Menge blenden über `retain`"
status: decided
source: "kern 8 Nr. 4 (E3)"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_retain` in [[FADE-43]]"
---
# FADE-41 Elemente einer Menge blenden über `retain`

> Elemente einer Menge blenden über `retain`

kern 8 Nr. 4, wörtlich ohne die Quelle in Klammern ([[ADR-0070]], Z1.14); dazu [[EACH-19]] aus kern 4.5 Nr. 2. Was `retain` liefert, sagen [[FADE-42]] bis [[FADE-48]]. Ein Programm wie `03-foyer` blendet mit `alive` oder `weight`; im dritten Tick fehlt die 1, und sie steht mit halber Helligkeit hinten:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.5]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    (if r.alive 1.0 0.5)))
```
