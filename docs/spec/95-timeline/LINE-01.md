---
type: rule
id: LINE-01
title: "Eine Timeline"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`scan_timeline` in [[95-timeline]]; den doppelten Namen meldet [[MOD-15]]"
---
# LINE-01 Eine Timeline

> `(Timeline name teil …)` ist eine Deklaration; ein Teil ist ein `Track`, ein `Loop` oder ein `Marker`.

Aus T1 des Pakets ([[ADR-0145]], Karte 4). Sie steht auf oberster Ebene wie ein Gerät ([[TICK-05]]), und ihr Name ist im Programm eindeutig ([[MOD-15]]):

```fuga clean value=0.5
(Timeline stueck
  (Track licht (Key 0:00 0.0) (Key 0:10 1.0))
  (Loop 0:00 0:20)
  (Marker sturm 2:00))
(track stueck.licht (seconds 5.0))
```

```fuga finding=E-NAME-02@2
(Control stueck :default 0.5)
(Timeline stueck (Marker sturm 2:00))
(control stueck)
```

Ohne einen Teil ist sie eine Uhr, die man anhalten kann:

```fuga clean value=0.0,0.01666666753590107
(Timeline uhr)
(seconds (playhead uhr))
```

Ein `use` bringt sie wie jede Deklaration ([[MOD-14]]), auch mit Vorsatz:

```fuga clean value=0.5
(module haupt)
(use stuecke :as s)
(track s/stueck.licht (seconds 5.0))
;; ---
(module stuecke)
(defop licht [] -> Float 1.0)
(Timeline stueck (Track licht (Key 0:00 0.0) (Key 0:10 (licht))))
```

```fuga finding=E-NAME-07@3,E-NAME-07@4,E-NAME-07@5
(module haupt)
(use stuecke :only [eins])
(let [k (playhead stueck)
      a (passed? stueck.sturm k)]
  (track stueck.licht k))
;; ---
(module stuecke)
(defop eins [] -> Int 1)
(Timeline stueck (Track licht (Key 0:00 0.0)) (Marker sturm 2:00))
```

Die Wörter darin gehören der `Timeline`, auch wo ein Modul einen Fall so nennt:

```fuga clean value=0.5
(module haupt)
(use stuecke)
(defenum Kopf (Loop) (Stop))
(track stueck.licht (seconds 5.0))
;; ---
(module stuecke)
(defenum Teil (Key) (Track) (Loop))
(Timeline stueck (Track licht (Key 0:00 0.0) (Key 0:10 1.0)) (Loop 0:00 0:10))
```

Ohne Namen oder nicht auf oberster Ebene steht keine Deklaration da, die das Modell kennt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Timeline)
1
```

```fuga clean open=library
(let [x (Timeline stueck)] 1)
```

Wo sonst ein Gerät oder eine Island steht, ist eine `Timeline` keine:

```fuga finding=E-PORT-03@2
(Timeline stueck (Track licht (Key 0:00 0.0)))
(port stueck licht)
```
