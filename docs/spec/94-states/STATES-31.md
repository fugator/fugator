---
type: rule
id: STATES-31
title: "Eine Zeile, der ein Wert fehlt"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.ask`, `Tick.by_event` und `Tick.leads` in [[94-states]]"
---
# STATES-31 Eine Zeile, der ein Wert fehlt

> Fehlt in einem Tick der Wert hinter `:after` oder `:when` einer Zeile oder der ihres Ziels, trifft sie in diesem Tick nicht zu.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 4). So endet auch ein Warteschritt nicht, dem in einem Tick der Wert fehlt ([[STEP-57]]). Der Zustand gilt weiter, und die anderen Pfeile gehen; wer an einem Pfeil noch schreibt, hält damit nichts an:

```fuga clean value=1,1,3,3 unfinished=4
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :when _) (to (C) :when (= n 2))))
    ((A) 1) ((B) 2) ((C) 3)))
```

Ist der Wert wieder da, trifft sie zu. Hier fehlt die Zeit in den ersten vier Ticks; sie läuft trotzdem seit dem Beginn des Zustands, und in Tick 4 ist sie längst um:

```fuga finding=W-HINWEIS-30@4 value=1,1,1,1,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :after (if (< n 4) (raise "still") 0.05))))
    ((A) 1) ((B) 2)))
```

Stehen `:after` und `:when` an einer Zeile, braucht sie beide:

```fuga finding=W-HINWEIS-30@4 value=1,1,1,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :after 0.0 :when (if (< n 3) (raise "still") true))))
    ((A) 1) ((B) 2)))
```

```fuga finding=W-HINWEIS-30@4 value=1,1,1,2,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :after (if (< n 3) (raise "still") 0.0) :when true)))
    ((A) 1) ((B) 2)))
```

Fehlt dem Ziel der Wert, gilt die nächste Zeile, die zutrifft:

```fuga finding=W-HINWEIS-30@3 value=1,3,3
(defenum Z (A) (B) (C))
(match (states (A)
         ((A) (to (raise "wohin") :when true)
              (to (C) :when true)))
  ((A) 1) ((B) 2) ((C) 3))
```

Ebenso an einem Event: Es sucht sich die nächste Zeile, und findet es keine, ist es verbraucht ([[STATES-14]]). Das `Los` geht an den ersten beiden Zeilen vorbei nach `(C)`:

```fuga clean value=1,1,3 unfinished=6,7
(defenum Z (A) (B) (C))
(defenum T (Los))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A)
           (to (B) :on (Los) :when _)
           (to _ :on (Los))
           (to (C) :on (Los))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Los)
```

Was eine solche Zeile davor tut, tut sie; hier sendet sie, ehe ihr der Wert fehlt:

```fuga clean value=1,1,1 effects=0->p,1->p,2->p unfinished=4
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A)
           ((A) (to (B) :when (do (send n -> p) _))))
    ((A) 1) ((B) 2)))
```

Der Hinweis auf die Stelle nennt darum nur den Zustand und nicht, was ihn liest; beides nennt er, wo `start` scheitern kann ([[STATES-33]]):

```pycon
>>> davor = '(defenum Z (A) (B))\n'
>>> for text in ('(states (A) ((A) (to (B) :when (raise "x"))))', '(states (raise "x") ((A) (to (B) :when true)))'):
...     print([f.text.partition('ohne neuen Wert: ')[2] for f in fails_unseen(gather(read(f'{davor}(send {text} -> p)')))])
['der Zustand von states in Zeile 2']
['die Wirkung an p, der Zustand von states in Zeile 2']
```
