---
type: rule
id: LAG-09
title: "Eine exakte Island"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`lapse_of` in [[ISLAND-28]]"
---
# LAG-09 Eine exakte Island

> Auch eine `:exact`-Island lässt Ticks aus, und in dem Tick danach ist `tick-dt` auch in ihr höchstens `:max-dt`, aber mindestens eine Periode.

Satz R9 ([[ADR-0181]]), aus 6.6 Punkt 3, das jünger ist als E13 und sagt, dass es E13 ändert. Solange nichts ausfällt, bleibt es bei [[ISLAND-28]]. Eine Island mit 120 Hz steht ab ihrem Tick 12 für 0,3 Sekunden; Tick 36 ist danach der erste, den sie rechnet, und seit Tick 11 sind 25 Perioden vergangen. Der Zusatz trifft langsame Islands: In einer mit 5 Hz ist `tick-dt` 0,2 Sekunden und bleibt es auch nach einer Lücke.

```pycon
>>> def dt(kopf, zeile, ticks):
...     text = f"""(defisland welt {kopf} :replicate :exact :out [(n Float :init 0.0)]
...       (send (seconds tick-dt) -> n) [(seconds now) (seconds tick-dt)])
...     {zeile}"""
...     return [(round(jetzt * float(kopf.split()[1])), round(d, 6)) for jetzt, d in island_values(text, 'welt', ticks)]
>>> dt(':tick 120', ';; @ 12 :stands 0.3', 14)[-3:]
[(11, 0.008333), (36, 0.1), (37, 0.008333)]
>>> dt(':tick 120 :max-dt 0.5', ';; @ 12 :stands 0.3', 14)[-3:]
[(11, 0.008333), (36, 0.208333), (37, 0.008333)]
>>> dt(':tick 5', ';; @ 24 :stands 0.5', 4)
[(0, 0.2), (3, 0.2), (4, 0.2), (5, 0.2)]
```
