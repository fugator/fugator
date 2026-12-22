---
type: rule
id: DEVICE-78
title: "Stereo an einem Kanal"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`played` in [[DEVICE-77]]"
---
# DEVICE-78 Stereo an einem Kanal

> An einem Gerät mit einem Kanal klingt `Stereo` als Mittel aus links und rechts.

Satz N78 zu P4 ([[ADR-0124]]).

```pycon
>>> played((0.5, 0.25), 1), played((1.0, -1.0), 1)
([0.375], [0.0])
```
