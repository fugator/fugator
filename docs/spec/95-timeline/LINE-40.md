---
type: rule
id: LINE-40
title: "Ein Clip, der rechnet"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`fns_beside` und `from_a_clip` in [[95-timeline]], `track_type` in [[LINE-07]]"
---
# LINE-40 Ein Clip, der rechnet

> An der Stelle der Quelle eines `Clip` darf ein `fn` mit einem Parameter stehen; er bekommt die Zeit der Quelle als `Duration`.

Karte 1 des Pakets ([[ADR-0195]]): „Als Clip, wie ein Film“. Eine Ausnahme von [[LINE-30]], das weiter für jeden Namen gilt. Die Zeit der Quelle zählt wie bei einem Film ([[LINE-16]]): Bei 5 s ist ein `Clip`, der bei 2 s beginnt, 3 s alt, und 0.5 · 3 ist 1.5.

```fuga clean value=[1.5|0.0]
(Timeline stueck (Track licht (Clip (fn [t] (* 0.5 (seconds t))) 0:02)))
(let [licht (fn [s] (track stueck.licht (seconds s) :else 0.0))] [(licht 5.0) (licht 2.0)])
```

Mit `:from 1.0` ist er dort 4 s alt:

```fuga clean value=2.0
(Timeline stueck (Track licht (Clip (fn [t] (* 0.5 (seconds t))) 0:02 :from 1.0)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Zwei Parameter, keiner und ein Parameter, der keine Zeit ist:

```fuga finding=E-TYP-09@2,E-TYP-09@3,E-TYP-09@4
(Timeline stueck
  (Track a (Clip (fn [t u] 1.0) 0:00))
  (Track b (Clip (fn [] 1.0) 0:00))
  (Track c (Clip (fn [t] (* 2.0 t)) 0:00) (Clip (fn [t] 1.0) 0:01)))
1
```

Ein anderer Ausdruck ist keine Quelle ([[LINE-29]]), auch der Name eines Operators nicht ([[LINE-30]]); wer ihn meint, schreibt `(fn [t] (welle t))`:

```fuga finding=E-TIMELINE-01@3,E-DATEI-03@4
(defop welle [(t Duration)] -> Float (sin (seconds t)))
(Timeline stueck
  (Track a (Clip (welle (seconds 1.0)) 0:00))
  (Track b (Clip welle 0:00)))
1
```

```fuga clean value=0.0
(defop welle [(t Duration)] -> Float (sin (seconds t)))
(Timeline stueck (Track a (Clip (fn [t] (welle t)) 0:00)))
(track stueck.a (seconds 0.0) :else 1.0)
```

Er sieht, was seine `Timeline` sieht, und nicht, was um die Stelle steht, die sie liest:

```fuga clean value=5.0
(defop ring [(t Duration)] -> Float (seconds t))
(Timeline stueck (Track licht (Clip (fn [t] (ring t)) 0:00)))
(let [ring 3] (track stueck.licht (seconds 5.0) :else 0.0))
```

In mehreren Modulen sind es die Namen des Moduls, in dem die `Timeline` steht:

```fuga clean value=2.0
(module haupt)
(use technik :as t)
(defop hell [(x Duration)] -> Float 7.0)
(track t/stueck.licht (seconds 1.0) :else 0.0)
;; ---
(module technik)
(defop hell [(x Duration)] -> Float (* 2.0 (seconds x)))
(Timeline stueck (Track licht (Clip (fn [x] (hell x)) 0:00)))
```

Was in ihm steht, ist ein Eingang der Form, die seine Spur liest, wie alles in einer `Timeline` ([[LINE-09]]): Ändert ihn jemand im laufenden Programm, gilt er vom Swap an, und nur dort rechnet die Form neu:

```pycon
>>> text = '''(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:00)))
... (sum [(track stueck.licht (seconds 1.0) :else 0.0)])
... ;; === swap 2
... (Timeline stueck (Track licht (Clip (fn [t] 2.0) 0:00)))
... (sum [(track stueck.licht (seconds 1.0) :else 0.0)])'''
>>> report(text)
L S L S  (sum [(track stueck.licht (seconds 1.0) :else 0.0)])
L S L S  [(track stueck.licht (seconds 1.0) :else 0.0)]
>>> both_runs(text)
([(1.0, []), (1.0, []), (2.0, []), (2.0, [])], [(1.0, []), (1.0, []), (2.0, []), (2.0, [])])
```

Ebenso, wenn die `Timeline` in einem anderen Modul steht:

```fuga clean value=2.0,2.0,3.0,3.0
(module haupt)
(use technik :as t)
(track t/stueck.licht (seconds 1.0) :else 0.0)
;; ---
(module technik)
(defop hell [(x Duration)] -> Float (* 2.0 (seconds x)))
(Timeline stueck (Track licht (Clip (fn [x] (hell x)) 0:00)))
;; === swap 2
(module haupt)
(use technik :as t)
(track t/stueck.licht (seconds 1.0) :else 0.0)
;; ---
(module technik)
(defop hell [(x Duration)] -> Float (* 3.0 (seconds x)))
(Timeline stueck (Track licht (Clip (fn [x] (hell x)) 0:00)))
```

Der Prüfer rechnet ihn auch vor dem Start, wo ein `Control` seine Vorgabe aus der Spur nimmt ([[SRC-12]]):

```fuga clean value=1.5
(Timeline stueck (Track licht (Clip (fn [t] (+ 0.5 (seconds t))) 0:00)))
(Control hell :default (track stueck.licht (seconds 1.0) :else 0.0) :range [0.0 2.0])
(control hell)
```

```fuga finding=E-QUELLE-01@2
(Timeline stueck (Track licht (Clip (fn [t] (+ 2.5 (seconds t))) 0:00)))
(Control hell :default (track stueck.licht (seconds 1.0) :else 0.0) :range [0.0 2.0])
(control hell)
```

Ein `fn`, den nichts liest, wird trotzdem geprüft, und was in einem falsch ist, den zwei Formen lesen, zählt einmal:

```fuga finding=E-TYP-09@1
(Timeline stueck (Track licht (Clip (fn [t] (+ 1 true)) 0:01)))
1
```

```fuga finding=E-TYP-09@1
(Timeline stueck (Track licht (Clip (fn [t] (+ 1 true)) 0:01)))
[(track stueck.licht (seconds 5.0) :else 0) (track stueck.licht (seconds 6.0) :else 0)]
```

Ebenso steht nur einmal da, was noch fehlt ([[HOLE-02]]):

```pycon
>>> text = '''(Timeline stueck (Track licht (Clip (fn [t] (+ 1.0 _)) 0:01)))
... (track stueck.licht (seconds 5.0) :else 0.0)
... (track stueck.licht (seconds 6.0) :else 0.0)'''
>>> unfinished_text(text)
[(1, '_, erwartet: Float')]
>>> unfinished_text('(defenum L (A) (B))\n' + text.replace('(+ 1.0 _)', '(match (A) ((A) 1.0))'))
[(2, 'einem match fehlt (B)')]
```

```fuga finding=E-NAME-02@1,E-NAME-02@1
(Timeline stueck (Track a (Clip (fn [t] (+ (let [x 1 x 2] x) (let [x 1 x 2] x))) 0:00)))
[(track stueck.a (seconds 5.0) :else 0) (track stueck.a (seconds 6.0) :else 0)]
```

Eine Spur aus Funktionen kennt das Modell nicht ([[LINE-07]]):

```fuga clean open=signatures
(defop eins [(x Float)] -> Float (+ x 1.0))
(Timeline stueck (Track licht (Clip (fn [t] eins) 0:01)))
1
```
