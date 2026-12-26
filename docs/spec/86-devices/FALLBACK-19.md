---
type: rule
id: FALLBACK-19
title: "Wenn `play` endet"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Wann `play` endet, weiß der Host"
---
# FALLBACK-19 Wenn `play` endet

> Endet `play`, gilt an jeder Lampe mit `:fallback` sofort der letzte Schritt ihrer Kette; jede andere behält ihren letzten Wert.

Antwort A der Karte 2, „Sofort ihr letzter Schritt“ ([[ADR-0176]], zu #895, Punkt 6). Über Art-Net und sACN merkt eine Nebelmaschine nicht, dass niemand mehr sendet; sie nebelte weiter. Der letzte Schritt ist der sichere Wert der Lampe, und niemand wartet beim Beenden auf ihn: Der Nebel geht aus, das Notlicht geht an, der Rest des Saals bleibt, wie er ist. Es ist der Schritt, der nach beliebig langer Zeit gälte:

```pycon
>>> licht = """(DmxOut buehne :universe 1
...   :in [(nebel    Float :at 40 :fallback [:hold 2.0 (value 0.0)])
...        (notlicht Float :at 41 :fallback [:hold 30.0 (value 0.5) 5.0 (value 1.0)])
...        (front    Float :at 42)
...        (saal     Float :at 43 :fallback [(value 0.0) 1.0 :hold])])"""
>>> [shown_after(licht, f'buehne.{lampe}', math.inf) for lampe in ('nebel', 'notlicht', 'front', 'saal')]
['(value 0.0)', '(value 1.0)', ':hold', ':hold']
```

Beginnt danach auf demselben Rechner eine andere Show, ohne dass `play` endet, gilt [[FALLBACK-17]]. Stürzt der Rechner ab oder fehlt der Strom, kann niemand mehr etwas schicken; dann bleibt, was das Lichtpult oder die Lampe selbst tut.
