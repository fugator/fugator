---
type: rule
id: LINE-27
title: "Über eine Marke springen"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-27 Über eine Marke springen

> Ist `k` kleiner als im vorigen Tick oder um mehr als vier `tick-dt` größer, und im ersten Tick, zählt statt der Stelle des vorigen Ticks die, die ein `tick-dt` vor `k` liegt.

T21 des Pakets ([[ADR-0145]], Karte 9: „A: Nein“, und P16). Ein Sprung von Tick 1 auf Tick 30 über die Marke bei Tick 12 zündet sie nicht; einer genau auf sie schon, auch zurück. Gezeigt ist der Tick, bei dem der Kopf steht, mit einem Minus, wo sie zündet:

```fuga clean value=1,2,30,-12,13,-12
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

Im ersten Tick zündet eine Marke bei 0, und eine am Anfang eines Kreises bei jedem Durchgang:

```fuga clean value=[true|false],[false|false],[false|false],[false|true],[false|false],[false|false],[false|true]
(Timeline stueck (Loop 0:00.05 0:00.1) (Marker start 0:00) (Marker runde 0:00.05))
(let [k (playhead stueck)] [(passed? stueck.start k) (passed? stueck.runde k)])
```

## Modell

```python
def came_from(before, k, dt):
    """The place from which this tick came to k."""
    return k - dt if before is None or k < before or k > before + 4 * dt else before
```
