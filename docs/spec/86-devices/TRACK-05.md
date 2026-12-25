---
type: rule
id: TRACK-05
title: "Eine Hand, die er nicht sieht"
status: decided
decisions:
  - "[[ADR-0169]]"
implementation: "`tracked` in [[TRACK-08]]"
---
# TRACK-05 Eine Hand, die er nicht sieht

> Sieht der Sensor den Kopf oder eine Hand nicht, steht dort die Lage, die er vermutet, sonst die letzte, die er gesehen oder vermutet hat, und wenn es noch keine gibt, `pos`.

Satz N5 zu F3, Antwort A ([[ADR-0169]], Karte 3). Sensoren wie die Azure Kinect vermuten ein verdecktes Gelenk oft selbst; was sie melden, gesehen oder vermutet, steht im `Body`. So hat ein Programm immer eine Hand und braucht dafür kein `match`.

Fünf Messungen einer Person, die erst mit der Hand hinter dem Rücken dasteht: keine Hand, gesehen, keine, vermutet, keine:

```pycon
>>> da, hand, vermutet = {'pelvis': (0, 0, 2000)}, {'right palm': (-500, -750, 1500)}, {'right palm': (-250, 0, 2000)}
>>> messungen = [[('A', {**da, **mehr})] for mehr in ({}, hand, {}, vermutet, {})]
>>> [str(dict(b.fields)['hand-right']) for b, in tracked(messungen)]
['(0.0 0.0 2.0)', '(0.5 0.75 1.5)', '(0.5 0.75 1.5)', '(0.25 0.0 2.0)', '(0.25 0.0 2.0)']
```

Solange er die Hand noch nie sah, geht sie mit der Mitte des Körpers. Jemand kommt mit der Hand hinter dem Rücken herein und läuft zwei Meter:

```pycon
>>> [[str(v) for f, v in b.fields if f in ('pos', 'hand-right')] for b, in tracked([[('A', {'pelvis': (x, 0, 2000)})] for x in (0, -1000, -2000)])]
[['(0.0 0.0 2.0)', '(0.0 0.0 2.0)'], ['(1.0 0.0 2.0)', '(1.0 0.0 2.0)'], ['(2.0 0.0 2.0)', '(2.0 0.0 2.0)']]
```

Hat er sie einmal gesehen, bleibt sie dort, auch wenn die Person weitergeht oder verschwindet und woanders wiedererkannt wird ([[TRACK-08]]):

```pycon
>>> gesehen, woanders = {'pelvis': (0, 0, 2000), 'right palm': (-500, -750, 1500)}, {'pelvis': (-3000, 0, 2000)}
>>> [[str(v) for f, v in b.fields if f in ('pos', 'hand-right')] for bodies in tracked([[('A', gesehen)], [], [('A', woanders)]]) for b in bodies]
[['(0.0 0.0 2.0)', '(0.5 0.75 1.5)'], ['(3.0 0.0 2.0)', '(0.5 0.75 1.5)']]
```

Beim Kopf ist es ebenso:

```pycon
>>> da = {'pelvis': (0, 0, 2000)}
>>> [str(dict(b.fields)['head']) for b, in tracked([[('A', da)], [('A', {**da, 'head': (0, -625, 2000)})], [('A', da)]])]
['(0.0 0.0 2.0)', '(0.0 0.625 2.0)', '(0.0 0.625 2.0)']
```
