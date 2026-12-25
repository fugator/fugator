---
type: rule
id: LINE-36
title: "Eine Stimme je Clip"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_audio_of` in [[LINE-18]]"
---
# LINE-36 Eine Stimme je Clip

> Jeder `Clip` einer Spur gibt eine eigene Stimme.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2), zu [[FILE-12]]: Dort ist jedes `audio` im Programm eine Stimme, und eine Spur hat viele Töne in einem `audio`. Folgt auf einen Gong noch einmal derselbe, endet der erste, und der zweite beginnt von vorn:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (Timeline stueck (Track ton (Clip gong 0:00) (Clip gong 0:00.05)))
... (output boxen (audio stueck.ton (playhead stueck)))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 6)
[['gong wartet'], ['gong spielt'], ['gong spielt'], ['gong endet', 'gong wartet'], ['gong spielt'], ['gong spielt']]
```

Wer während der Show an der Timeline schreibt, unterbricht den Ton nicht, der gerade läuft ([[MEDIA-01]]). Hier rückt der zweite Gong nach drei Ticks weiter nach hinten:

```pycon
>>> text = '''(Sound gong :file "gong.wav")
... (AudioOut boxen)
... (Timeline stueck (Track ton (Clip gong 0:00) (Clip gong 0:00.08)))
... (output boxen (audio stueck.ton (playhead stueck)))
... ;; @ 0 gong (Sound :duration 1.5)'''
>>> voices_played(text, 'boxen', 7, [(3, text.replace('0:00.08', '0:00.1'))])
[['gong wartet'], ['gong spielt'], ['gong spielt'], ['gong spielt'], ['gong spielt'], ['gong spielt'], ['gong endet', 'gong wartet']]
```
