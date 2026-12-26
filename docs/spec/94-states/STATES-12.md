---
type: rule
id: STATES-12
title: "Die Reihenfolge"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` und `Tick.by_event` in [[94-states]]"
---
# STATES-12 Die Reihenfolge

> Zuerst zählen die Events in ihrer Folge, dann die Zeilen ohne `:on`; von mehreren Zeilen, die zutreffen, gilt die erste im Text.

S10 des Pakets ([[ADR-0145]], P1).

```fuga clean value=1,1,1,2
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :when (= n 3)) (to (C) :when (= n 3))))
    ((A) 1) ((B) 2) ((C) 3)))
```

Auch über Gruppen hinweg zählt der Text:

```fuga clean value=1,3
(defenum Z (A) (B) (C))
(match (states (A) (_ (to (C) :when true)) ((A) (to (B) :when true)))
  ((A) 1) ((B) 2) ((C) 3))
```

Ein Event zählt vor der Zeit, auch wo seine Zeile dahinter steht. Go kommt in dem Tick, in dem die Zeit um ist:

```fuga clean value=1,1,1,3
(defenum Z (A) (B) (C))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :after 0.05) (to (C) :on (Go))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 5 pult op (Go)
```

Unter den Events gilt ihre Folge und nicht die der Zeilen:

```fuga clean value=1,3
(defenum Z (A) (B) (C))
(defenum T (Go) (Halt))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :on (Go)) (to (C) :on (Halt))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Halt)
;; @ 1 pult op (Go)
```
