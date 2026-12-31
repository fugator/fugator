---
type: rule
id: SWAP-11
title: "Nur bei verträglichem Typ"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
---
# SWAP-11 Nur bei verträglichem Typ

> In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.

Aus Schritt 4, Satz 4 ([[ADR-0074]], Satz N42). Was E17 entscheidet, gehört zum Ablauf eines Swaps (Kasten `shapes` in [[69-swap]]); das Modell nimmt eine Zelle nur, wo ihr Typ gleich bleibt, und hält sonst an; nur eine Zelle auf der GPU beginnt dann neu ([[SWAP-63]]):

```fuga clean open=shapes ticks=4
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Ebenso die Zelle eines `every-when`, die der Bindung folgt, deren ganzer Wert es ist ([[SWAP-18]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) t)]
  h)
;; === swap 3
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) 2.5)]
  h)
```

Welchen Typ die Zelle eines Namens hat, sagt der Startwert des `prev`, das sie liest ([[PREV-07]]), auch wo ein Loch den Typ des Namens offen lässt. Wer in einem laufenden Programm etwas durch ein Loch ersetzt, verliert den Stand also nicht: Er bleibt, solange der neue Wert fehlt ([[FAIL-07]]), und von ihm geht es weiter, sobald das Loch gefüllt ist:

```fuga clean value=1,2,_,_,12,22 unfinished=6
(let [a (+ (prev a 0.0) 0.5)
      x (+ (prev x 0) 1)]
  x)
;; === swap 2
(let [a (+ (prev a 0.0) 0.5)
      x (+ (prev x 0) _)]
  x)
;; === swap 4
(let [a (+ (prev a 0.0) 0.5)
      x (+ (prev x 0) 10)]
  x)
```

Eine Zelle, deren Typ kein Startwert sagt, etwa die eines `every-when`, hat über einem Loch noch keinen, und das Modell hält an; ebenso, wo das `prev` nur ein Feld liest:

```fuga clean open=shapes ticks=4 unfinished=6
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) t)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) _)]
  h)
```

```fuga clean open=shapes ticks=4 unfinished=4
(let [x (+ (prev x 0) 1)]
  x)
;; === swap 2
(let [x (_ (prev x.a 0))]
  x.a)
```

Ebenso die Antwort eines Warteschritts auf ein Loch ([[STEP-14]]). Ist seine Frist um, ist sie falsch; erst in der neuen Fassung wäre sie eine `Option`:

```fuga clean open=shapes ticks=5 unfinished=2,3,6
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    _))
;; === swap 3
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (or-else e 3) -> p)))
```

Bleibt sie ein `Bool`, geht der Ablauf mit ihr weiter:

```fuga clean value=(),(),(),(),() effects=-,-,-,3->p,- unfinished=2,3,6
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    _))
;; === swap 3
(sequence
  (let [e (wait-for _ :timeout 0.02)]
    (send (if e 1 3) -> p)))
```

Es zählt der Typ der Zelle, nicht der der Form, die ihren Namen bindet. Hier gibt das `let` nach dem Swap ein Float statt eines Bool, `t` bleibt ein Int und zählt weiter:

```fuga clean value=true,true,true,5.0,7.0,9.0
(let [t (+ (prev t 0) 1)] (< t 5))
;; === swap 3
(let [t (+ (prev t 0) 2)] (float t))
```

Das gilt auch für eine Bindung, die wie eine Form heißt, etwa `retain`:

```fuga clean value=true,true,true,4,5,6
(let [retain (+ (prev retain 0) 1)] (< retain 4))
;; === swap 3
(let [retain (+ (prev retain 0) 1)] retain)
```

Auch die Zelle, in der ein `xfade` mit `:time` seine Gewichte hält ([[FADE-29]]), und die eines Namens in einem Muster haben einen Typ: den dessen, worauf das `xfade` blickt, und den des Payloads:

```fuga clean open=shapes ticks=4
(defenum Look (Hell) (Dunkel))
(let [l (if (< 0 1) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.1 ((Hell) 1.0) ((Dunkel) 0.25))))
;; === swap 3
(defenum Licht (Hell) (Dunkel))
(let [l (if (< 0 1) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.1 ((Hell) 1.0) ((Dunkel) 0.25))))
```

