---
type: rule
id: LINE-43
title: "track liest Clips, die rechnen"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`reads_it` in [[LINE-28]], `eval_track` in [[LINE-09]]"
---
# LINE-43 track liest Clips, die rechnen

> `track` liest auch eine Spur aus `Clip`, deren Quellen alle ein `fn` sind.

Aus dem Dokument des Pakets ([[ADR-0195]], Karte 1). Eine Ausnahme von dem, was [[LINE-28]] an einer Spur aus Filmen zeigt; die bleibt, wie sie ist, auch wenn nur eine ihrer Quellen ein Film ist:

```fuga clean value=3.0
(Timeline stueck (Track licht (Clip (fn [t] 3.0) 0:00)))
(track stueck.licht (seconds 1.0) :else 0.0)
```

```fuga finding=E-TIMELINE-02@4 size=1x1
(Video film :file "wal.mp4")
(Timeline stueck
  (Track bild (Clip film 0:00) (Clip (fn [t] (texture film t)) 0:10)))
(track stueck.bild (seconds 1.0) :else (rgba 0.0 0.0 0.0 0.0))
```
