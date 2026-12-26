---
type: rule
id: FALLBACK-16
title: "Ein Loch im Ersatz"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`fallen_back` in [[FALLBACK-11]]"
---
# FALLBACK-16 Ein Loch im Ersatz

> Hängt `x` in `(value x)` an einem Loch, ist die Lampe in diesem Schritt aus (0, bei `Color` schwarz).

Zu #895, Punkt 4 ([[ADR-0176]]). Wer die Kette schreibt und den Wert noch offen lässt, darf das Programm schon laufen lassen ([[HOLE-02]]). Bis er dasteht, leuchtet die Lampe nach der Dauer davor nicht, wie vor dem ersten Wert ([[FALLBACK-05]]):

```pycon
>>> def nach(typ, x, sekunden):
...     islands = run_until(f'(DmxOut b :universe 1 :in [(l {typ} :at 1 :fallback [:hold 2.0 (value {x})])])\n(output b.l {"1.0" if typ == "Float" else "(rgb 1.0 1.0 1.0)"})', 1)
...     return channels(islands, 'b', SECOND * sekunden)[:3]
>>> nach('Float', '_', 1), nach('Float', '_', 2), nach('Float', '(+ 0.5 _)', 2)
([255, 0, 0], [0, 0, 0], [0, 0, 0])
>>> nach('Color', '_', 1), nach('Color', '_', 2)
([255, 255, 255], [0, 0, 0])
```

Kommt das Loch nicht zum Zug, gilt der Wert:

```pycon
>>> islands = run_until('(DmxOut b :universe 1 :in [(l Float :at 1 :fallback [:hold 2.0 (value (if true 1.0 _))])])\n1', 1)
>>> channels(islands, 'b', SECOND * 2)[0]
255
```

Ist er dann Unendlich oder NaN, bleibt der Kanal bei seinem letzten Wert ([[DEVICE-99]]); ohne Loch wäre er ein Fehler ([[FALLBACK-15]]):

```pycon
>>> islands = run_until('(DmxOut b :universe 1 :in [(l Color :at 1 :fallback [:hold 2.0 (value (if true (rgb (/ 1.0 0.0) 1.0 0.0) _))])])\n(output b.l (rgb 1.0 0.0 1.0))', 1)
>>> channels(islands, 'b', SECOND)[:3], channels(islands, 'b', SECOND * 2)[:3]
([255, 0, 255], [255, 255, 0])
```

`check` nennt es unter dem, was noch fehlt:

```fuga clean open=holes unfinished=1
(DmxOut buehne :universe 1 :in [(nebel Float :at 1 :fallback [:hold 2.0 (value _)])])
```
