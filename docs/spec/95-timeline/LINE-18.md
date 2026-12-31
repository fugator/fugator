---
type: rule
id: LINE-18
title: "Die Summe der Töne"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-18 Die Summe der Töne

> `(audio t.s k)` ist die Summe der Töne der `Clip`, die an `k` gelten; gilt keiner, ist es still.

T13 des Pakets ([[ADR-0145]], P14). Der Ton eines Films und ein Klang:

```fuga clean value=[Ton[a@4.5|gong@0.5]|Ton[]]
(Video a :file "a.mp4")
(Sound gong :file "gong.wav")
(Timeline stueck (Track ton (Clip a 0:00 :until 0:06) (Clip gong 0:04 :until 0:06)))
[(audio stueck.ton (seconds 4.5)) (audio stueck.ton (seconds 7.0))]
;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)
;; @ 0 gong (Sound :duration 1.5)
```

Ein Ton, der nicht da ist, ist still ([[FILE-25]]):

```fuga clean value=Ton[]
(Sound gong :file "gong.wav")
(Timeline stueck (Track ton (Clip gong 0:00)))
(audio stueck.ton (seconds 1.0))
```

Sein Typ ist der, den `audio` in derselben Island hat ([[FILE-19]]), im Sample-Takt also `Stereo`; dort ist er im Modell still ([[ADR-0161]], T4):

```fuga clean
(Sound gong :file "gong.wav")
(AudioOut boxen)
(Timeline stueck (Track ton (Clip gong 0:00)))
(defisland klang :tick 48000 :block 256
  (output boxen (audio stueck.ton (seconds 1.0))))
```

```fuga clean value=0.5,0.25
(Sound gong :file "gong.wav")
(Timeline stueck (Track ton (Clip gong 0:00)))
(defisland klang :tick 48000 :block 256 :out [(l Float :init 0.5)]
  (let [x (+ 0.25 (audio stueck.ton (seconds 1.0)))] (send x.left -> l)))
(port klang l)
;; @ 0 gong (Sound :duration 1.5)
```

Im Körper eines `for-each` zählt auch hier jedes Element für sich ([[FILE-96]]), ob das `audio` dort steht oder in einem `fn`, den er aufruft. Geht der erste von dreien, endet sein Ton, und die anderen spielen weiter:

```pycon
>>> foyer = '''(Sound summen :file "summen.wav")
... (AudioOut boxen)
... (Timeline stueck (Track ton (Clip summen 0:00)))
... (let [n (+ (prev n -1) 1)
...       t (+ (prev t (seconds 0.0)) tick-dt)
...       klang (fn [b] (audio stueck.ton (+ t (seconds (* 0.5 (float b))))))]
...   (output boxen (fold (silence)
...                   (for-each [b (if (< n 3) [1 2 3] [2 3]) :key b] (klang b))
...                   (fn [a b] (+ a b)))))
... ;; @ 0 summen (Sound :duration 9.0)'''
>>> voices_played(foyer, 'boxen', 5)[2:]
[['summen spielt', 'summen spielt', 'summen spielt'], ['summen endet', 'summen spielt', 'summen spielt'], ['summen spielt', 'summen spielt']]
>>> im_koerper = foyer.replace('(klang b)', '(audio stueck.ton (+ t (seconds (* 0.5 (float b)))))')
>>> voices_played(im_koerper, 'boxen', 5) == voices_played(foyer, 'boxen', 5)
True
```

Die Stelle ist auch hier eine `Duration` und keine Zahl ([[LINE-10]]), und was herauskommt, ist ein Ton:

```fuga finding=E-TYP-09@3,E-TYP-09@4
(Sound gong :file "gong.wav")
(Timeline stueck (Track ton (Clip gong 0:00)))
(let [a (audio stueck.ton 5.0)
      b (+ 1.0 (audio stueck.ton (seconds 5.0)))]
  1)
```

Einen Ton lesen ist lesen ([[PURE-49]]), einen Film auch:

```fuga finding=E-FREI-01@3
(Video a :file "a.mp4")
(Timeline stueck (Track v (Clip a 0:00)))
(defisland b :tick 60 :out [(ton Audio :init (audio stueck.v (seconds 1.0)))] (send (silence) -> ton))
1
```

```pycon
>>> tick_inputs(read('(Video a :file "a.mp4")\n(Timeline stueck (Track v (Clip a 0:00)))\n(texture stueck.v (seconds 1.0))'))
{'main': ('texture stueck.v',)}
```

## Modell

```python
TYPERS['audio'] = track_typed(sound_where, TYPERS['audio'])
eval_sound = FORMS['audio']


@form('audio')
def eval_audio_of(node, env, run):
    if ('Timeline', named_in(node)[0]) not in run.types:
        return eval_sound(node, env, run)
    k = evaluate(node.items[2], env, run).units
    sound = SILENT if reads_samples(run.island) else Audio(())                                # FILE-19
    for n, source, t, shares in clips_at(track_read(node, run), k):
        if source is None:                                                                    # LINE-52
            sound = apply_operator('+', [sound, blended(from_a_clip(node, n, t, env, run), shares)])
        elif isinstance(sound, Audio) and content_of(run.island, source) is not None:
            sound = Audio(sound.voices + (Voice(source, t, blended(1.0, shares), in_element(node.path, run) + (n,)),))
    return sound
```
