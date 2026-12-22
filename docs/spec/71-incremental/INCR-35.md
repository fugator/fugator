---
type: rule
id: INCR-35
title: "`tick-dt` und `tick-rate` haben keine Rate"
status: proposed
decisions:
  - "[[ADR-0114]]"
implementation: "`TICKING` in [[INCR-28]] nennt, was eine Rate gibt; `tick-dt` und `tick-rate` stehen nicht darin"
---
# INCR-35 `tick-dt` und `tick-rate` haben keine Rate

> `tick-dt` und `tick-rate` haben für den Hinweis keine Rate, auch nicht, wo `retain` oder ein `xfade` mit `:time` seine Zeit mit `tick-dt` zählt.

Die Antwort auf [[NR-130]] ([[ADR-0114]]). Was mit `tick-dt` weiterzählt, ist für den Hinweis ein Zähler in Sekunden, und ein reiner Zähler hat keine Rate ([[INCR-29]], Karte F3a in [[ADR-0085]]). Der Hinweis bleibt so für das, was an `now`, `random` oder `new-id` hängt ([[INCR-13]]). Dass etwas in jedem Tick läuft, weil es mit `tick-dt` weiterzählt, zeigt `explain` ([[INCR-26]]).

Was nur `tick-dt` oder `tick-rate` liest, bekommt keinen Hinweis:

```fuga clean value=[60.0|120.0],[60.0|120.0] ticks=2
(for-each [x [1.0 2.0]] (* x tick-rate))
```

Auch nicht, was mit einer Summe von `tick-dt` rechnet, obwohl es in jedem Tick läuft:

```fuga clean
(let [t (+ (prev t 0.0) (seconds tick-dt))] (for-each [x [1.0 2.0]] (* x t)))
```

```pycon
>>> report('(let [t (+ (prev t 0.0) (seconds tick-dt))] (for-each [x [1.0 2.0]] (* x t)))')
L L L L  (for-each [x [1.0 2.0]] (* x t))
L S S S  [1.0 2.0]
```

So ist es mit den Pflanzen in SZ-12, Zeile 66, deren Alter `tick-dt` hochzählt, und mit Partikeln, die ihren Weg damit rechnen:

```fuga clean
(defrecord Pflanze (alter Float))
(let [dt (seconds tick-dt)
      g (for-each [p (prev g [(Pflanze :alter 0.0)])] (with p :alter (+ p.alter dt)))]
  (count g))
```

Ebenso, wo eine Form ihre Zeit selbst mit `tick-dt` zählt ([[FADE-43]], [[FADE-32]]):

```fuga clean value=2,2
(count (retain [1 2] :key (fn [x] x) :for 0.5))
```

```fuga clean
(defenum Look (Hell) (Dunkel))
(for-each [x [1.0 2.0]] (* x (xfade (Hell) :time 1.0 ((Hell) 1.0) ((Dunkel) 0.0))))
```

Liest derselbe Ausdruck auch `now`, hat er die Rate von `now`; ebenso ein `retain` über eine Liste, die an `now` hängt, neben der Liste selbst in Zeile 1 und dem `count` in Zeile 2:

```fuga finding=W-KOSTEN-02@1
(for-each [x [1.0 2.0]] (* x (+ (seconds now) (seconds tick-dt))))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2
(let [xs (range (round-int (seconds now)))]
  (count (retain xs :key (fn [x] x) :for 0.5)))
```
