---
type: rule
id: LINE-19
title: "Ein- und ausblenden"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`clips_at` in [[95-timeline]], `blended` in [[LINE-34]]"
---
# LINE-19 Ein- und ausblenden

> `:fade-in n` und `:fade-out n` blenden einen `Clip` in seinen ersten oder letzten n Sekunden ein oder aus, ein Bild in seiner Deckkraft, einen Ton in seiner Lautstärke.

Aus T14 des Pakets ([[ADR-0145]], P14). Wie das Licht zwischen zwei `Key` geht die Blende gerade ([[LINE-34]]). `a` blendet zwei Sekunden ein, von 0:04 an über eine Sekunde aus und klingt bis dahin neben `b` weiter:

```fuga clean value=[Ton[0.0*a@0.0]|Ton[0.5*a@1.0]|Ton[a@2.0]|Ton[a@4.0|b@0.0]|Ton[0.25*a@4.75|b@0.75]|Ton[b@1.0]]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:00 :until 0:05 :fade-in 2.0 :fade-out 1.0) (Clip b 0:04)))
(let [v (fn [s] (audio stueck.v (seconds s)))] [(v 0.0) (v 1.0) (v 2.0) (v 4.0) (v 4.75) (v 5.0)])
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```

Ein Bild blendet in seiner Deckkraft: Der Titel ist bei 0,5 s zu einem Viertel da und liegt über nichts.

```pycon
>>> value, effects = run_session('''(Image titel :file "titel.png")
... (Timeline stueck (Track v (Clip titel 0:00 :fade-in 2.0)))
... (texture stueck.v (seconds 0.5))
... ;; @ 0 titel (Image :size 1 1)''', 1, size=(1, 1))[0]
>>> show_value(value)
'1x1[(0.25 0.25 0.25 0.25)]'
```

Ohne `:until` blendet er aus, während der nächste einblendet, denn so lange gilt er noch ([[LINE-15]]):

```fuga clean value=Ton[0.5*a@5.0|0.5*b@1.0]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:00 :fade-out 2.0) (Clip b 0:04 :fade-in 2.0)))
(audio stueck.v (seconds 5.0))
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```

Eine Blende von null Sekunden ist keine:

```fuga clean value=Ton[a@0.0]
(Video a :file "a.mp4")
(Video b :file "b.mp4")
(Video c :file "c.mp4")
(Timeline stueck (Track v (Clip a 0:00 :fade-in 0.0)))
(audio stueck.v (seconds 0.0))
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 b (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 c (Video :fps 10 :duration 60.0 :size 1 1)
```
