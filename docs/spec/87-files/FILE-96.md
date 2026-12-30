---
type: rule
id: FILE-96
title: "Dasselbe audio mehrmals"
status: decided
decisions:
  - "[[ADR-0133]]"
  - "[[ADR-0183]]"
implementation: "`voices_played` in [[FILE-12]]"
---
# FILE-96 Dasselbe audio mehrmals

> Kommt dasselbe `audio` im Ton eines Ausgangs mehrmals vor, ist jedes Vorkommen eine eigene Stimme, und das n-te führt das n-te des Ticks davor weiter; im Körper eines `for-each` zählt jedes Element für sich.

Der Wortlaut steht so in [[ADR-0183]] (Karte vom 28.12.2026) und sagt als ganzer Satz, was hier vorher stand: „Kommt dasselbe `audio` im Ton eines Ausgangs mehrmals vor, ist jedes Vorkommen eine eigene Stimme, und das n-te führt das n-te des Ticks davor weiter.“, Satz N125 ([[ADR-0133]]). Aus dem dritten Nachtrag des Pakets. Ein `fn`, der zweimal aufgerufen wird, gibt zwei Töne; ohne den Satz hörte man einen:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [f (fn [t] (audio gong t))
...       t (+ (prev t (seconds 0.0)) tick-dt)]
...   (output boxen (if (< t (seconds 0.06)) (+ (f t) (f (+ t (seconds 0.5)))) (f t))))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 5)
[['gong wartet', 'gong wartet'], ['gong spielt', 'gong spielt'], ['gong spielt', 'gong spielt'], ['gong endet', 'gong spielt'], ['gong spielt']]
```

Auch einer, der zu sich selbst addiert wird, klingt doppelt:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (let [g (audio gong)]
...   (output boxen (+ g g)))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 2)
[['gong wartet', 'gong wartet'], ['gong spielt', 'gong spielt']]
```

Im Foyer hat jeder Besucher einen Klang, der läuft, seit er da ist. Geht der erste, endet seiner, und die anderen spielen weiter, denn mit `:key` gehört die Stimme zum Element:

```pycon
>>> foyer = '''(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (let [n (+ (prev n -1) 1)
...       t (+ (prev t (seconds 0.0)) tick-dt)
...       besucher (if (< n 3) [1 2 3] [2 3])]
...   (output boxen (fold (silence)
...                   (for-each [b besucher :key b] (audio summen (+ t (seconds (* 0.5 (float b))))))
...                   (fn [a b] (+ a b)))))
... ;; @ 0 summen (Sound :duration 9.0)'''
>>> voices_played(foyer, 'boxen', 5)[2:]
[['summen spielt', 'summen spielt', 'summen spielt'], ['summen endet', 'summen spielt', 'summen spielt'], ['summen spielt', 'summen spielt']]
```

Ohne `:key` ist der Index der Schlüssel ([[EACH-26]]). Dann führt der erste Klang den fort, der vorher der erste war, und die beiden anderen springen:

```pycon
>>> foyer = '''(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (let [n (+ (prev n -1) 1)
...       t (+ (prev t (seconds 0.0)) tick-dt)
...       besucher (if (< n 3) [1 2 3] [2 3])]
...   (output boxen (fold (silence)
...                   (for-each [b besucher] (audio summen (+ t (seconds (* 0.5 (float b))))))
...                   (fn [a b] (+ a b)))))
... ;; @ 0 summen (Sound :duration 9.0)'''
>>> voices_played(foyer, 'boxen', 5)[2:]
[['summen spielt', 'summen spielt', 'summen spielt'], ['summen endet', 'summen springt', 'summen springt'], ['summen spielt', 'summen spielt']]
```

Kommt ein Besucher vorn dazu, oder stehen sie in einer anderen Reihenfolge, spielen die Klänge ebenfalls weiter. Das `audio` darf dabei in einem Operator stehen, den der Körper aufruft, zweimal in einem Element und in einem `for-each`, den ein `fn` enthält:

```pycon
>>> foyer = '''(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (defop klang [(b Int) (t Duration)] -> Audio (audio summen (+ t (seconds (* 0.5 (float b))))))
... (let [n (+ (prev n -1) 1)
...       t (+ (prev t (seconds 0.0)) tick-dt)
...       f (fn [k] (audio summen (+ t (seconds k))))
...       g (fn [k] (fold (silence) (for-each [c [1.0 1.5]] (f (* k c))) (fn [a b] (+ a b))))
...       besucher (if (< n 3) [1 2] [3 2 1])]
...   (output boxen (fold (silence)
...                   (for-each [b besucher :key b] KLANG)
...                   (fn [a b] (+ a b)))))
... ;; @ 0 summen (Sound :duration 9.0)'''
>>> voices_played(foyer.replace('KLANG', '(klang b t)'), 'boxen', 5)[2:]
[['summen spielt', 'summen spielt'], ['summen wartet', 'summen spielt', 'summen spielt'], ['summen spielt', 'summen spielt', 'summen spielt']]
>>> voices_played(foyer.replace('KLANG', '(+ (f (float b)) (f (+ 5.0 (float b))))'), 'boxen', 5)[3]
['summen wartet', 'summen wartet', 'summen spielt', 'summen spielt', 'summen spielt', 'summen spielt']
>>> voices_played(foyer.replace('KLANG', '(g (float b))'), 'boxen', 5)[3]
['summen wartet', 'summen wartet', 'summen spielt', 'summen spielt', 'summen spielt', 'summen spielt']
```