```fuga clean open=shapes ticks=4
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)
      b (Weg t)]
  (match b ((Weg id) (< (prev id 0) 5)) (_ true)))
;; === swap 3
(defenum Befehl (Leeren) (Weg (id Float)))
(let [t (+ (prev t 0) 1)
      b (Weg (float t))]
  (match b ((Weg id) (< (prev id 0.0) 5.0)) (_ true)))
```

Das gilt auch, wo das `prev` nur ein Feld des Namens liest: Es liest die Zelle des Namens ([[PREV-02]]), und die hält den ganzen Record. Hier bekommt er ein Feld:

```fuga clean open=shapes ticks=4
(defrecord Lauf (t Int))
(defenum Betrieb (Aus) (Show (lauf Lauf)))
(let [n (+ (prev n 0) 1)
      b (if (< n 1) (Aus) (Show (Lauf :t n)))]
  (match b ((Aus) 0) ((Show l) (- l.t (prev l.t 0)))))
;; === swap 3
(defrecord Lauf (t Int) (nr Int))
(defenum Betrieb (Aus) (Show (lauf Lauf)))
(let [n (+ (prev n 0) 1)
      b (if (< n 1) (Aus) (Show (Lauf :t n :nr 0)))]
  (match b ((Aus) 0) ((Show l) (- l.t (prev l.t 0)))))
```

Das gilt auch, wenn der Startwert selbst ein Name ist:

```fuga clean open=shapes ticks=4
(defrecord Lauf (t Int))
(let [start 0
      l     (Lauf :t (+ (prev l.t start) 1))]
  l.t)
;; === swap 3
(defrecord Lauf (t Int) (nr Int))
(let [start 0
      l     (Lauf :t (+ (prev l.t start) 1) :nr 0)]
  l.t)
```

Und der Name eines Elements, den ein `prev` liest ([[EACH-13]]):

```fuga clean open=shapes ticks=4
(for-each [x [1 2]] (+ x (prev x 0)))
;; === swap 3
(for-each [x [1.0 2.0]] (+ x (prev x 0.0)))
```

Steht in einem Operator eine Typvariable, zählt, wofür sie an diesem Aufruf steht ([[TYPE-18]]). Hier hält die Zelle einen Int, und nach dem Swap soll sie einen Float halten:

```fuga clean open=shapes ticks=4
(defop halte [(x t)] -> t (prev x x))
(halte 1)
;; === swap 2
(defop halte [(x t)] -> t (prev x x))
(halte 1.0)
```

Bleibt es ein Int, geht es mit dem Wert weiter, auch wo der Operator den Typ anders schreibt:

```fuga clean value=1,1,1,2
(defop halte [(x t)] -> t (prev x x))
(halte 1)
;; === swap 2
(defop halte [(x Int)] -> Int (prev x x))
(halte 2)
```

Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports. Ändert der Swap ihn, liest `main` sie nach dem Swap unter dem neuen; was dann gilt, sagt E17, und das Modell hält an ([[69-swap]]):

```fuga clean open=shapes ticks=4
(defisland a :tick 60
  :out [(o Int :init 0)]
  (send 1 -> o))
(port a o)
;; === swap 2
(defisland a :tick 60
  :out [(o Float :init 0.0)]
  (send 1.5 -> o))
(port a o)
```

Ebenso eine Nachricht an einen Ausgang von `main`, dessen Typ die Typprüfung aus dem gibt, was `main` an ihn sendet ([[PORT-34]]):

```fuga clean open=shapes ticks=4
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0 (port main p :init 0)) 1 0) -> y))
(send 1 -> p)
(port w y)
;; === swap 2
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0.0 (port main p :init 0.0)) 1 0) -> y))
(send 1.5 -> p)
(port w y)
```

Lässt ein Loch offen, was `main` sendet, hat der Ausgang den Typ, den das `:init` seines Lesers hat ([[TYPE-34]]). Die Nachrichten, die schon unterwegs sind, kommen an, und solange das Loch nicht gefüllt ist, bleibt der letzte Wert ([[FAIL-08]]):

