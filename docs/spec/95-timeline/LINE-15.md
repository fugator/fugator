---
type: rule
id: LINE-15
title: "Wie lange ein Clip gilt"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`clip_end` und `clips_at` in [[95-timeline]]"
---
# LINE-15 Wie lange ein Clip gilt

> Ein `Clip` gilt ab seiner Zeit bis vor `:until`; ohne `:until` gilt er, bis der nächste `Clip` seiner Spur begonnen hat und dessen `:fade-in` vorbei ist, der letzte ohne Ende.

T10 des Pakets ([[ADR-0145]], Karte 6: „A: Bis der nächste ganz da ist“). `a` gilt von 1 s bis vor 4 s, `b` bis vor 6 s, dann keiner, `c` ab 8 s:

```fuga clean value=[Ton[]|Ton[a@0.0]|Ton[a@2.0]|Ton[b@0.0]|Ton[b@1.0]|Ton[]|Ton[c@0.0]|Ton[c@52.0]]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:01) (Clip b 0:04 :until 0:06) (Clip c 0:08)))
(let [v (fn [s] (audio stueck.v (seconds s)))]
  [(v 0.5) (v 1.0) (v 3.0) (v 4.0) (v 5.0) (v 6.0) (v 8.0) (v 60.0)])
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```

Karte 6: `intro` gilt, bis `loop` in 0:47 ganz da ist, und liegt so lange unter ihm:

```pycon
>>> text = '''(Timeline stueck (Track bild (Clip intro 0:00) (Clip loop 0:45 :until 3:00 :fade-in 2.0)))'''
>>> clips = pieces_in(track_of(read(text)[0], 'bild'), 'Clip')
>>> [[source for n, source, t, shares in clips_at(clips, int(s * SECOND))] for s in (44.9, 45, 46.9, 47, 179.9, 180)]
[['intro'], ['intro', 'loop'], ['intro', 'loop'], ['loop'], ['loop'], []]
```

Es zählt die Blende des nächsten und nicht die eines anderen. `a` gilt bis 0:12 und `b` bis 0:20:

```pycon
>>> text = '''(Timeline stueck (Track bild (Clip a 0:00) (Clip b 0:10 :fade-in 2.0) (Clip c 0:20)))'''
>>> clips = pieces_in(track_of(read(text)[0], 'bild'), 'Clip')
>>> [[source for n, source, t, shares in clips_at(clips, int(s * SECOND))] for s in (9.9, 11.9, 12, 19.9, 20)]
[['a'], ['a', 'b'], ['b'], ['b'], ['c']]
```

Zwei, die einander nicht ablösen sollen, stehen in zwei Spuren oder mit `:until`:

```fuga clean value=[Ton[a@5.0|b@1.0]|Ton[b@3.0]]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:00 :until 0:06) (Clip b 0:04)))
(let [v (fn [s] (audio stueck.v (seconds s)))] [(v 5.0) (v 7.0)])
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```
