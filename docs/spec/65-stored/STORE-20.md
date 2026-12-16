---
type: rule
id: STORE-20
title: "Bitgleich nach dem Neustart"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: `left` ([[STORE-28]]) gibt dem nächsten Lauf den Wert, den das letzte `Save` schrieb, unverändert, und `at_start` ([[STORE-16]]) liest ihn"
---
# STORE-20 Bitgleich nach dem Neustart

> Was ein `Save` schreibt, liest `(stored x)` nach einem Neustart bitgleich.

Aus P10 ([[ADR-0074]], Satz N20), nach E6: „Fuga-Text im Datenordner des Projekts.“ Wie der Host den Wert schreibt, sagt der Satz nicht; er sagt nur, dass er bitgleich zurückkommt ([[NUM-01]]):

```fuga clean value=0.0,0.625
(Stored x :type Float :else 0.0)
(let [v (stored x)]
  (Save x 0.625)
  v)
;; === restart 1
```

Auch ein Wert, der als Dezimalbruch nicht endet; ein `Float` hat 32 Bit ([[NUM-01]]):

```fuga clean value=0.0,0.10000000149011612,0.20000000298023224,0.30000001192092896
(Stored f :type Float :else 0.0)
(let [v (stored f)]
  (Save f (+ v 0.1))
  v)
;; === restart 1
;; === restart 2
;; === restart 3
```
