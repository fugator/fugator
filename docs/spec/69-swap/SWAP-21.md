---
type: rule
id: SWAP-21
title: "Ein Zweig ohne Fall, der ihn allein nennt"
status: decided
decisions:
  - "[[ADR-0108]]"
---
# SWAP-21 Ein Zweig ohne Fall, der ihn allein nennt

> Hat ein Zweig keinen Fall, der ihn allein nennt, nennt ihn an seiner Stelle sein ganzes Muster, und jeder Name darin zählt als `_`.

Aus P1 ([[ADR-0108]]); der Satz beantwortet [[NR-40]] mit Antwort A und einer Verfeinerung: Wo sein Fall einen Zweig allein nennt, wie bei `((Weg id) …)`, bleibt es beim Fall ([[SWAP-09]]), und ein Name im Muster zählt nicht. `((Kommando (Weg id)) …)` heißt also `(Kommando (Weg _))`, und ein Zweig, dessen Muster ein Name oder `_` ist, heißt `_`.

Ob ein Fall seinen Zweig allein nennt, sagt das Muster des Zweigs, nicht, was daneben steht: Er tut es, wo in ihm kein zweiter Fall steht. `((Kommando y) …)` heißt also `Kommando`, auch neben `((Kommando (Leeren)) …)`, und `((Kommando (Weg id)) …)` heißt `(Kommando (Weg _))`, auch wo kein anderer Zweig `Kommando` nennt. So benennt ein Zweig, den der Swap dazustellt, keinen anderen um, und `n` zählt weiter:

```fuga clean value=1,2,3,13,23,33
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando y) (let [n (+ (prev n 0) 1)] n))
  (_ (let [n (+ (prev n 0) 5)] n)))
;; === swap 3
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) 0)
  ((Kommando y) (let [n (+ (prev n 0) 10)] n))
  (_ (let [n (+ (prev n 0) 5)] n)))
```

Die zwei Zweige mit dem äußeren Fall `Kommando` haben verschiedene Stellen; ein Swap an einem dritten Zweig ändert an `n` nichts:

```fuga clean value=1,2,3,4
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (_ 0))
;; === swap 2
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (_ 1))
```

Auch wo jeder Zweig einen Fall nennt, der erste aber einen zweiten in sich trägt, zählt die Zelle weiter, hier mit dem neuen Schritt:

```fuga clean value=1,2,4,6
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) id)
  ((Stift x) 0))
;; === swap 2
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 2)] n))
  ((Kommando (Weg id)) id)
  ((Stift x) 0))
```

Heißt `id` in B `x`, bleibt die Stelle dieselbe. Zwei Zellen im Körper heißen `n`, damit nicht schon der Name die Zelle findet ([[SWAP-10]]):

```fuga clean value=2,4,24,44
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (anders 0))
;; === swap 2
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg x)) (let [n (+ (prev n 0) (* 10 x))] n))
  (anders 0))
```

Ebenso ein Rest-Zweig, der `anders` heißt und nach dem Swap `rest`:

```fuga clean value=1,2,12,22
(defenum Licht (Hell) (Dunkel) (Rot))
(let [t (+ (prev t 0) 1)
      l (if (< t 100) (Rot) (Hell))]
  (match l
    ((Hell) (let [n (+ (prev n 0) 5)] n))
    (anders (let [n (+ (prev n 0) 1)] n))))
;; === swap 2
(defenum Licht (Hell) (Dunkel) (Rot))
(let [t (+ (prev t 0) 1)
      l (if (< t 100) (Rot) (Hell))]
  (match l
    ((Hell) (let [n (+ (prev n 0) 5)] n))
    (rest (let [n (+ (prev n 0) 10)] n))))
```

Heißt der innere Fall anders, `Pfad` statt `Weg`, ist es eine andere Stelle, und die Zelle ist verloren wie bei einem äußeren Fall ([[SWAP-12]]); ohne `confirm` lehnt der Swap ab, mit `confirm` beginnt sie neu:

```fuga clean value=2,4,6,8
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (anders 0))
;; === swap 2
(defenum Befehl (Leeren) (Pfad (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Pfad 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Pfad id)) (let [n (+ (prev n 0) (* 10 id))] n))
  (anders 0))
```

```fuga clean value=2,4,20,40
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (anders 0))
;; === swap 2 confirm
(defenum Befehl (Leeren) (Pfad (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Pfad 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Pfad id)) (let [n (+ (prev n 0) (* 10 id))] n))
  (anders 0))
```

Drei Paare aus dem Korpus und den Szenarien. Der Swap ändert das Bild der Pause, während `b` noch `Aus` ist; die Show zählt weiter (FP-11 aus SZ-07):

