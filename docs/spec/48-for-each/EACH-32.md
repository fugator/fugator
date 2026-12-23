---
type: rule
id: EACH-32
title: "Jeder andere Zustand über Events ist ebenso ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "`state_over_the_events` in [[61-ports]]; nativen Zustand kennt das Modell nicht (Kasten `library` in [[20-expressions]])"
---
# EACH-32 Jeder andere Zustand über Events ist ebenso ein Fehler

> Im Körper eines `for-each` über Events ist auch jeder andere Zustand `E-ZUSTAND-01`: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig und nativer Zustand.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Z5 ([[ADR-0052]]). Was Zustand hat, sagt ADR-0042 Z1. Ohne `:key` warnt der Prüfer dazu mit `W-ZUSTAND-02` ([[COLL-57]]):

```fuga finding=W-ZUSTAND-02@3,E-ZUSTAND-01@4
(OscIn midi :port 9000 :out [(noten (Events Int))])
(let [noten (port midi noten)]
  (for-each [n noten]
    (if (< 0 n) (entered?) false)))
```

```fuga finding=E-ZUSTAND-01@3,W-ZUSTAND-02@3
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen] (every-when true 1)))
```

Kommen die Events von einer Island des Programms, meldet der Prüfer jeden dieser Zustände, das `every-when`, das `(entered?)` in einem eigenen Zweig und das `(entered?)`, das das Bit des Elements liest ([[EACH-39]]):

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (every-when true 1))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (if (< 0 x) (entered?) false))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (entered?))
```

Ebenso ein Operator, der dieses Bit liest, am Aufruf, eine Form der Bibliothek mit Zustand und ein `for-each` im Körper, dessen eigener Körper Zustand hat:

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defop frisch [] -> Bool (entered?))
(for-each [x (port takt e) :key x]
  (frisch))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (pulse-every 2))
```

```fuga finding=E-ZUSTAND-01@4
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (port takt e) :key x]
  (count (for-each [y [1 2]]
    (entered?))))
```
