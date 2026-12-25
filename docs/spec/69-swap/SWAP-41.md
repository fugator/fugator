---
type: rule
id: SWAP-41
title: "Zweige in einer Stelle"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`segment` ([[69-swap]]) liest den Zweig, `branches` findet ihn"
---
# SWAP-41 Zweige in einer Stelle

> Einen Zweig nennt eine Stelle bei einem `if` mit `(then)` oder `(else)`, bei einem `match` oder einem `xfade` mit seinem Fall oder, wo ihn keiner allein nennt, mit seinem Muster, in dem jeder Name `_` ist.

Satz 9 ([[ADR-0144]]), nach N8 („Zweig als Fall `(Sturm)`“) und [[SWAP-09]]. Ein umbenannter Fall verliert den Zustand seines Zweigs ([[SWAP-21]]); ein Zuordnungshinweis trägt ihn hinüber:

```fuga clean value=1,2,12,22
(defenum Look (Ruhe) (Sturm))
(let [t (+ (prev t 0) 1)]
  (match (Sturm)
    ((Ruhe) 0)
    ((Sturm) (let [n (+ (prev n 0) 1)] n))))
;; === swap 2
(Moved [main (Sturm)] [main (Orkan)])
(defenum Look (Ruhe) (Orkan))
(let [t (+ (prev t 0) 1)]
  (match (Orkan)
    ((Ruhe) 0)
    ((Orkan) (let [n (+ (prev n 0) 10)] n))))
```

Wo sein Fall einen Zweig nicht allein nennt, steht sein ganzes Muster da ([[SWAP-21]]). `(Sturm)` nennt hier keinen der beiden:

```fuga clean value=1,2,12,22
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 5)
  ((Sturm (Stark v)) (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main (Sturm (Stark _)) n] [main (Sturm (Stark _)) m])
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 5)
  ((Sturm (Stark v)) (let [m (+ (prev m 0) 10)] m)))
```

```fuga finding=W-SWAP-01@8 value=1,2,3,4
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 5)
  ((Sturm (Stark v)) (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main (Sturm) n] [main (Sturm) m])
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 5)
  ((Sturm (Stark v)) (let [m (+ (prev m 0) 10)] m)))
```

Wo der Fall allein genügt, nennt das ganze Muster nichts, und ebenso eines, in dem ein Name nicht `_` ist:

```fuga finding=W-SWAP-01@6,W-SWAP-01@7 value=1,2,3,4
(defenum Wetter (Klar) (Sturm (kmh Int)))
(match (Sturm 90)
  ((Klar) 0)
  ((Sturm v) (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main (Sturm _) n] [main (Sturm _) m])
(Moved [main (Sturm v) n] [main (Sturm v) m])
(defenum Wetter (Klar) (Sturm (kmh Int)))
(match (Sturm 90)
  ((Klar) 0)
  ((Sturm v) (let [m (+ (prev m 0) 10)] m)))
```

Ein Fall, der gebaut wird, ist ein Aufruf ([[SWAP-40]]); im Muster ist er keiner. `[main (Sturm (Stark _)) Stark]` nennt darum genau eines:

```fuga clean value=1,2,12,22
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(defop kmh [(w Wind)] -> Int (match w ((Leicht) 0) ((Stark v) v)))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 0)
  ((Sturm (Stark v)) (kmh (Stark (let [n (+ (prev n 0) 1)] n)))))
;; === swap 2
(Moved [main (Sturm (Stark _)) Stark] [main (Sturm (Stark _)) wind])
(defenum Wind (Leicht) (Stark (kmh Int)))
(defenum Look (Ruhe) (Sturm Wind))
(defop kmh [(w Wind)] -> Int (match w ((Leicht) 0) ((Stark v) v)))
(match (Sturm (Stark 90))
  ((Ruhe) 0)
  ((Sturm (Leicht)) 0)
  ((Sturm (Stark v)) (let [wind (Stark (let [n (+ (prev n 0) 10)] n))] (kmh wind))))
```

Der Zweig hinter `_` heißt `_`, auch wenn er jetzt seinen Fall nennt:

```fuga clean value=1,2,12,22
(defenum Look (Ruhe) (Sturm))
(match (Sturm)
  ((Ruhe) 0)
  (_ (let [n (+ (prev n 0) 1)] n)))
;; === swap 2
(Moved [main _] [main (Sturm)])
(defenum Look (Ruhe) (Sturm))
(match (Sturm)
  ((Ruhe) 0)
  ((Sturm) (let [n (+ (prev n 0) 10)] n)))
```

Die Fälle eines `cond` nennt eine Stelle wie die Zweige der Treppe, für die es steht ([[COND-07]]): den ersten mit `(then)`, den zweiten mit `(else) (then)`:

```fuga clean value=0,1,101,5,2,102 ticks=6
(let [t (+ (prev t 0) 1) s (mod t 3)]
  (cond ((= s 1) 0)
        ((= s 2) (let [n (+ (prev n 0) 1)] n))
        :else    (let [n (+ (prev n 100) 1)] n)))
;; === swap 3
(Moved [main (else) (then) n] [main (else) (then) m])
(let [t (+ (prev t 0) 1) s (mod t 3)]
  (cond ((= s 1) 5)
        ((= s 2) (let [m (+ (prev m 0) 1)] m))
        :else    (let [n (+ (prev n 100) 1)] n)))
```

