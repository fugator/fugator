---
type: rule
id: FILE-40
title: "Wann der Host lädt"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`option_words` in [[87-files]]"
---
# FILE-40 Wann der Host lädt

> `:preload` sagt, wann der Host eine Datei lädt: `:at-start` vor dem ersten Tick, `:on-cue` vor dem Cue, der sie braucht, `:on-use`, wenn sie gelesen wird; ohne Angabe gilt `:at-start`.

Satz N40 zu N14 (c) ([[ADR-0133]]). Mit `:at-start` ist eine Datei, die da ist, ab Tick 0 zu sehen; nach einem Swap lädt der Host vor dem Umschalten, und der erste Tick der neuen Fassung sieht sie ([[MEDIA-02]]). In 37 lädt `finale` mit `:on-cue` erst vor Cue 3, und bis dahin gilt [[FILE-24]]. Wann der Host vor einem Cue lädt, weiß das Modell nicht, und bei Benutzung lädt es ohne Verzug; ein Drehbuch schreibt, wann der Inhalt da ist:

```pycon
>>> pictures('''(Video finale :file "finale.mp4" :preload :on-cue)
... (texture finale (seconds 1.0))
... ;; @ 4 finale (Video :fps 25 :duration 4.0 :size 1 1)''', 4)
[None, None, None, 25.0]
```

```fuga clean open=signatures size=1x1
(Video finale :file "finale.mp4" :preload :spaeter)
(texture finale)
```
