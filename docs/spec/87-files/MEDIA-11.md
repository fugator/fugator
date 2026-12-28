---
type: rule
id: MEDIA-11
title: "Ein Sample, dessen Zeit steht"
status: decided
decisions:
  - "[[ADR-0183]]"
implementation: "`sample_at` in [[FILE-07]]"
---
# MEDIA-11 Ein Sample, dessen Zeit steht

> Bleibt `t` in einer solchen Island stehen, gibt `(audio q t)` in jedem Tick dasselbe Sample; still und wartend ist nur eine Stimme an einem Ausgang.

Zu #1107, Punkt 2 ([[ADR-0183]]). „Eine solche“ ist eine im Sample-Takt oder mit `:tick (block n :of f)` ([[MEDIA-10]]). [[FILE-10]] spricht von einer Stimme, die der Host abspielt. Eine Island rechnet mit Samples, und das Sample an einer Stelle ist eine Zahl wie jede andere: Wer aus einer Datei eine Kurve liest, will an derselben Stelle denselben Wert und nicht 0. Ein Lautsprecher macht aus einer Zahl, die sich nicht ändert, keinen Ton.

```pycon
>>> gong = medium('Sound')(read('(Sound :duration 1.5)')[0])
>>> zeiten = [0, 0, SECOND // 48000, SECOND // 48000]
>>> [sample_at(gong, t, False, 48000) for t in zeiten]
[0, 0, 1, 1]
>>> followed(list(enumerate(zeiten)))[1]
('wartet', 0)
```
