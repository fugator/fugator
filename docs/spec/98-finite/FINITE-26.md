---
type: rule
id: FINITE-26
title: "In welchem Modul die Namen liegen"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-26 In welchem Modul die Namen liegen

> `is-nan`, `finite?` und `finite` liegen in `core`.

Satz N52 aus dem Bau ([[ADR-0162]]), wie bei den anderen Namen der Bibliothek ([[LIB-02]]):

```fuga clean value=[2.0|0.0|0.0]
(use core :as c)
(let [x (/ 1.0 0.0)] [(c/finite 2.0 0.0) (if (c/finite? x) 1.0 0.0) (if (c/is-nan x) 1.0 0.0)])
```

## Modell

```python
LIBRARY_MODULES['core'].update(['is-nan', 'finite?', 'finite'])
```
