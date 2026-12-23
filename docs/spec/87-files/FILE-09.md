---
type: rule
id: FILE-09
title: "Er springt, wenn er zu weit weg ist"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`followed` in [[FILE-10]]"
---
# FILE-09 Er springt, wenn er zu weit weg ist

> Ist sie weiter entfernt, springt er mit einer Blende von höchstens einem Block nach `t`.

Satz N9 zu P9 ([[ADR-0133]]). Zu P9. Läuft `t` mit 1,05-facher Geschwindigkeit, springt der Ton etwa alle 0,8 s, das sind 49 Ticks; Zeitlupe und Rückwärts klingen zerhackt.

```pycon
>>> [k for k, (how, place) in enumerate(followed([(20 * k, 21 * k) for k in range(180)], 20 * 2.4)) if how == 'springt']
[29, 78, 127, 176]
>>> followed([(0, 100), (1, 40), (2, 41)])
[('wartet', 100), ('springt', 40), ('spielt', 41)]
```

Wie der Host dabei aus- und einblendet, rechnet das Modell nicht.
