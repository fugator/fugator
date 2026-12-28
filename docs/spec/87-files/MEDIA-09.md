---
type: rule
id: MEDIA-09
title: "Eine Stimme zählt wie Zustand im Element"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# MEDIA-09 Eine Stimme zählt wie Zustand im Element

> Gibt ein `audio` im Körper eines `for-each` eine Stimme, zählt es für `W-HINWEIS-01` und `W-ZUSTAND-02` wie Zustand im Körper.

Satz 3 von [[ADR-0183]]. Mit `:key` spielt der Klang jedes Elements weiter, wenn ein anderes geht, ohne `:key` springt er ([[FILE-96]]). Darum sagt `check` dort nicht mehr, dass `:key` nichts ändert ([[COLL-56]]):

```fuga clean value=Ton[summen@0.5|summen@1.0]
(Sound summen :file "summen.wav")
(let [besucher [1 2]]
  (fold (silence)
    (for-each [b besucher :key b] (audio summen (seconds (* 0.5 (float b)))))
    (fn [a b] (+ a b))))
;; @ 0 summen (Sound :duration 9.0)
```

Fehlt `:key`, und können es mehr oder weniger werden, warnt er wie bei einem `prev` ([[COLL-57]]):

```fuga finding=W-ZUSTAND-02@5 value=Ton[summen@0.5|summen@1.0],Ton[summen@1.0]
(Sound summen :file "summen.wav")
(let [n (+ (prev n -1) 1)
      besucher (if (< n 1) [1 2] [2])]
  (fold (silence)
    (for-each [b besucher] (audio summen (seconds (* 0.5 (float b)))))
    (fn [a b] (+ a b))))
;; @ 0 summen (Sound :duration 9.0)
```

Steht die Länge fest, warnt er nicht:

```fuga clean value=Ton[summen@0.5|summen@1.0]
(Sound summen :file "summen.wav")
(fold (silence)
  (for-each [b [1 2]] (audio summen (seconds (* 0.5 (float b)))))
  (fn [a b] (+ a b)))
;; @ 0 summen (Sound :duration 9.0)
```

Das `audio` darf auch in einem Operator oder einem `fn` stehen, den der Körper aufruft, und eine Spur lesen:

```fuga clean value=Ton[summen@0.5|summen@1.0]
(Sound summen :file "summen.wav")
(defop klang [(b Int)] -> Audio (audio summen (seconds (* 0.5 (float b)))))
(fold (silence)
  (for-each [b [1 2] :key b] (klang b))
  (fn [a b] (+ a b)))
;; @ 0 summen (Sound :duration 9.0)
```

```fuga clean value=Ton[summen@0.5|summen@1.0]
(Sound summen :file "summen.wav")
(let [klang (fn [b] (audio summen (seconds (* 0.5 (float b)))))]
  (fold (silence)
    (for-each [b [1 2] :key b] (klang b))
    (fn [a b] (+ a b))))
;; @ 0 summen (Sound :duration 9.0)
```

```fuga clean value=Ton[summen@0.5|summen@1.0]
(Sound summen :file "summen.wav")
(Timeline stueck (Track ton (Clip summen 0:00)))
(fold (silence)
  (for-each [b [1 2] :key b] (audio stueck.ton (seconds (* 0.5 (float b)))))
  (fn [a b] (+ a b)))
;; @ 0 summen (Sound :duration 9.0)
```

Eine Island im Sample-Takt liest Samples, keine Stimme ([[FILE-19]]). Dort ändert `:key` nichts, und der Hinweis bleibt:

```fuga finding=W-HINWEIS-01@5
(Sound summen :file "summen.wav")
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen (fold (silence)
    (for-each [b [1 2] :key b] (audio summen (seconds (* 0.5 (float b)))))
    (fn [a b] (+ a b)))))
```

Steht das `audio` nicht im Körper, sondern in der Sammlung oder hinter `:key`, hat kein Element eine eigene Stimme:

```fuga finding=W-HINWEIS-01@4 value=Ton[summen@0.0|summen@0.0]
(Sound summen :file "summen.wav")
(let [toene [(audio summen (seconds 0.0)) (audio summen (seconds 0.0))]]
  (fold (silence)
    (for-each [t toene i [1 2] :key i] t)
    (fn [a b] (+ a b))))
;; @ 0 summen (Sound :duration 9.0)
```

## Modell

```python
def plays(node, facts):
    """Does an audio that gives a voice compute in the body of this for-each, also in what it calls? On the clock of the
    sound it gives samples (FILE-19)."""
    parts = [node_at(facts, part) for b in each_parts(node)[2] for part in reach(b.path, facts, called_bodies)]
    return any(is_call(n) and text_of(n.items[0]) == 'audio' and not {'sample', 'block'} & clocks_at(n, facts)
               for part in parts for n in nodes_in(part))


LIKE_STATE.append(plays)
```