```fuga clean value=0,0,0,0,5,6,7
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 2 show))
             (_         0))]
  bild)
;; === swap 3
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 3 show))
             (_         0))]
  bild)
```

Fügt der Swap stattdessen den Zweig `((Standby) 5)` vor `_` ein, zählt sie ebenso weiter (FP-12):

```fuga clean value=0,0,0,0,5,6,7
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 2 show))
             (_         0))]
  bild)
;; === swap 3
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 2 show))
             ((Standby) 5)
             (_         0))]
  bild)
```

Ein Befehl kommt zu den Mustern im `fn` eines `fold` dazu; `striche` zählt weiter (FP-13 aus `15-strich-leben`):

```fuga clean value=1,3,0,4,9,15
(defenum Cmd (Clear) (Erase (id Int)))
(defenum Ein (Strich (x Int)) (FromCmd (c Cmd)))
(let [n       (+ (prev n 0) 1)
      ev      (if (= n 3) [(FromCmd (Clear))] [(Strich n)])
      striche (fold (prev striche 0) ev
                (fn [s e] (match e
                            ((Strich x) (+ s x))
                            ((FromCmd (Clear)) 0)
                            ((FromCmd (Erase id)) (- s id)))))]
  striche)
;; === swap 4
(defenum Cmd (Clear) (Erase (id Int)) (Undo))
(defenum Ein (Strich (x Int)) (FromCmd (c Cmd)))
(let [n       (+ (prev n 0) 1)
      ev      (if (= n 3) [(FromCmd (Clear))] [(Strich n)])
      striche (fold (prev striche 0) ev
                (fn [s e] (match e
                            ((Strich x) (+ s x))
                            ((FromCmd (Clear)) 0)
                            ((FromCmd (Erase id)) (- s id))
                            ((FromCmd (Undo)) (- s 1)))))]
  striche)
```

In der Pause ändert der Swap den Akt, der gerade nicht läuft; danach läuft er dort weiter, wo er stand, mit den neuen Schritten (FP-17 aus SZ-07 um 19:50):

```fuga clean value=0,1,2,200,200,200,12,22,32
(defenum Akt (Intro) (Malen) (Finale))
(defenum Betrieb (Aus) (Standby) (Show (a Akt)) (Pause (a Akt)))
(defop malen-akt [] -> Int
  (let [m (+ (prev m 0) 1)] m))
(let [n      (+ (prev n 0) 1)
      b      (if (< n 2) (Standby) (if (< n 4) (Show (Malen)) (if (< n 7) (Pause (Malen)) (Show (Malen)))))
      laeuft (is b Show)
      akt    (match b ((Show a) a) ((Pause a) a) (_ (Intro)))
      frisch (and laeuft (is (prev b (Aus)) Standby))
      show   (reset-when frisch
               (let [v (if laeuft
                         (match akt
                           ((Intro)  0)
                           ((Malen)  (malen-akt))
                           ((Finale) 0))
                         (prev v 0))]
                 v))
      bild   (match b
               ((Show _)  show)
               ((Pause _) (* 100 show))
               (_         0))]
  bild)
;; === swap 5
(defenum Akt (Intro) (Malen) (Finale))
(defenum Betrieb (Aus) (Standby) (Show (a Akt)) (Pause (a Akt)))
(defop malen-akt [] -> Int
  (let [m (+ (prev m 0) 10)] m))
(let [n      (+ (prev n 0) 1)
      b      (if (< n 2) (Standby) (if (< n 4) (Show (Malen)) (if (< n 7) (Pause (Malen)) (Show (Malen)))))
      laeuft (is b Show)
      akt    (match b ((Show a) a) ((Pause a) a) (_ (Intro)))
      frisch (and laeuft (is (prev b (Aus)) Standby))
      show   (reset-when frisch
               (let [v (if laeuft
                         (match akt
                           ((Intro)  0)
                           ((Malen)  (malen-akt))
                           ((Finale) 0))
                         (prev v 0))]
                 v))
      bild   (match b
               ((Show _)  show)
               ((Pause _) (* 100 show))
               (_         0))]
  bild)
```

## Modell

```python
def case_of(pattern):
    """What names a branch of a match or an xfade: its case; where its pattern is a name or nests another case, the
    whole pattern as a text, with _ for each name in it."""
    if is_call(pattern) and not any(isinstance(n, Seq) for n in pattern.items[1:]):
        return written_name(pattern.items[0].text)
    return without_names(pattern)


def without_names(pattern):
    if isinstance(pattern, Seq):
        return '(' + ' '.join([written_name(pattern.items[0].text)] + [without_names(n) for n in pattern.items[1:]]) + ')'
    return '_'
```
