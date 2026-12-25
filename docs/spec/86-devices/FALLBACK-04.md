---
type: rule
id: FALLBACK-04
title: "Es zählt, seit wann nichts Neues kam"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`step_now` in [[FALLBACK-03]] zählt ab dem letzten, was ankam"
---
# FALLBACK-04 Es zählt, seit wann nichts Neues kam

> Es zählt nur, seit wann der Ausgang kein neues Bild oder der Eintrag keinen neuen Wert bekommen hat, gleich aus welchem Grund.

Satz S14d zu P14 ([[ADR-0125]]); 6.3 Punkt 1 sagt: „Eine Regel für jede Ursache.“ Hier fehlt dem `output` ab dem dritten Tick der Wert. Er bleibt aus ([[EFFECT-12]]), und zwei Sekunden nach dem letzten Wert geht der Nebel aus. Gibt das Programm von sich aus nichts mehr aus, zählt es ebenso, und kommt wieder ein Wert, gilt er sofort:

```pycon
>>> geraet = '(DmxOut buehne :universe 0 :in [(nebel Float :at 1 :fallback [:hold 2.0 (value 0.0)])])\n'
>>> for programm in ('(let [n (+ (prev n 0) 1)] (output buehne.nebel (if (< n 3) 1.0 (raise "kaputt"))))',
...                  '(let [n (+ (prev n 0) 1)] (when (< n 3) (output buehne.nebel 1.0)))'):
...     islands = run_until(geraet + programm, 5)
...     letzter = islands.given['buehne.nebel'][-1][0]
...     [channels(islands, 'buehne', letzter + SECOND * s // 10)[0] for s in (0, 19, 20, 600)]
[255, 255, 0, 0]
[255, 255, 0, 0]
>>> islands = run_until(geraet + '(let [n (+ (prev n 0) 1)] (when (or (= n 1) (= n 300)) (output buehne.nebel 1.0)))', 300)
>>> [channels(islands, 'buehne', SHOW.time(k))[0] for k in (0, 200, 300, 598)]
[255, 255, 0, 255]
```
