---
type: rule
id: IFACE-04
title: "Ein Typparameter"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Interfaces (Kasten `interfaces` in [[59-interfaces]])"
---
# IFACE-04 Ein Typparameter

> Ein eigenes Interface hat einen Typparameter.

Aus P1 ([[ADR-0036]]); kern 2 Nr. 6 und W10 zeigen `(definterface Lerp [t] …)`. Gültig:

```fuga clean open=library
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
```

Ob es mehrere geben darf, wie `[a b -> c]` in `22-pga`, fragt [[NR-41]]. Bis zur Antwort ist das kein Fehler, und das Modell hält dort an; heute hält es schon vorher an, weil es `definterface` nicht kennt:

```fuga clean open=library
(definterface Mul [a b -> c]
  (* [(x a) (y b)] -> c))
```

Die eingebauten Rechnungen mit Vektoren, etwa `(* v 2.0)` (W4), betrifft das nicht; sie gehören zur Bibliothek (NM).
