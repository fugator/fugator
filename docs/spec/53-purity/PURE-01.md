---
type: rule
id: PURE-01
title: "Was eine Zelle anlegt"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "im `fn` [[FN-02]], im Startwert [[PREV-06]], [[EVERY-03]] und [[ENTER-09]], im Körper eines Operators [[DEFOP-19]], im Körper eines `for-each` `has_state` in [[64-collections]]; nativen Zustand kennt das Modell nicht (Kasten `library` in [[20-expressions]])"
---
# PURE-01 Was eine Zelle anlegt

> Zustand hat, was eine Zelle anlegt: `prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.

Der erste Satz von Z1 ([[ADR-0042]]). Er nennt die Zellen aus `kern.md` 3 Nr. 1: „Er hat Zustand, wenn in seinem Körper eine Zelle entsteht (`prev` auf eigene Namen, `every-when`, `(entered?)` in einem eigenen Zweig, `for-each` mit Zustand im Körper, nativer Zustand) oder wenn er einen Operator mit Zustand aufruft.“ Ein `prev` auf einen Namen von außen liest dessen Zelle, die dort entsteht, wo der Name definiert ist ([[FN-02]], [[DEFOP-16]]).

Jeder dieser Operatoren hat Zustand, und ein `fn` darf ihn nicht aufrufen: Der Satz von [[FN-13]] verlangt jeweils E-REIN-01 am Aufruf in Zeile 2.

```fuga finding=E-REIN-01@2
(defop halte [(c Bool) (x Int)] -> Int (every-when c x))
(let [f (fn [] (halte true 1))]
  (f))
```

```fuga finding=E-REIN-01@2
(defop d [(c Bool)] -> Bool (if c (entered?) false))
(let [f (fn [] (d true))]
  (f))
```

In der Bedingung eines `if` steht `(entered?)` in keinem eigenen Zweig (kern 4.4 Nr. 1); `e` hat keinen Zustand, und der `fn` darf ihn aufrufen. `e` liest dort, wo der `fn` steht, auf oberster Ebene:

```fuga clean value=1,0,0
(defop e [(x Int)] -> Int (if (entered?) x 0))
(let [f (fn [] (e 1))]
  (f))
```

Ebenso ein `for-each` mit Zustand im Körper und nativer Zustand: [[FN-13]] verlangt E-REIN-01 am Aufruf in Zeile 2 und in Zeile 4. Der `for-each` läuft hier über eine Liste im Operator; über einen Parameter hielte das Modell dazu an, weil es die Art der Sammlung nicht kennt (Kasten `signatures` in [[20-expressions]]):

```fuga finding=E-REIN-01@2
(defop verzoegere [] -> (List Int) (for-each [x [1 2]] (prev x 0)))
(let [f (fn [] (verzoegere))]
  (f))
```

`defnative` steht hier in der Schreibweise aus `23-auswege`, die noch nicht entschieden ist (NJ). Das Modell kennt es nicht (Kasten `library` in [[20-expressions]]):

```fuga open=library
(defnative zaehle-nativ [] -> Int
  :crate "zaehler" :symbol "Zaehler"
  :state :opaque)
(let [f (fn [] (zaehle-nativ))]
  (f))
```
