---
type: rule
id: PORT-03
title: "Zwei Lese-Arten"
status: decided
source: "korpus/befunde.md E15"
decisions:
  - "[[ADR-0056]]"
implementation: "`read_port` in [[PORT-04]]; `:read :interpolated` hält am Kasten `library` (`how_read` in [[61-ports]])"
---
# PORT-03 Zwei Lese-Arten

> Wert-Ports haben im Kern zwei Lese-Arten: `:latest` (Standard, letzter Wert vor dem eigenen Tick) und `:all` (ein Eintrag pro `send` seit dem vorigen eigenen Tick, als Events mit Sendezeit).

Wortgleich aus E15 (`korpus/befunde.md`), wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 7 sagt es kürzer. Was ein Tick genau liest, sagt [[PORT-04]]. `:read :interpolated` gehört nicht zum Kern; dort hält das Modell am Kasten `library`.

Die Island `a` zählt ihre Ticks mit 120 Hz und sendet die Zahl (F2). `main` rechnet mit 60 Hz und liest in Tick 1 die Nachrichten der Ticks 0 und 1 von `a`, in Tick 2 die der Ticks 2 und 3:

```fuga clean value=-1,1,3,5
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n)
```

`:latest` ist der Standard:

```fuga clean value=-1,1,3,5
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n :read :latest)
```

`:all` gibt je `send` einen Eintrag, hier gezählt:

```fuga clean value=0,2,2,2
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(count (port a n :read :all))
```

```fuga clean open=library
(defisland a :tick 120 :out [(n Float :init 0.0)] (send 1.0 -> n))
(port a n :read :interpolated)
```

Ebenso an einem Eingang im Kopf ([[PORT-20]]):

```fuga clean open=library
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(defisland b :tick 60 :in [(n Float :from a :read :interpolated)] :out [(m Float :init 0.0)] (send n -> m))
(port b m)
```
