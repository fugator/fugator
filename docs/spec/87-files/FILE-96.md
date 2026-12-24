---
type: rule
id: FILE-96
title: "Dasselbe audio mehrmals"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`voices_played` in [[FILE-12]]"
---
# FILE-96 Dasselbe audio mehrmals

> Kommt dasselbe `audio` im Ton eines Ausgangs mehrmals vor, ist jedes Vorkommen eine eigene Stimme, und das n-te führt das n-te des Ticks davor weiter.

Satz N125 ([[ADR-0133]]). Aus dem dritten Nachtrag des Pakets. Ein `fn`, der zweimal aufgerufen wird, gibt zwei Töne; ohne den Satz hörte man einen:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [f (fn [t] (audio gong t))
...       t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (if (< t (seconds 0.06)) (+ (f t) (f (+ t (seconds 0.5)))) (f t))))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 5)
[['gong wartet', 'gong wartet'], ['gong spielt', 'gong spielt'], ['gong spielt', 'gong spielt'], ['gong endet', 'gong spielt'], ['gong spielt']]
```

Auch einer, der zu sich selbst addiert wird, klingt doppelt:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [g (audio gong)]
...   (output boxen (+ g g)))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 2)
[['gong wartet', 'gong wartet'], ['gong spielt', 'gong spielt']]
```
