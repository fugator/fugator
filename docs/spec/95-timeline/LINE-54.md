---
type: rule
id: LINE-54
title: "Je Leser für sich"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "der Leser schreibt den `fn` mit `fns_beside` in [[95-timeline]] hinter jede Form, die die Spur liest, und dort hat er einen eigenen Platz im Programm"
---
# LINE-54 Je Leser für sich

> Was im `fn` eines `Clip` nach seiner Stelle im Text zählt, wie `random`, `new-id` und ein Ton, zählt je Form, die die Spur liest, und je `Clip` für sich.

Aus dem Dokument des Pakets ([[ADR-0195]]). Zwei Formen, die eine Spur lesen, würfeln jede für sich ([[RAND-01]]); wer an zwei Stellen denselben Wurf braucht, liest die Spur einmal und bindet, was sie gibt:

```fuga clean value=true
(Timeline stueck (Track licht (Clip (fn [t] (random)) 0:01)))
(let [a (track stueck.licht (seconds 5.0) :else 0.0)
      b (track stueck.licht (seconds 5.0) :else 0.0)
      c a]
  (and (= a c) (not (= a b))))
```

Mit `new-id` ist es ebenso: Zwei Formen bekommen im selben Tick zwei `Id`. Der `fn` ist ein Delegate, also gibt es den Hinweis von [[ID-06]], einmal:

```fuga finding=W-HINWEIS-16@1 value=true
(Timeline stueck (Track marke (Clip (fn [t] (new-id)) 0:01)))
(let [nichts (new-id)
      a (track stueck.marke (seconds 5.0) :else nichts)
      b (track stueck.marke (seconds 5.0) :else nichts)]
  (and (not (= a nichts)) (not (= a b))))
```

Ebenso zwei `Clip` mit demselben Text; hier sind beide zugleich zu hören, und keine Stimme verdrängt die andere:

```fuga clean value=Ton[musik@2.0|musik@1.0]
(Sound musik :file "m.wav")
(Timeline stueck
  (Track ton (Clip (fn [t] (audio musik t)) 0:00 :until 0:09) (Clip (fn [t] (audio musik t)) 0:01)))
(audio stueck.ton (seconds 2.0))
;; @ 0 musik (Sound :duration 100.0)
```

```pycon
>>> text = '''(Sound musik :file "m.wav")
... (Timeline stueck (Track ton (Clip (fn [t] (audio musik t)) 0:00 :until 0:09) (Clip (fn [t] (audio musik t)) 0:01)))
... (audio stueck.ton (seconds 2.0))
... ;; @ 0 musik (Sound :duration 100.0)'''
>>> len({voice.call for voice in run_text(text, 1)[0][0].voices})
2
```
