---
type: rule
id: STATE-49
title: "Der Schritt von `time-scaled`"
status: proposed
decisions:
  - "[[ADR-0180]]"
---
# STATE-49 Der Schritt von `time-scaled`

> Der Schritt von `time-scaled` ist die ganze Zahl von Einheiten, die dem genauen Produkt von `tick-dt` und `f` am nächsten liegt, bei Gleichstand die gerade.

Satz N2 zu Karte 1 ([[ADR-0180]], ohne eigene Karte), wie [[TIME-11]]. So bleibt die Zeit auch nach Wochen genau: Je Tick geht höchstens eine halbe Einheit verloren, bei 60 Ticks je Sekunde in einer Woche weniger als eine Zehntelmillisekunde. In einer `Float` gezählt ginge der Takt schon nach einer Stunde falsch, denn dort ist jeder Schritt auf rund ein halbes Tausendstel eines Schlags gerundet.

Ist das Produkt eine ganze Zahl, geht nichts verloren. Hier ist die doppelt so schnelle Zeit in jedem Tick genau `now` und noch einmal so viel:

```fuga clean value=true,true,true,true
(= (time-scaled 2.0) (+ now (- now (time-scaled 0.0))))
```

Abgerundet, aufgerundet und bei Gleichstand zur geraden Zahl; ein Tick hat bei 60 Ticks je Sekunde 4.233.600.000 Einheiten:

```pycon
>>> SECOND // 60
4233600000
>>> stretched(4233600000, 0.10000000149011612), stretched(4233600000, 2.0), stretched(4233600000, -0.5)
(423360006, 8467200000, -2116800000)
>>> stretched(3, 0.5), stretched(5, 0.5), stretched(-3, 0.5), stretched(7, 0.25), stretched(5, 0.25)
(2, 2, -2, 2, 1)
```

## Modell

```python
def stretched(span, f):
    """This span times f, as the nearest whole number of units, at a tie the even one; none where f is not finite (STATE-50)."""
    return units_in(f, span) if math.isfinite(f) else 0
```
