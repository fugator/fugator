---
type: rule
id: INCR-38
title: "Die Rate von `(entered?)`"
status: proposed
decisions:
  - "[[ADR-0115]]"
implementation: "`deciding` in [[INCR-28]]: die Bedingungen der Kontexte um das `(entered?)`"
---
# INCR-38 Die Rate von `(entered?)`

> `(entered?)` hat für den Hinweis die höchste Rate dessen, wovon abhängt, ob seine Kontexte laufen.

Die Antwort auf [[NR-131]] für das Bit eines Kontexts ([[ADR-0115]]). `(entered?)` ist „wahr bei der ersten Aktivierung eines Kontexts“ ([[ENTER-01]]); ändert sich in jedem Tick, ob der Kontext läuft, kann sich auch das Bit in jedem Tick ändern:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(if (< (seconds now) 1.0) (count [(entered?)]) 0)
```

Hängt die Bedingung nur an einem Zähler, hat das Bit keine Rate:

```fuga clean
(let [n (+ (prev n 0) 1)]
  (+ (round-int (seconds now)) (if (< n 3) (count [(entered?)]) 0)))
```

Ein Kontext um den Aufruf eines Operators ist auch einer um seinen Körper ([[ENTER-02]]). Hier bekommen das `count` und die Liste im Körper den Hinweis und der Aufruf, denn sein Körper ist nicht klein:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@2
(defop neu [] -> Int (count [(entered?)]))
(if (< (seconds now) 1.0) (neu) 0)
```

Ein `fn` liest das Bit des Kontexts, in dem er steht ([[ENTER-02]], [[FN-18]]). Hier steht `f` auf oberster Ebene, und das `count` bekommt keinen Hinweis, obwohl es in einem Zweig steht, dessen Bedingung `now` liest:

```fuga finding=W-HINWEIS-03@2
(let [f (fn [] (entered?))]
  (if (< (seconds now) 1.0) (count [(f)]) 0))
```

Was ein Kontext ist, sagt dieselbe Regel wie überall ([[ENTER-02]]): Die Dauer eines `xfade` steht außerhalb seiner Zweige, und ein `when`, das das Programm selbst bindet, ist ein gewöhnlicher Aufruf ([[LET-11]]). Das `(entered?)` liest beide Male das Bit der obersten Ebene, und die Liste bekommt keinen Hinweis:

```fuga clean
(defenum Look (Hell) (Dunkel))
(let [l (if (< (seconds now) 1.0) (Hell) (Dunkel))]
  (xfade l :time (float (count [(entered?)])) ((Hell) 1.0) ((Dunkel) 2.0)))
```

```fuga finding=W-KOSTEN-02@2
(let [when (fn [a b] b)]
  (count (when (< (seconds now) 1.0)
           [(entered?)])))
```

Um einen Schritt eines Ablaufs zählen sie ebenso. Hier läuft der Ablauf nur, solange die Bedingung gilt, und das `count` und die Liste bekommen den Hinweis:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3 effects=-,-,-,1->p,-
(if (< (seconds now) 1.0)
  (sequence (wait 0.05)
            (send (count [(entered?)]) -> p))
  (nothing))
```

Ruft einen Operator eine Stelle ohne Rate außerhalb eines `every-when` auf und eine mit Rate nur in einem, bekommt keine Ausprägung den Hinweis ([[INCR-30]]). Das Modell führt die Raten nicht je Ausprägung und hält am Kasten `rates` in [[71-incremental]] an:

```fuga clean open=rates
(defop neu [] -> Int (count [(entered?)]))
(+ (every-when true (if (< (seconds now) 1.0) (neu) 0)) (neu))
```
