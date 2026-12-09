---
type: rule
id: EVERY-04
title: "Zustand im Körper"
status: proposed
source: "E14 in `korpus/befunde.md` (Entscheidungen Gruppe NB, 30.11.2026)"
implementation: "kein eigener Code. Es folgt aus PREV-01, PREV-02 und EVERY-02: Was im Körper steht, rechnet nur in den Ticks, in denen er läuft, und nur dann schreibt es seine Zellen; ein `prev` auf einen äußeren Namen liest dessen Zelle, die außen in jedem Tick wechselt"
---
# EVERY-04 Zustand im Körper

> Zustand im Körper nach E5 (langsame Zellen; `prev` auf äußere Namen ist der vorige äußere Tick).

E5 ist [[ADR-0002]], im Vault [[PREV-01]] und [[PREV-02]]: `prev` blickt auf die vorige Aktivierung des Kontexts, in dem der Name berechnet wird.

Eine Zelle im Körper ist langsam: Sie wechselt nur, wenn der Körper läuft. Im Beispiel läuft der Körper in den Ticks 1, 2 und 4, und der Zähler darin zählt diese Läufe:

```fuga clean value=1,2,2,3,3
(let [an (not (prev an true))]
  (every-when an
    (let [n (+ (prev n 0) 1)] n)))
```

Ein `prev` auf einen Namen von außen liest den vorigen äußeren Tick, nicht den vorigen Lauf. Im vierten Tick ist das der Wert von `t` aus Tick 3, nicht der aus Tick 2, in dem der Körper zuletzt lief:

```fuga clean value=0,1,1,3,3
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (every-when an (prev t 0)))
```

Ein `prev` über einem Ausdruck ohne Namen hat seine Zelle am Ort des `prev` (E5), hier also im Körper: Sie ist langsam. Im vierten Tick liest es den Wert aus Tick 2, dem vorigen Lauf, und nicht den aus Tick 3 wie im Beispiel davor:

```fuga finding=W-ZUSTAND-03@3 value=0,1,1,2,2
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (every-when an (prev (+ t 0) 0)))
```
