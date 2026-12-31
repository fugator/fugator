---
type: rule
id: SCORE-40
title: "Module"
status: decided
decisions:
  - "[[ADR-0195]]"
---
# SCORE-40 Module

> `Score`, `Clip`, `Edit`, die Fälle von `Edit` und `clip`, `score`, `clips`, `score-at`, `play`, `record` und `edit` liegen in `time`.

Aus dem Dokument des Pakets ([[ADR-0195]]), bei `Anim` ([[ANIM-25]]).

```fuga clean value=1
(use time :as t)
(let [s (t/score [(t/clip 1 (seconds 0)) (t/clip 2 (seconds 1))])]
  (count (t/clips (t/edit (t/record s (seconds 1) 2) [(t/Remove 0)]))))
```

```fuga finding=E-NAME-07@2,E-NAME-07@3
(use media :as m)
(let [a (m/score Int)
      b (m/Remove 1)]
  1)
```

Ein Programm darf eigene Namen so nennen ([[DEFOP-08]]):

```fuga clean value=3
(defrecord Clip (a Int))
(defop play [(x Int)] -> Int (+ x 1))
(let [c (Clip :a 2)] (play c.a))
```

In mehreren Modulen trägt eine Partitur, was ein anderes nennt:

```fuga clean value=[0|-1]
(module haupt)
(use technik :as t)
(defop laenge [(s (Score t/Look))] -> Int (count (clips s)))
(defop nummer [(c (Clip t/Look))] -> Int c.nr)
[(laenge (score t/Look)) (nummer (clip (t/Ruhe) (seconds 0)))]
;; ---
(module technik)
(defenum Look (Ruhe) (Blitz))
```

Nennt ein anderes Modul einen eigenen Typ so, bleibt der Name hier der der Bibliothek ([[MOD-05]]):

```fuga clean value=[1|3]
(module haupt)
(use technik :as t)
(defop laenge [(s (Score Int)) (e (Edit Int))] -> Int (count (clips (edit s [e]))))
[(laenge (score Int) (Insert (clip 1 (seconds 0)))) (t/punkte)]
;; ---
(module technik)
(defrecord Score (punkte Int))
(defenum Edit (Auf) (Zu))
(defop punkte [] -> Int (let [p (Score :punkte 3)] p.punkte))
```

## Modell

```python
SCORE_NAMES = {SCORE, CLIP, EDIT, 'Insert', 'Remove', 'Replace', 'clip', 'score', 'clips', 'score-at', 'play', 'record', 'edit'}
LIBRARY_MODULES['time'].update(SCORE_NAMES)
LIBRARY_NAMES.extend(sorted(SCORE_NAMES - set(LIBRARY_NAMES)))
```
