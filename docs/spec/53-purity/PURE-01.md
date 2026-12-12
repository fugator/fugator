---
type: rule
id: PURE-01
title: "Was eine Zelle anlegt"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Im `fn` und im Startwert meldet das Modell `prev`, `every-when` und `(entered?)` in einem eigenen Zweig schon ([[FN-02]], [[PREV-06]], [[ENTER-09]]); ob ein Operator Zustand hat, leitet es nicht ab (Kasten `derived` in [[52-defop]])"
---
# PURE-01 Was eine Zelle anlegt

> Zustand hat, was eine Zelle anlegt: `prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.

Der erste Satz von Z1 ([[ADR-0042]]). Er nennt die Zellen aus `kern.md` 3 Nr. 1: „Er hat Zustand, wenn in seinem Körper eine Zelle entsteht (`prev` auf eigene Namen, `every-when`, `(entered?)` in einem eigenen Zweig, `for-each` mit Zustand im Körper, nativer Zustand) oder wenn er einen Operator mit Zustand aufruft.“ Ein `prev` auf einen Namen von außen liest dessen Zelle, die dort entsteht, wo der Name definiert ist ([[FN-02]], [[DEFOP-16]]).

Jeder dieser Operatoren hat Zustand, und ein `fn` darf ihn nicht aufrufen: Der Satz von [[FN-13]] verlangt jeweils E-REIN-01 am Aufruf in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop halte [(c Bool) (x Int)] -> Int (every-when c x))
(let [f (fn [] (halte true 1))]
  (f))
```

```fuga open=derived
(defop d [(c Bool)] -> Bool (if c (entered?) false))
(let [f (fn [] (d true))]
  (f))
```

In der Bedingung eines `if` steht `(entered?)` in keinem eigenen Zweig (kern 4.4 Nr. 1); `e` hat keinen Zustand, und der `fn` darf ihn aufrufen:

```fuga clean open=derived
(defop e [(x Int)] -> Int (if (entered?) x 0))
(let [f (fn [] (e 1))]
  (f))
```

Ebenso ein `for-each` mit Zustand im Körper und nativer Zustand: [[FN-13]] verlangt E-REIN-01 am Aufruf in Zeile 2 und in Zeile 4. `defnative` steht hier in der Schreibweise aus `23-auswege`, die noch nicht entschieden ist (NJ). Das Modell leitet nicht ab, ob `verzoegere` Zustand hat, und hält an (Kasten `derived` in [[52-defop]]); `defnative` kennt es nicht (Kasten `library` in [[20-expressions]]):

```fuga open=derived
(defop verzoegere [(xs (List Int))] -> (List Int) (for-each [x xs] (prev x 0)))
(let [f (fn [] (verzoegere (list 1 2)))]
  (f))
```

```fuga open=library
(defnative zaehle-nativ [] -> Int
  :crate "zaehler" :symbol "Zaehler"
  :state :opaque)
(let [f (fn [] (zaehle-nativ))]
  (f))
```
