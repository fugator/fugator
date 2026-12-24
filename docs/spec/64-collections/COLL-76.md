---
type: rule
id: COLL-76
title: "Sonst sind Events keine Liste"
status: proposed
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0150]]"
implementation: "folgt aus `expect` in [[54-types]]: `(Events T)` und `(List T)` sind zwei Typen"
---
# COLL-76 Sonst sind Events keine Liste

> Wo sonst eine Liste oder ein Pool erwartet wird, sind Events `E-TYP-09`, und ebenso eine Liste oder ein Pool, wo Events erwartet werden, außer die Stelle hat einen eigenen Code.

Satz N9 ([[ADR-0150]]), Karte 1: „Dein eigener Operator für Listen nicht, der nennt in seiner Signatur Events.“

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(defop laut [(xs (List Float))] -> Float (max-of xs :else 0.0))
(laut (port a e))
```

```fuga clean value=0.0,0.5
(defisland a :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(defop laut [(xs (Events Float))] -> Float (max-of xs :else 0.0))
(laut (port a e))
```

Einen eigenen Code hat die Zelle eines `prev` ([[TYPE-24]]):

```fuga finding=E-TYP-05@3
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(let [xs [1]]
  (prev xs (port a e)))
```

Eine Liste nimmt der Operator dann nicht mehr:

```fuga finding=E-TYP-09@2
(defop laut [(xs (Events Float))] -> Float (max-of xs :else 0.0))
(laut [0.5])
```

Wer beides braucht, hängt die Events an eine leere Liste ([[COLL-22]]):

```fuga clean value=0.0,0.5
(defisland a :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(defop laut [(xs (List Float))] -> Float (max-of xs :else 0.0))
(laut (append (list Float) (port a e)))
```

Der Grund ist der Zustand. Ein Operator, der je Element seiner Liste glättet, hielte an Events für jeden Platz einen Wert über Ticks fest, in denen dort ein anderes Event steht oder keines ([[EACH-31]]).

Ebenso zwischen zwei Zweigen und an `=`:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(count (if true [1] (port a e)))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(= [5] (port a e))
```