Steht der Zweig im Ausdruck einer Bindung, kommt die äußerste davor, wie bei einer Zelle ([[SWAP-39]]):

```fuga clean value=1,2,12,22
(defenum Look (Ruhe) (Sturm))
(let [bild (let [k (match (Sturm)
                     ((Ruhe) 0)
                     ((Sturm) (let [n (+ (prev n 0) 1)] n)))]
             k)]
  bild)
;; === swap 2
(Moved [main bild (Sturm)] [main bild (Orkan)])
(defenum Look (Ruhe) (Orkan))
(let [bild (let [k (match (Orkan)
                     ((Ruhe) 0)
                     ((Orkan) (let [n (+ (prev n 0) 10)] n)))]
             k)]
  bild)
```

```fuga clean value=101,202,1188,2178
(defenum Look (Ruhe) (Sturm))
(let [a (match (Sturm) ((Ruhe) 0) ((Sturm) (let [n (+ (prev n 0) 1)] n)))
      b (match (Sturm) ((Ruhe) 0) ((Sturm) (let [n (+ (prev n 0) 100)] n)))]
  (+ a b))
;; === swap 2
(Moved [main a (Sturm)] [main b (Orkan)])
(Moved [main b (Sturm)] [main a (Orkan)])
(defenum Look (Ruhe) (Orkan))
(let [a (match (Orkan) ((Ruhe) 0) ((Orkan) (let [n (+ (prev n 0) 1000)] n)))
      b (match (Orkan) ((Ruhe) 0) ((Orkan) (let [n (+ (prev n 0) 10)] n)))]
  (- a b))
```

Nach dem Zweig steht sie nicht:

```fuga finding=W-SWAP-01@3 value=1,2,3,4
(let [a (if true (let [n (+ (prev n 0) 1)] n) 0)] a)
;; === swap 2
(Moved [main (then) a] [main (then) b])
(let [b (if true (let [n (+ (prev n 0) 10)] n) 0)] b)
```

Die Zweige eines `if`: Wer die Bedingung umdreht, tauscht sie.

```fuga clean value=1,2,102,202
(let [an true]
  (if an
    (let [n (+ (prev n 0) 1)] n)
    (let [n (+ (prev n 0) 10)] n)))
;; === swap 2
(Moved [main (then)] [main (else)])
(Moved [main (else)] [main (then)])
(let [an true]
  (if (not an)
    (let [n (+ (prev n 0) 10)] n)
    (let [n (+ (prev n 0) 100)] n)))
```

Ein Zweig und der Aufruf, der sein ganzer Ausdruck ist, sind zweierlei. Der Aufruf bekommt hier einen Namen; dass der Zweig schon betreten ist ([[ENTER-13]]), bleibt beim Zweig:

```fuga clean value=0,2,2,102,102
(let [t (+ (prev t 0) 1)]
  (if (< 1 t) (every-when (entered?) t) 0))
;; === swap 3
(Moved [main (then) every-when] [main (then) eintritt])
(let [t (+ (prev t 0) 1)]
  (if (< 1 t)
    (let [eintritt (every-when (entered?) t)] (+ 100 eintritt))
    0))
```

Wer nur einen der beiden Zweige nennt, lässt dem anderen keinen Platz. Was der andere hält, geht verloren, und der Swap ist abgelehnt. Zum Zustand eines Zweigs gehört auch, ob er betreten ist; das zählt überall, wo im `if` Zustand oder ein `(entered?)` steht ([[SWAP-34]]), und so auch bei einem Zweig, der noch nie lief:

```fuga clean value=1,2,3,4
(let [an true]
  (if an (let [n (+ (prev n 0) 1)] n) 0))
;; === swap 2
(Moved [main (then)] [main (else)])
(let [an true]
  (if (not an) 0 (let [n (+ (prev n 0) 10)] n)))
```

```fuga clean value=true,false,true,false,true
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 1) (entered?) (not (entered?))))
;; === swap 2
(Moved [main (then)] [main (else)])
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0) (= 1 2) (and (entered?) (= t 9))))
```

```fuga clean value=100,1,200,2,300,3
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0)
    (let [n (+ (prev n 0) 1)] n)
    (let [n (+ (prev n 0) 100)] n)))
;; === swap 4
(Moved [main (then)] [main (else)])
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 1)
    (let [n (+ (prev n 0) 100)] n)
    (let [n (+ (prev n 0) 1)] n)))
```

Fällt das `if` weg, geht mit, was in dem Zweig steht. Dass er betreten war, hat aber keinen Platz mehr. Steht Zustand oder ein `(entered?)` in dem `if`, ist das ein Verlust ([[SWAP-34]]), und der Swap wird abgelehnt:

```fuga clean value=1,1,1,1
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (every-when (entered?) t) 0))
;; === swap 2
(Moved [main (then)] [main every-when])
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (entered?) t)))
```
