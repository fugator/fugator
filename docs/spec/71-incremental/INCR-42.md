---
type: rule
id: INCR-42
title: "Eine Animation zu lesen ist klein"
status: proposed
decisions:
  - "[[ADR-0171]]"
implementation: "`LOOPS` in [[INCR-17]] nennt `anim-at` nicht"
---
# INCR-42 Eine Animation zu lesen ist klein

> `anim-at` ist klein.

Die Antwort auf die Karte vom 25.12.2026 ([[ADR-0171]]). [[INCR-15]] nennt eine Rechnung auf einer Animation nicht, und [[ADR-0112]] sagt nur von `points` und `length-of`, dass über eine Kurve läuft, wer sie liest; die Regel ist damit eine Ausnahme vom Wortlaut von INCR-15. Eine Animation ist dazu da, dass eine Show sie mit `now` abspielt; wie `first` an einer Liste nimmt `anim-at` daraus nur, was zu seiner Zeit gilt ([[ANIM-08]]). Darum gibt `check` keinen Hinweis ([[INCR-28]]):

```fuga clean value=1.0,1.0000102519989014
(defrecord Wert (t Duration) (v Float))
(let [start (prev start now)
      a (anim (list (Wert :t (seconds 0) :v 1.0) (Wert :t (seconds 3) :v 1.0)
                    (Wert :t (seconds 6) :v 2.0) (Wert :t (seconds 9) :v 2.0)))]
  (match (anim-at a (- now start)) ((Some k) k.v) (_ 0.0)))
```

Der Bericht zeigt die Liste und die Animation, die stehen, und `anim-at` nicht:

```pycon
>>> report("""(defrecord Wert (t Duration) (v Float))
... (let [a (anim (list (Wert :t (seconds 0) :v 1.0))) n (+ (prev n 0) 1)]
...   (match (anim-at a (seconds n)) ((Some k) k.v) (_ 0.0)))""")
L S S S  (anim (list (Wert :t (seconds 0) :v 1.0)))
L S S S  (list (Wert :t (seconds 0) :v 1.0))
```

Baut das Programm die Animation in jedem Tick neu, steht der Hinweis dort, wo sie gebaut wird ([[INCR-17]]), und an der Liste:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@4
(defrecord Wert (t Duration) (v Float))
(match (anim-at
         (anim
           (list (Wert :t (seconds 0) :v (seconds now))))
         (seconds 1))
  ((Some k) k.v) (_ 0.0))
```
