---
type: rule
id: GPU-64
title: "Ein GPU-Pool in einer :exact-Island bleibt ein Fehler"
status: decided
source: "W7 Regel 3"
decisions:
  - "[[ADR-0058]]"
implementation: "Islands außer main kennt das Modell nicht (Kasten island-syntax in [[60-islands]]); siehe [[GPU-32]]."
---
# GPU-64 Ein GPU-Pool in einer :exact-Island bleibt ein Fehler

> Ein GPU-Pool in einer `:exact`-Island bleibt ein Fehler; der Ausweg ist `:domain :cpu`.

Der Satz aus W7 Regel 3, wörtlich ([[ADR-0058]], Z1.10); der Code ist `E-EXAKT-01` (Zeile 7 von kern 9.2, [[GPU-32]]). Eine Island mit `:replicate :exact` und `(pool Float :capacity 8)` darin; mit `:domain :cpu` erlaubt. Eine Island mit Angaben kennt das Modell nicht; es hält an `defisland`:

```fuga open=library
(defisland sim :replicate :exact
  (pool Float :capacity 8))
```

```fuga open=library
(defisland sim :replicate :exact
  (pool Float :capacity 8 :domain :cpu))
```
