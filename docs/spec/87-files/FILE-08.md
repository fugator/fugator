---
type: rule
id: FILE-08
title: "Der Host spielt in seinem Takt"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`followed` in [[FILE-10]]"
---
# FILE-08 Der Host spielt in seinem Takt

> In einer Island im Bildtakt spielt der Host den Ton in seinem eigenen Takt weiter, solange die Stelle, an der er ist, höchstens 40 ms von `t` entfernt ist.

Satz N8 zu P9 ([[ADR-0133]]). Zu P9. In jedem Tick vergleicht er, wo er ist, mit der Zeit, die das Programm nennt; 40 ms Unterschied hört und sieht man nicht. Läuft `t` mit der Show, ist es höchstens ein Tick, und der Ton hat keine Lücke:

```pycon
>>> [how for how, place in followed([(k, k) for k in range(6)])]
['wartet', 'spielt', 'spielt', 'spielt', 'spielt', 'spielt']
```

Genau 40 ms sind noch erlaubt, hier 2,4 Ticks:

```pycon
>>> followed([(0, 0), (1, 2.4), (2, 3.4)]), followed([(0, 0), (1, 2.5), (2, 3.5)])
([('wartet', 0), ('spielt', 0), ('spielt', 1)], [('wartet', 0), ('springt', 2.5), ('spielt', 3.5)])
```
