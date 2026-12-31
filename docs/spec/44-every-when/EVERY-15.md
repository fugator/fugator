---
type: rule
id: EVERY-15
title: "Ein Cue im Körper eines every-when"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: W-HINWEIS-14
implementation: "`cue_in_every` in [[63-transitions]], Abschnitt „Zwei Hinweise eines Cues“: es folgt den Namen zu ihren Werten und den Parametern zu ihren Argumenten; der Name eines `defop` zählt nicht"
---
# EVERY-15 Ein Cue im Körper eines every-when

> Liest die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen von außerhalb dieses Körpers, gibt `check` den Hinweis `W-HINWEIS-14`.

Die Antwort 1 auf [[NR-50]] ([[ADR-0070]], Karte 7). Das `reset-when` im Körper rechnet seine Bedingung nur in den Ticks, in denen der Körper läuft ([[IF-02]]); ein Cue zwischen zwei Läufen geht verloren (E14: „Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar.“). Der Hinweis zeigt darauf, an der Zeile des `reset-when`. Hier läuft der Körper bei der ersten Aktivierung und in den geraden Ticks, und der Cue im dritten Tick löst nie aus:

```fuga finding=W-HINWEIS-14@5 value=1,2,2,3,3,4,4,5
(defop zaehler [] -> Int
  (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (reset-when (= t 3) (zaehler))))
```

Den Hinweis gibt es auch, wo nichts verloren geht, hier an einem Körper, der in jedem Tick läuft. Das kostet er ([[ADR-0070]]):

```fuga finding=W-HINWEIS-14@5 value=1,2,1,2,3,4,5,6
(defop zaehler [] -> Int
  (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (every-when true
    (reset-when (= t 3) (zaehler))))
```

Steht das `reset-when` um das `every-when`, sieht es den Cue sofort, und es gibt keinen Hinweis:

```fuga clean value=1,2,1,2,2,3,3,4
(defop zaehler [] -> Int
  (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (every-when (= (mod t 2) 0) (zaehler))))
```

Über einen Namen, den der Körper bindet, über den Namen einer Funktion von außen und über den Parameter eines Operators, den der Körper aufruft, liest die Bedingung `t` ebenso:

```fuga finding=W-HINWEIS-14@6 value=1,2,2,3,3,4,4,5
(defop zaehler [] -> Int
  (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (let [c (= t 3)]
      (reset-when c (zaehler)))))
```

```fuga finding=W-HINWEIS-14@6 value=1,2,2,3,3,4,4,5
(defop zaehler [] -> Int
  (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)
      jetzt (fn [] (= t 3))]
  (every-when (= (mod t 2) 0)
    (reset-when (jetzt) (zaehler))))
```

```fuga finding=W-HINWEIS-14@2 value=1,2,2,3,3,4,4,5
(defop szene [(cue Bool)] -> Int
  (reset-when cue (let [z (+ (prev z 0) 1)] z)))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (szene (= t 3))))
```

Ebenso über den Parameter einer Funktion, die der Körper aufruft, und über eine Funktion, die einem Operator übergeben wird:

```fuga finding=W-HINWEIS-14@2 value=0,1,1,3,3,5,5,7
(let [t (+ (prev t 0) 1)
      f (fn [c] (reset-when c (prev t 0)))]
  (every-when (= (mod t 2) 0)
    (f (= t 3))))
```

```fuga finding=W-HINWEIS-14@3 value=1,2,2,4
(defop ap [(k (Fn [Bool] Int)) (x Bool)] -> Int (k x))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (ap (fn [c] (reset-when c t)) (= t 3))))
```

Ein zweiter Name für den Operator ändert nichts ([[FN-05]]), und eine Methode zählt wie er:

```fuga finding=W-HINWEIS-14@4 value=1,2,2,4
(defop ap [(k (Fn [Bool] Int)) (x Bool)] -> Int (k x))
(let [t (+ (prev t 0) 1)
      z ap]
  (every-when (= (mod t 2) 0) (z (fn [c] (reset-when c t)) (= t 3))))
```

```fuga finding=W-HINWEIS-14@4 value=1,2,2,4
(definterface Ap [t] (ap [(k (Fn [t] Int)) (x t)] -> Int))
(instance Ap Bool (ap [k x] (k x)))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (ap (fn [c] (reset-when c t)) (= t 3))))
```

