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

> Bleibt `t` in einer Island stehen, die Samples rechnet, gibt `(audio q t)` dort in jedem Tick dieselben Samples; still und wartend ist nur eine Stimme an einem Ausgang.

Zu #1107, Punkt 2 ([[ADR-0183]]). Samples rechnet eine Island im Sample-Takt, je Tick eines, oder mit `:tick (block n :of f)`, je Tick `n` ab der Stelle `t` ([[FILE-19]]); `sample_at` gibt das eine oder das erste der `n`. [[FILE-10]] spricht von einer Stimme, die der Host abspielt. Eine Island rechnet mit Samples, und das Sample an einer Stelle ist eine Zahl wie jede andere: Wer aus einer Datei eine Kurve liest, will an derselben Stelle denselben Wert und nicht 0. Ein Lautsprecher macht aus einer Zahl, die sich nicht ändert, keinen Ton; ein Block, der immer wieder derselbe ist, brummt. Wer dort Stille will, nimmt mal 0, solange die Zeit steht.

```pycon
>>> gong = medium('Sound')(read('(Sound :duration 1.5)')[0])
>>> zeiten = [0, 0, SECOND // 48000, SECOND // 48000]
>>> [sample_at(gong, t, False, 48000) for t in zeiten]
[0, 0, 1, 1]
>>> followed(list(enumerate(zeiten)))[1]
('wartet', 0)
```
