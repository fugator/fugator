---
type: rule
id: LINE-27
title: "Über eine Marke springen"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-27 Über eine Marke springen

> Ist `k` um mehr als vier `tick-dt` kleiner oder größer als im vorigen Tick, und im ersten Tick, zählt statt der Stelle des vorigen Ticks die, die ein `tick-dt` vor `k` liegt.

T21 des Pakets ([[ADR-0145]], Karte 9: „A: Nein“, und P16). Ein Sprung von Tick 2 auf Tick 30 über die Marke bei Tick 12 zündet sie nicht; einer genau auf sie schon, auch zurück. Einen Tick zurück auf sie ist kein Sprung. Gezeigt ist der Tick, bei dem der Kopf steht, mit einem Minus, wo sie zündet:

```fuga clean value=1,2,30,-12,13,12
(defop tick [(k Duration)] -> Int (round-int (* 60.0 (seconds k))))
(Timeline stueck (Marker m 0:00.2))
(let [n (+ (prev n 0) 1)
      ziel (if (= n 1) 0.0167 (if (= n 3) 0.5 0.2))
      k (playhead stueck :to (if (or (= n 2) (= n 5)) (None) (Some (seconds ziel))))]
  (if (passed? stueck.m k) (- 0 (tick k)) (tick k)))
```

Vier Ticks auf einmal sind noch kein Sprung, wie wenn jemand einen Regler zieht; fünf sind einer:

```fuga clean value=[false|false],[true|false]
(Timeline stueck (Marker m 0:00.02))
(let [n (+ (prev n -1) 1)
      weit (fn [dt] (if (= n 0) (seconds 0.0) (seconds dt)))]
  [(passed? stueck.m (weit 0.0666)) (passed? stueck.m (weit 0.0834))])
```

Zieht jemand den Regler langsam zurück über eine Marke, zündet sie nicht, denn hinter der vorigen Stelle liegt sie nie ([[LINE-26]]):

```fuga clean value=false,false,false,false,false,false
(Timeline stueck (Marker m 0:10))
(let [n (+ (prev n -1) 1)] (passed? stueck.m (seconds (- 10.03 (* 0.008 (float n))))))
```

Im ersten Tick zündet eine Marke bei 0, und eine am Anfang eines Kreises bei jedem Durchgang, wenn der Kreis länger ist als fünf Ticks:

```fuga clean value=[true|false],[false|false],[false|false],[false|true],[false|false],[false|false],[false|false],[false|false],[false|false],[false|true],[false|false]
(Timeline stueck (Loop 0:00.05 0:00.15) (Marker start 0:00) (Marker runde 0:00.05))
(let [k (playhead stueck)] [(passed? stueck.start k) (passed? stueck.runde k)])
```

## Modell

```python
def came_from(before, k, time):
    """The place from which this tick came to k. Behind a gap every step back is a jump (LAG-19)."""
    if before is None or k - before > 4 * time.whole or before > k and (time.whole > time.beat or before - k > 4 * time.beat):
        return k - time.beat
    return before
```
