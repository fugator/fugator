---
type: rule
id: TIME-22
title: "wall-clock"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-22 wall-clock

> `wall-clock` ist der `WallTime`, den die Wanduhr, die Uhr des Rechners, zu Beginn des Ticks zeigt.

Satz N94 zu W8 ([[ADR-0133]]). Im Modell sagt sie das Drehbuch: `;; @ k wall-clock zeit` stellt die Uhr zur Zeit des Ticks k von `show`, und von da an läuft sie mit der Show (P6 und T1 in [[ADR-0133]]). Um 18:29:59,990 in der Zone der Zeile, also 17:29:59,990 UTC, ist der nächste Tick schon nach halb sieben:

```fuga clean value=2026-12-22T17:29:59.99Z,2026-12-22T17:30:00.006666Z
wall-clock
;; @ 0 wall-clock 2026-12-22T18:29:59.990+01:00
```

In einem Tick ist sie überall gleich, und sie ist kein Zeitpunkt der Show:

```fuga clean value=true
(= wall-clock wall-clock)
;; @ 0 wall-clock 2026-12-22T18:30:00Z
```

```fuga finding=E-TYP-09@1
(< now wall-clock)
;; @ 0 wall-clock 2026-12-22T18:30:00Z
```

Sie darf springen, auch zurück, wenn der Rechner sie stellt (Z4):

```fuga clean value=2026-12-22T18:30:00Z,2026-12-22T18:30:00.016666Z,2026-12-22T18:00:00Z,2026-12-22T18:00:00.016666Z
wall-clock
;; @ 0 wall-clock 2026-12-22T18:30:00Z
;; @ 4 wall-clock 2026-12-22T18:00:00Z
```

Ohne eine solche Zeile weiß das Modell die Uhrzeit nicht und hält am Kasten `wall-clock` in [[74-time]] an, auch in den Ticks davor:

```fuga clean open=wall-clock
wall-clock
```

```fuga clean open=wall-clock
wall-clock
;; @ 1 wall-clock 2026-12-22T18:30:00Z
```

Was die Uhr liest, ist nicht umgebungsfrei ([[PURE-21]]):

```fuga finding=E-FREI-01@1
(Stored s :type WallTime :else wall-clock)
(stored s)
```

Ohne Angabe ist die Zone einer Zeile UTC:

```fuga clean value=2026-12-22T18:30:00Z
wall-clock
;; @ 0 wall-clock 2026-12-22T18:30:00
```

## Modell

```python
NAMES['wall-clock'] = lambda node, run: wall_at(run, f'wall-clock in Zeile {node.line}')[0]
GIVEN['wall-clock'] = WALL_TIME
```
