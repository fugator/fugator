---
type: rule
id: COLL-31
title: "fold und iterate-until sind die Grundoperatoren"
status: dropped
source: "befunde E2"
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_fold` in [[COLL-34]] und `eval_iterate_until` in [[COLL-40]]; `eval_filter` und `eval_iterate` in [[COLL-33]] über `folded`"
---
# COLL-31 `fold` und `iterate-until` sind die Grundoperatoren

> Semantische Grundoperatoren sind `fold` und `iterate-until`; `filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[COLL-32]] sagt, dass `fold` und `iterate-until` die Grundoperatoren sind; was `filter` und `iterate` ergeben, sagt [[COLL-33]], und dass das Modell sie über `fold` rechnet, seine Prosa. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der Satz aus E2, den Z15 an die Stelle von kern 5.3 Nr. 2 setzt ([[ADR-0052]]). Was das Modell daraus macht, sagen [[COLL-32]] und [[COLL-33]]. `filter` ist ein `fold`, der behält, was die Bedingung erfüllt; beide ergeben dasselbe:

```fuga clean value=[2|3]
(filter [1 2 3] (fn [x] (< 1 x)))
```

```fuga clean value=[2|3]
(fold (list Int) [1 2 3] (fn [a x] (if (< 1 x) (append a [x]) a)))
```
