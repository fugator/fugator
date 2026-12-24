---
type: rule
id: EACH-37
title: "Fehlt das Ergebnis eines Elements, fehlt das des for-each"
status: decided
source: "ne-abschluss.md 5.2b Regel 4"
decisions:
  - "[[ADR-0052]]"
implementation: "`eval_for_each` in [[48-for-each]]: Es rechnet alle Elemente und gibt erst dann auf"
---
# EACH-37 Fehlt das Ergebnis eines Elements, fehlt das des `for-each`

> Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`; die Zellen der anderen Elemente laufen weiter.

Der dritte Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Scheitert der Körper in einem Tick für ein Element, hat der `for-each` in diesem Tick keinen Wert, und die Zähler der anderen Elemente laufen weiter (Z14). Hier scheitert das Element 2 an `raise` (kern 9.4 leitet „kann scheitern“ aus `!` und `raise` ab); die Zähler der Elemente 1 und 3 laufen weiter, und der `for-each` hat keinen Wert. In Tick 2 scheitert es nicht mehr, und die Zähler stehen bei 3:

```fuga clean value=_,_,[3|3|3]
(let [t (+ (prev t -1) 1)]
  (for-each [x [1 2 3]]
    (let [n (+ (prev n 0) 1)]
      (if (and (= x 2) (< t 2)) (raise "zwei") n))))
```

Ob für ein Element, das scheitert, `(entered?)` später wahr ist, sagt [[EACH-38]].
