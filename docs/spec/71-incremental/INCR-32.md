---
type: rule
id: INCR-32
title: "Zellen im Körper eines for-each laufen"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "`rooted` und `waiting` in [[INCR-01]]"
---
# INCR-32 Zellen im Körper eines for-each laufen

> Eine Zelle im Körper eines `for-each` läuft, solange ihr Kontext läuft und ihr Schlüssel vorkommt, auch wenn niemand das Ergebnis des `for-each` braucht; seine Sammlung wird dafür gerechnet.

Neuer Wortlaut N5 nach P7 ([[ADR-0085]]); er folgt aus [[INCR-27]] und `kern.md` 4.1 Nr. 6 („ein Element-Körper, solange der Schlüssel vorkommt“, [[PREV-03]]). Die Zellen `c` laufen in den Ticks 1 und 2, obwohl `main` `zs` nicht braucht; liefe der `for-each` erst in Tick 3, wäre der Wert dort `[11|21]`:

```fuga clean value=[0|0],[0|0],[13|23],[14|24]
(let [n  (+ (prev n 0) 1)
      zs (for-each [x [10 20]] (let [c (+ (prev c 0) 1)] (+ x c)))]
  (if (< n 3) [0 0] zs))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       zs (for-each [x [10 20]] (let [c (+ (prev c 0) 1)] (+ x c)))]
...   (if (< n 3) [0 0] zs))''')
L L L L  (for-each [x [10 20]] (let [c (+ (prev c 0) 1)] (+ x c)))
L S S S  [10 20]
L S - -  [0 0]
```

Die Sammlung wird gerechnet, damit die Zellen ihre Kontexte haben; ein Fehler in ihr existiert dann ([[INCR-04]]). Eine Wirkung im Körper eines solchen `for-each` ist eine Wurzel wie eine Zelle ([[EFFECT-08]]).