```fuga clean value=0,0,5,5,5,5,5,7 effects=5->q,5->q,-,-,-,7->q,7->q,7->q unfinished=6
(defisland w :tick 60 :in [(q Int :from main :init 0)] :out [(y Int :init 0)] (send q -> y))
(send 5 -> q)
(port w y)
;; === swap 2
(defisland w :tick 60 :in [(q Int :from main :init 0)] :out [(y Int :init 0)] (send q -> y))
(send _ -> q)
(port w y)
;; === swap 5
(defisland w :tick 60 :in [(q Int :from main :init 0)] :out [(y Int :init 0)] (send q -> y))
(send 7 -> q)
(port w y)
```

```fuga clean open=shapes ticks=4 unfinished=6
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main q :init 0) -> y))
(send 5 -> q)
(port w y)
;; === swap 2
(defisland w :tick 60 :out [(y Float :init 0.0)] (send (port main q :init 0.0) -> y))
(send _ -> q)
(port w y)
```

Liest ihn niemand, ist offen, welchen Typ er hat, und es stört nicht. Liest ihn später jemand, sagt nichts, ob ihm die alten Nachrichten passen, und das Modell hält an:

```fuga clean value=(),(),_,_,(),() effects=5->q,5->q,-,-,7->q,7->q unfinished=3
(send 5 -> q)
;; === swap 2
(send _ -> q)
;; === swap 4
(send 7 -> q)
```

```fuga clean open=shapes ticks=6 unfinished=3
(send 5 -> q)
;; === swap 2
(send _ -> q)
;; === swap 4
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main q :init 0) -> y))
(send 7 -> q)
(port w y)
```

Nennt der Typ einer Zelle einen Record oder ein Enum des Programms, nimmt das Modell sie nur, wo auch dessen Definition bleibt; ob ein Record mit einem Feld mehr verträglich ist, entscheidet E17. Bekommt der Record `Lauf` ein Feld, hält das Modell an:

```fuga clean open=shapes ticks=4
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defrecord Lauf (t Float) (nr Int))
(let [a (prev l (Lauf :t 0.0 :nr 0))
      l (with a :t (+ a.t 1.0))]
  (+ l.t (float l.nr)))
```

Ebenso, wo ein Enum, das ein Feld nennt, einen Fall bekommt, auch wenn `Lauf` selbst bleibt:

```fuga clean open=shapes ticks=4
(defenum Akt (Eins) (Zwei))
(defrecord Lauf (t Float) (akt Akt))
(let [a (prev l (Lauf :t 0.0 :akt (Eins)))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defenum Akt (Eins) (Zwei) (Drei))
(defrecord Lauf (t Float) (akt Akt))
(let [a (prev l (Lauf :t 0.0 :akt (Eins)))
      l (with a :t (+ a.t 1.0))]
  l.t)
```

Bleibt die Definition, behält die Zelle ihren Wert, und der Zähler läuft weiter; nach dem Swap zeigt `main` das Doppelte:

```fuga clean value=1.0,2.0,3.0,8.0 ticks=4
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  (* 2.0 l.t))
```

## Modell

Der Typ einer Zelle steht für jede Fassung so, wie [[54-types]] ihn schreibt. Nennt er einen Record oder ein Enum des Programms, vergleicht das Modell auch dessen Definition und die der Typen in ihren Feldern und Fällen, als Text.

```python
def type_stays(p, here, there):
    """A cell is taken over only where its type stays; where it changes, E17 decides (box shapes)."""
    ta, tb = cell_type(here, p.a), cell_type(there, p.b)
    at = p.a.nodes.get(site(here))
    if ta != tb:
        raise Unspecified('shapes', f'die Zelle in Zeile {at.line} hat in der neuen Fassung den Typ {tb}, nicht {ta}')
    da, db = named_definitions(p.a.trees, ta), named_definitions(p.b.trees, tb)    # STORE-14
    if da != db:
        name = min(n for n in da.keys() | db.keys() if da.get(n) != db.get(n))
        raise Unspecified('shapes', f'die Zelle in Zeile {at.line} hat den Typ {ta}, und die neue Fassung ändert die Definition von {name}')
```
