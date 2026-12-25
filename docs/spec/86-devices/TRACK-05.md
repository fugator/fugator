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

> Sieht der Sensor den Kopf oder eine Hand nicht, steht dort die Lage, die er vermutet, sonst die letzte, die dort stand, und beim ersten Mal `pos`.

Satz N5 zu F3, Antwort A ([[ADR-0169]], Karte 3). Sensoren wie die Azure Kinect vermuten ein verdecktes Gelenk oft selbst; was sie melden, gesehen oder vermutet, steht im `Body`. So hat ein Programm immer eine Hand und braucht dafür kein `match`.

Fünf Messungen einer Person, die erst mit der Hand hinter dem Rücken dasteht: keine Hand, gesehen, keine, vermutet, keine:

```pycon
>>> da, hand, vermutet = {'pelvis': (0, 0, 2000)}, {'right palm': (-500, -750, 1500)}, {'right palm': (-250, 0, 2000)}
>>> messungen = [[('A', {**da, **mehr})] for mehr in ({}, hand, {}, vermutet, {})]
>>> [str(dict(b.fields)['hand-right']) for b, in tracked(messungen)]
['(0.0 0.0 2.0)', '(0.5 0.75 1.5)', '(0.5 0.75 1.5)', '(0.25 0.0 2.0)', '(0.25 0.0 2.0)']
```

Beim Kopf ist es ebenso:

```pycon
>>> da = {'pelvis': (0, 0, 2000)}
>>> [str(dict(b.fields)['head']) for b, in tracked([[('A', da)], [('A', {**da, 'head': (0, -625, 2000)})], [('A', da)]])]
['(0.0 0.0 2.0)', '(0.0 0.625 2.0)', '(0.0 0.625 2.0)']
```
