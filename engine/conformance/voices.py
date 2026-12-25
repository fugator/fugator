"""voices.py: programs that give sound to an output, for the source `voices` of model.py.

What the host does with a voice in a tick, the model says by itself (`voices_played`, FILE-08 to FILE-12, FILE-96), and no
value of a program shows it. The examples of these rules give a voice few ticks; here come programs with several voices
whose times go on, stand still and jump, and which come and go. This file says nothing about what the host does.

What a program and its script look like is drawn from the seed and the number of the program alone.
"""
import random

TICKS = 16
PROGRAMS = 60                   # for each round
OUTPUT = 'boxen'
HEAD = '''(Sound a :file "a.wav")
(Video b :file "b.mp4" :loop true)
(AudioOut boxen :channels 1)
(Control t :default 0.0)
(Control u :default 0.0)
(Control c :default 0.0)
(Control d :default 1.0)
'''
SCRIPT = ''';; @ 0 a (Sound :duration 1.5)
;; @ 0 b (Video :fps 25 :duration 4.0 :size 2 1)
'''
TIMES = ('(seconds (control t))', '(seconds (control u))', '(+ (seconds (control t)) (seconds 0.5))')
# How far a time goes from one tick to the next beside the tick itself, in seconds: 40 ms are the border (FILE-08).
STEPS = (0.0, 0.0, 0.0, 0.0, 0.001, -0.004, 0.039, -0.039, 0.04, -0.04, 0.041, -0.041, 0.3, -0.7)


def voice(draw):
    """An expression of the type Audio."""
    kind, of, t = draw.randrange(9), draw.choice('ab'), draw.choice(TIMES)
    if kind < 3:
        return f'(audio {of} {t})'
    if kind == 3:
        return f'(audio {of})'
    if kind == 4:
        return f'(* {voice(draw)} 0.5)'
    if kind == 5:
        return f'(+ {voice(draw)} {voice(draw)})'
    if kind == 6:
        return f'(if (< (control {draw.choice("cd")}) 0.5) {voice(draw)} {draw.choice(("(silence)", voice(draw)))})'
    if kind == 7:
        return f'(let [f (fn [t] (audio {of} t))] (+ (f {t}) (f {draw.choice(TIMES)})))'
    return f'(let [g (audio {of} {t})] (+ g g))'


def given(draw):
    """What gives a sound to the output, or none in some ticks."""
    kind, sound = draw.randrange(5), voice(draw)
    if kind == 0:
        return f'(when (< (control {draw.choice("cd")}) 0.5) (output {OUTPUT} {sound}))'
    if kind == 1:
        return f'(output {OUTPUT} {sound})\n(output {OUTPUT} {voice(draw)})'
    if kind == 2:
        return f'(for-each [t [0.0 0.25]] (output {OUTPUT} (+ {sound} (audio a (seconds t)))))'
    return f'(output {OUTPUT} {sound})'


def program(seed, number):
    draw = random.Random(f'{seed} {number}')
    lines, at = [], {'t': 0.0, 'u': 1.0}
    for k in range(1, TICKS):
        for name in at:
            if draw.random() < 0.75:
                at[name] += 1 / 60 + draw.choice(STEPS)
                lines.append(f';; @ {2 * k} {name} {at[name]:.6f}')
        for name in 'cd':
            if draw.random() < 0.3:
                lines.append(f';; @ {2 * k} {name} {draw.random():.3f}')
    return HEAD + given(draw) + '\n' + SCRIPT + '\n'.join(lines) + '\n'


def programs(seed, rounds):
    return [program(seed, number) for number in range(PROGRAMS * rounds)]
