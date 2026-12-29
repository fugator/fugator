---
type: rule
id: FALLBACK-17
title: "Eine andere Show auf denselben Lampen"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Ein Lauf des Modells kennt nur eine Show; welche davor lief, weiß der Host"
---
# FALLBACK-17 Eine andere Show auf denselben Lampen

> Beginnt auf demselben Rechner eine andere Show, gelten an Wänden und Lampen bis dahin die Ausgaben der alten mit ihren Ketten, und mit dem Beginn der neuen gilt für deren Wände und Lampen [[FALLBACK-05]].

Zu #895, Punkt 5 ([[ADR-0176]]). Zwischen zwei Shows wählt jemand das nächste Programm aus, und es lädt noch. In dieser Zeit rechnet keine der beiden. Der Saal bleibt trotzdem hell: Was die alte Show zuletzt gab, bleibt stehen, und ihre Ketten zählen weiter, seit wann nichts Neues kam ([[FALLBACK-04]]). Der Nebel der alten geht also von selbst aus. Beginnt die neue, ist jede ihrer Lampen dunkel und jede Wand schwarz, bis ihr Programm etwas gibt, und ihre Ketten zählen von da an.

Hier geht der Nebel zwei Sekunden nach der letzten Ausgabe aus, gleich ob das Programm noch rechnet:

```pycon
>>> alt = '(DmxOut b :universe 1 :in [(saal Float :at 1) (nebel Float :at 2 :fallback [:hold 2.0 (value 0.0)])])\n'
>>> islands = run_until(alt + '(do (output b.saal 1.0) (output b.nebel 1.0))', 1)
>>> [channels(islands, 'b', SECOND * s)[:2] for s in (1, 2, 600)]
[[255, 255], [255, 0], [255, 0]]
>>> neu = run_until('(DmxOut b :universe 1 :in [(saal Float :at 1)])\n1', 1)
>>> channels(neu, 'b', 0)[:2]
[0, 0]
```

Lampen, an die nur die alte Show gesendet hat, regelt [[FALLBACK-20]]. Dieselbe Show in einer neuen Fassung ist ein Swap und keine andere: Dort bleibt, was gleich heißt, wie es ist ([[DEVICE-53]]).
