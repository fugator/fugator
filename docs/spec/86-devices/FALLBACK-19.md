---
type: rule
id: FALLBACK-19
title: "Wenn `play` endet"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`when_play_ends` sagt, was gilt; wann `play` endet, weiß der Host"
---
# FALLBACK-19 Wenn `play` endet

> Endet `play`, gilt an jeder Lampe mit `:fallback` sofort der letzte Schritt ihrer Kette; jede andere behält ihren letzten Wert.

Antwort A der Karte 2, „Sofort ihr letzter Schritt“ ([[ADR-0176]], zu #895, Punkt 6). Über Art-Net merkt eine Nebelmaschine nicht, dass niemand mehr sendet; sie nebelte weiter. Der letzte Schritt ist der sichere Wert der Lampe, und niemand wartet beim Beenden auf ihn: Der Nebel geht aus, das Notlicht geht an, der Rest des Saals bleibt, wie er ist. Mit diesen Werten geht das letzte Paket hinaus:

```pycon
>>> licht = """(DmxOut buehne :universe 1
...   :in [(nebel    Float :at 40 :fallback [:hold 2.0 (value 0.0)])
...        (notlicht Float :at 41 :fallback [:hold 30.0 (value 0.5) 5.0 (value 1.0)])
...        (front    Float :at 42)
...        (saal     Float :at 43 :fallback [(value 0.0) 1.0 :hold])])"""
>>> [when_play_ends(licht, f'buehne.{lampe}') for lampe in ('nebel', 'notlicht', 'front', 'saal')]
['(value 0.0)', '(value 1.0)', ':hold', ':hold']
```

Es zählt der letzte Schritt, der dasteht, auch wenn einer davor nie zu Ende ginge. Hier hält die Kette ohne Dauer; fällt nur das Programm aus, läuft der Nebel weiter, und erst mit `play` geht er aus:

```pycon
>>> nebel = '(DmxOut buehne :universe 1 :in [(nebel Float :at 40 :fallback [:hold (value 0.0)])])'
>>> shown_after(nebel, 'buehne.nebel', 3600.0), when_play_ends(nebel, 'buehne.nebel')
(':hold', '(value 0.0)')
```

`:hold` als letzter Schritt ist der Wert, der zuletzt kam ([[FALLBACK-02]]): Steht der Saal bei `[(value 0.0) 1.0 :hold]` gerade auf 0, ist er am Ende wieder so hell, wie das Programm ihn zuletzt gab.

`play` endet auch mit Strg-C und wenn jemand sein Fenster schließt. Ein Empfänger von sACN hört, dass niemand mehr sendet; was er dann tut, ist an ihm eingestellt. Stürzt der Rechner ab oder fehlt der Strom, kann niemand mehr etwas schicken. Beginnt eine andere Show, ohne dass `play` endet, gilt [[FALLBACK-17]].

## Modell

```python
def when_play_ends(text, target):
    """What a lamp of this program gets when play ends: the last step of its chain, and without one what came last."""
    step, lasts = chain_in(':show', island_heads(read(text)).sinks[target])[-1]
    return text_of(step)
```
