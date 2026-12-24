---
type: rule
id: STEREO-51
title: "Danach sind es zwei Kanäle"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`voice_played` in [[STEREO-48]]"
---
# STEREO-51 Danach sind es zwei Kanäle

> Was `pan` gibt, hat zwei Kanäle.

Satz N51 zu P10 ([[ADR-0161]]). Ein zweites `pan` darum rechnet wie an einem Film ([[STEREO-49]]): In die Mitte gelegt ändert es nichts, und der Ton wird nicht noch einmal leiser. In einem Beispiel stehen beide Stellen hinter der Stimme, die innere zuerst:

```fuga clean value=Ton[tropfen@0.0(0.5)(0.0)]
(Sound tropfen :file "tropfen.wav")
(pan (pan (audio tropfen) 0.5) 0.0)
;; @ 0 tropfen (Sound :duration 1.5)
```

```pycon
>>> str(voice_played((1.0,), (0.0,))), str(voice_played((1.0,), (0.0, 0.0))), str(voice_played((1.0,), (1.0, -1.0)))
('(0.7071067690849304 0.7071067690849304)', '(0.7071067690849304 0.7071067690849304)', '(1.0 0.0)')
```

Im Sample-Takt sagt es der Typ ([[STEREO-60]]):

```fuga clean value=0.0,0.3535533845424652
(defisland klang :tick 48000 :block 256 :out [(l Float :init 0.0)]
  (let [x (pan (pan 0.5 0.0) 0.0)] (send x.left -> l)))
(port klang l)
```
