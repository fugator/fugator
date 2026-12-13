---
type: rule
id: COLL-26
title: "Ein voller Ring ersetzt das älteste Element"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`filled` in [[COLL-24]]"
---
# COLL-26 Ein voller Ring ersetzt das älteste Element

> Ist ein Pool mit `:overflow :ring` voll, ersetzt ein neues Element das, dessen Platz am längsten belegt ist.

N25 ([[ADR-0052]], P12). Am längsten belegt heißt am frühesten belegt, in der Ordnung des Belegens: `:init` nach Platz, danach jedes `append` in der Reihenfolge seiner Elemente. Kommen in einem Tick mehr neue Elemente, als der Pool fasst, bleiben die letzten.

Das Beispiel aus P12 mit Zahlen: Drei Plätze werden in Tick 1, 2 und 3 mit 1, 2 und 3 belegt. In Tick 4 leert `filter` Platz 1, und `append` füllt ihn mit 4. In Tick 5 ersetzt 5 die 1, die am längsten belegt ist; ein Ringzeiger, der nach dem zuletzt beschriebenen Platz weiterzählt, ersetzte die 3. In Tick 6 kommen 6, 7, 8 und 9: 6, 7 und 8 verdrängen 3, 4 und 5, und 9 verdrängt 6. Es bleiben 7, 8 und 9:

```fuga clean value=<1|_|_>,<1|2|_>,<1|2|3>,<1|4|3>,<5|4|3>,<8|7|9>
(let [t (+ (prev t 0) 1)
      ps (append (filter (prev ps (pool Int :capacity 3 :domain :cpu :overflow :ring))
                         (fn [p] (if (= t 4) (not (= p 2)) true)))
                 (if (< t 6) [t] [6 7 8 9]))]
  ps)
```
