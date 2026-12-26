"""voices.py: programs that give sound to an output, for the source `voices` of model.py.

What the host does with a voice in a tick, the model says by itself (`voices_played`, FILE-08 to FILE-12, FILE-96), and no
value of a program shows it. The examples of these rules give a voice few ticks; here come programs with several voices
whose times go on, stand still and jump, and which come and go. This file says nothing about what the host does.

What a program and its script look like is drawn from the seed and the number of the program alone.
"""
import random

TICKS = 16
PROGRAMS = 60                   # for each round
ON_A_TIMELINE = 30              # and so many more, whose sounds also come from the tracks of a Timeline (LINE-36)
OUTPUT = 'boxen'
HEAD = '''(Sound a :file "a.wav")
(Video b :file "b.mp4" :loop true)
(AudioOut boxen :channels 1)
(Control t :default 0.0)
(Control u :default 0.0)
(Control c :default 0.0)
(Control d :default 1.0)
'''
TIMELINE = '''(Timeline s
  (Track v (Clip a 0:00 :from 0.25 :until 1 :fade-out 0.3) (Clip b 0:00.5 :fade-in 0.1) (Clip a 1.2))
  (Track w (Clip b 0:00) (Clip b 0:00.6 :from 0.6) (Clip a 0:01 :fade-in 0.5)))
'''
SOURCES, TRACKS = ('a', 'b'), ('s.v', 's.w')
SCRIPT = ''';; @ 0 a (Sound :duration 1.5)
;; @ 0 b (Video :fps 25 :duration 4.0 :size 2 1)
'''
TIMES = ('(seconds (control t))', '(seconds (control u))', '(+ (seconds (control t)) (seconds 0.5))')
# How far a time goes from one tick to the next beside the tick itself, in seconds: 40 ms are the border (FILE-08).
STEPS = (0.0, 0.0, 0.0, 0.0, 0.001, -0.004, 0.039, -0.039, 0.04, -0.04, 0.041, -0.041, 0.3, -0.7)


def voice(draw, sources):
    """An expression of the type Audio."""
    kind, of, t = draw.randrange(9), draw.choice(sources), draw.choice(TIMES)
    if kind < 3 or kind == 3 and of in TRACKS:          # a track is read at a place (LINE-10)
        return f'(audio {of} {t})'
    if kind == 3:
        return f'(audio {of})'
    if kind == 4:
        return f'(* {voice(draw, sources)} 0.5)'
    if kind == 5:
        return f'(+ {voice(draw, sources)} {voice(draw, sources)})'
    if kind == 6:
        return f'(if (< (control {draw.choice("cd")}) 0.5) {voice(draw, sources)} {draw.choice(("(silence)", voice(draw, sources)))})'
    if kind == 7:
        return f'(let [f (fn [t] (audio {of} t))] (+ (f {t}) (f {draw.choice(TIMES)})))'
    return f'(let [g (audio {of} {t})] (+ g g))'


def given(draw, sources):
    """What gives a sound to the output, or none in some ticks."""
    kind, sound = draw.randrange(5), voice(draw, sources)
    if kind == 0:
        return f'(when (< (control {draw.choice("cd")}) 0.5) (output {OUTPUT} {sound}))'
    if kind == 1:
        return f'(output {OUTPUT} {sound})\n(output {OUTPUT} {voice(draw, sources)})'
    if kind == 2:
        return f'(for-each [t [0.0 0.25]] (output {OUTPUT} (+ {sound} (audio a (seconds t)))))'
    return f'(output {OUTPUT} {sound})'


def program(seed, number, on_a_timeline=False):
    draw = random.Random(f'{seed} {number}' + ' Timeline' * on_a_timeline)
    lines, at = [], {'t': 0.0, 'u': 1.0}
    for k in range(1, TICKS):
        for name in at:
            if draw.random() < 0.75:
                at[name] += 1 / 60 + draw.choice(STEPS)
                lines.append(f';; @ {2 * k} {name} {at[name]:.6f}')
        for name in 'cd':
            if draw.random() < 0.3:
                lines.append(f';; @ {2 * k} {name} {draw.random():.3f}')
    head, sources = (HEAD + TIMELINE, SOURCES + TRACKS) if on_a_timeline else (HEAD, SOURCES)
    return head + given(draw, sources) + '\n' + SCRIPT + '\n'.join(lines) + '\n'


def programs(seed, rounds):
    return [program(seed, number) for number in range(PROGRAMS * rounds)] + [
        program(seed, number, on_a_timeline=True) for number in range(ON_A_TIMELINE * rounds)]