Ebenso über eine Funktion, die einer Funktion übergeben wird:

```fuga finding=W-HINWEIS-14@2 value=0,1,1,3,3,5,5,7
(let [t (+ (prev t 0) 1)
      f (fn [c] (reset-when c (prev t 0)))
      h (fn [k] (k (= t 3)))]
  (every-when (= (mod t 2) 0) (h f)))
```

Über ein Element einer Sammlung von außen und über einen Namen, den ein Muster an einen Wert von außen bindet:

```fuga finding=W-HINWEIS-14@5 value=[1],[2],[2],[3],[3],[4],[4],[5]
(let [t (+ (prev t 0) 1)
      cues [(= t 3)]]
  (every-when (= (mod t 2) 0)
    (for-each [c cues]
      (reset-when c (let [z (+ (prev z 0) 1)] z)))))
```

```fuga finding=W-HINWEIS-14@6 value=1,2,2,3,3,4,4,5
(defenum Cue (Jetzt Bool) (Nie))
(let [t (+ (prev t 0) 1)
      w (Jetzt (= t 3))]
  (every-when (= (mod t 2) 0)
    (match w
      ((Jetzt c) (reset-when c (let [z (+ (prev z 0) 1)] z)))
      ((Nie) 0))))
```

Liest die Bedingung nur, was der Körper selbst zählt, gibt es keinen Hinweis; der Name eines `defop` ist kein Name von außerhalb:

```fuga clean value=1,2,2,1,1,2,2,3
(defop szene [] -> Int
  (let [z (+ (prev z 0) 1)]
    (reset-when (= (mod z 3) 0) (let [y (+ (prev y 0) 1)] y))))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (szene)))
```

Ruft nur der Kontext außen die Funktion, steht das `reset-when` in keinem Körper eines `every-when`:

```fuga clean value=0,1,1,3,3,5,5,7
(let [t (+ (prev t 0) 1)
      f (fn [c] (reset-when c (prev t 0)))
      v (f (= t 3))]
  (every-when (= (mod t 2) 0) v))
```

Auch `(every n k)` ist ein `every-when` ([[EVERY-14]]):

```fuga finding=W-HINWEIS-14@3 value=1,1,3,3,5,5,7,7
(let [t (+ (prev t 0) 1)]
  (every 2
    (reset-when (= t 4) t)))
```

Was das Muster einer Gruppe in einem `states` bindet, das im Körper steht, liest die Bedingung aus dessen Zustand ([[STATES-09]]), wie bei einem `prev`, auch wo die Zeilen `t` lesen. Beide Programme geben keinen Hinweis:

```fuga clean value=0,0,0,1
(defenum Z (A) (C Int))
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-every 3)
    (match (states (A)
             ((A) (to (C 1) :when true))
             ((C v) (to (A) :when (reset-when (= v 1) (= t 9)))))
      ((A) 0) ((C v) v))))
```

```fuga clean value=1,1,1,1
(defenum Z (A) (C Int))
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-every 3)
    (let [z (match (prev z (A))
              ((A) (C 1))
              ((C v) (if (reset-when (= v 1) (= t 9)) (A) (C v))))]
      (match z ((A) 0) ((C v) v)))))
```

Liest die Bedingung dort `t` selbst, gibt es ihn:

```fuga finding=W-HINWEIS-14@6 value=0,0,0,1
(defenum Z (A) (C Int))
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-every 3)
    (match (states (A)
             ((A) (to (C 1) :when true))
             ((C v) (to (A) :when (reset-when (= t 2) (= v 9)))))
      ((A) 0) ((C v) v))))
```

Ohne `states` und Muster ist es ebenso: Blickt die Bedingung mit `prev` auf einen Namen, den der Körper bindet, liest sie dessen Zelle und nicht seinen Wert, und es gibt keinen Hinweis, auch wo dieser Wert `t` liest. Auf einen Namen von außerhalb gibt es ihn auch mit `prev`:

```fuga clean value=1,2,2,4
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (let [c (= t 3)]
      (reset-when (prev c false) t))))
```

```fuga finding=W-HINWEIS-14@3 value=1,2,2,4
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (reset-when (= (prev t 0) 2) t)))
```
