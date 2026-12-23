---
type: rule
id: IFACE-04
title: "Ein Typparameter"
status: dropped
decisions:
  - "[[ADR-0036]]"
implementation: "`one_parameter` in [[59-interfaces]]; an mehr als einem hält der Prüfer an ([[NR-41]])"
---
# IFACE-04 Ein Typparameter

> Ein eigenes Interface hat einen Typparameter.

Die Regel ist mit [[ADR-0130]] weggefallen: Dass jede andere Zahl ein Fehler ist, sagt jetzt [[IFACE-34]], und die Frage [[NR-41]] ist beantwortet. Was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Aus P1 ([[ADR-0036]]); kern 2 Nr. 6 und W10 zeigen `(definterface Lerp [t] …)`. Gültig; ein Interface allein ist eine Definition, und `main` ist leer ([[TICK-04]]):

```fuga clean
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
```

Ob es mehrere geben darf, wie `[a b -> c]` in `22-pga`, fragt [[NR-41]]. Bis zur Antwort ist das kein Fehler, und das Modell hält dort an:

```fuga clean open=NR-41
(definterface Mul [a b -> c]
  (* [(x a) (y b)] -> c))
```

Die eingebauten Rechnungen mit Vektoren, etwa `(* v 2.0)` (W4), betrifft das nicht; sie gehören zur Bibliothek (NM).
