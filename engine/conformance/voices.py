"""voices.py: programs that give sound to an output and show a film, for the source `voices` of model.py.

What the host does with a voice in a tick, the model says by itself (`voices_played`, FILE-08 to FILE-12, FILE-96,
MEDIA-01), and no value of a program shows it. The examples of these rules give a voice few ticks; here come programs with
several voices whose times go on, stand still and jump, and which come and go. Most of them another version replaces while
they play, as `fugator play` lets it: also one with other files, whose content the lines `;; @ 0` of that version say
(MEDIA-02). And pictures of the film are not there in time (MEDIA-05, MEDIA-06). In others each element of a list has its
sound, which often a function gives that stands outside of the list. This file says nothing about what the host does.

What a program and its script look like is drawn from the seed and the number of the program alone.
"""
import random
import re

TICKS = 16
PROGRAMS = 60                   # for each round
ON_A_TIMELINE = 30              # and so many more, whose sounds also come from the tracks of a Timeline (LINE-36)
IN_ELEMENTS = 60                # and so many, in which the elements of lists have a sound each (FILE-96)
OUTPUT = 'boxen'
SWAP = ';; === swap '           # what stands before another version, with how many ticks of main lie before it
HEAD = '''(Sound a :file "a.wav")
(Video b :file "b.mp4" :loop true :size :original)
(Images e :folder "e" :size :original)
(AudioOut boxen :channels 1)
'''
TIMELINE = '''(Timeline s
  (Track v (Clip a 0:00 :from 0.25 :until 1 :fade-out 0.3) (Clip b 0:00.5 :fade-in 0.1) (Clip a 1.2))
  (Track w (Clip b 0:00) (Clip b 0:00.6 :from 0.6) (Clip a 0:01 :fade-in 0.5)))
'''
SOURCES, TRACKS = ('a', 'b'), ('s.v', 's.w')
SCRIPT = ''';; @ 0 a (Sound :duration 1.5)
;; @ 0 b (Video :fps 25 :duration 4.0 :size 2 1)
;; @ 0 e (Images :size 2 1 :names "a.png" "b.png" "a.png")
'''
ANEW = ''';; @ 0 a (Sound :duration 0.75)
;; @ 0 b (Video :fps 50 :duration 1.0 :size 2 1)
;; @ 0 e (Images :size 2 1 :names "c.png" "b.png")
'''
FILES = (('"a.wav"', '"z.wav"'), ('"b.mp4"', '"z.mp4"'), ('"e"', '"z"'))
CLIPS = ((':from 0.25', ':from 0.3'), ('0:00.5 ', '0:00.4 '), ('(Clip b 0:00)', '(Clip a 0:00)'), ('w (Clip', 'x (Clip a 0:00)) (Track w (Clip'))
# Two times and two numbers from 0 to 1, each of which has a value of its own in every tick.
TIMES = ('(seconds p)', '(seconds q)', '(+ (seconds p) (seconds 0.5))')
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
        return f'(if (< {draw.choice("xy")} 0.5) {voice(draw, sources)} {draw.choice(("(silence)", voice(draw, sources)))})'
    if kind == 7:
        return f'(let [f (fn [t] (audio {of} t))] (+ (f {t}) (f {draw.choice(TIMES)})))'
    return f'(let [g (audio {of} {t})] (+ g g))'


def given(draw, sources):
    """What gives a sound to the output, or none in some ticks."""
    kind, sound = draw.randrange(6), voice(draw, sources)
    if kind == 0:
        return f'(when (< {draw.choice("xy")} 0.5) (output {OUTPUT} {sound}))'
    if kind == 1:
        return f'(output {OUTPUT} {sound})\n(output {OUTPUT} {voice(draw, sources)})'
    if kind == 2:
        return f'(for-each [t [0.0 0.25]] (output {OUTPUT} (+ {sound} (audio a (seconds t)))))'
    if kind == 3:                                   # one sound that two places of the program give in turn
        of = draw.choice(sources)
        two = [f'(audio {of} {draw.choice(TIMES)})' for _ in range(2)]
        return f'(output {OUTPUT} (if (< {draw.choice("xy")} 0.5) {" ".join(two)}))'
    return f'(output {OUTPUT} {sound})'


def value(draw):
    """What the program shows: a picture of the film or of the folder, or how it is with a source."""
    kind, otherwise = draw.randrange(6), draw.choice(('', ' :else (texture e 0)'))
    if kind < 2:
        return f'(texture b {draw.choice(TIMES)}{otherwise})'
    if kind == 2:
        return f'(texture b{otherwise})'
    if kind == 3:
        return f'(texture e (round-int (* 9.0 x)))'
    of = draw.choice('abe')
    return draw.choice((f'(ok? {of})', f'(ready? {of})', f'(age {of})'))


def another(draw, head, sources, body):
    """What a program looks like after someone has worked on it."""
    counts, sound, shown = body
    kind = draw.randrange(6)
    if kind == 0:                                   # it says the same, once with a chain
        chain = sound.replace(f'(output {OUTPUT} ', f'(|> {OUTPUT} (output ', 1) + ')'
        is_one = sound.startswith('(output') and '\n' not in sound
        body = counts, chain if is_one and draw.random() < 0.5 else sound, shown
        return written(head.replace('\n', '  ; as before\n'), body)
    if kind == 1:
        sound = f'(output {OUTPUT} {voice(draw, sources)})'
    elif kind == 2:
        sound = given(draw, sources)
    elif kind == 3:
        shown = value(draw)
    if kind > 2:
        for old, new in FILES + CLIPS * (sources != SOURCES):
            head = head.replace(old, new) if draw.random() < 0.5 else head
    return written(head, (counts, sound, shown))


def written(head, body):
    counts, sound, shown = body
    return f'{head}(let [{counts}]\n  {sound}\n  {shown})\n'


def in_parts(draw, parts, swap):
    """A number that is another expression of the tick n in each of a few parts of the program. One of them may begin with
    the first tick of another version."""
    begins = sorted({*draw.sample(range(1, TICKS), draw.randrange(1, 4)), *draw.choice(((), (swap,)))})
    last, *before = [parts(k) for k in range(len(begins), -1, -1)]
    return ''.join(f'(if (< n {k}.0) {of} ' for k, of in zip(begins, before[::-1])) + last + ')' * len(begins)


def program(seed, number, on_a_timeline=False):
    draw = random.Random(f'{seed} {number}' + ' Timeline' * on_a_timeline)
    head, sources = (HEAD + TIMELINE, SOURCES + TRACKS) if on_a_timeline else (HEAD, SOURCES)
    swap = draw.randrange(1, TICKS)
    # In each part a time goes on with the ticks, stands still or goes on a little faster or slower, and from one part to
    # the next it may jump.
    passes = [0.0, 1 / 60, 1 / 60, 1 / 60 + 0.004, -1 / 60]

    def time(_):
        return f'(+ {draw.randrange(4) / 4 + draw.choice(STEPS):.3f} (* {draw.choice(passes):.6f} n))'

    counts = f'n (+ (prev n -1.0) 1.0)\n      p {in_parts(draw, time, swap)}\n      q {in_parts(draw, time, swap)}'
    # Whether it is less than a half changes from each part to the next.
    for name in 'xy':
        counts += f'\n      {name} {in_parts(draw, lambda k: f"{(k % 2 + draw.random()) / 2:.3f}", swap)}'
    lines = []
    for k in range(1, TICKS):
        for film in {draw.randrange(60) for _ in range(draw.choice((0, 0, 12)))}:
            lines.append(f';; @ {2 * k} b :late {film}' + draw.choice(('', f' :shows {draw.randrange(60)}')))
        for name in ('a.png', 'b.png'):
            if draw.random() < 0.2:
                lines.append(f';; @ {2 * k} e :late "{name}"')
    body = counts, given(draw, sources), value(draw)
    text = written(head, body) + SCRIPT + '\n'.join(lines) + '\n'
    if draw.random() < 0.75:
        text += f'{SWAP}{swap}\n{another(draw, head, sources, body)}{ANEW}'
    return text


def numbers(draw):
    """A list of a few numbers, now and then with one of them twice."""
    few = draw.choices(range(1, 4), k=3) if draw.random() < 0.2 else draw.sample(range(1, 6), draw.randrange(1, 4))
    return f'[{" ".join(map(str, few))}]'


def of_a_list(draw, sound):
    """What the sounds of the elements e of a list give together. The list is another one from some tick on."""
    few = f'(if (< n {draw.randrange(1, TICKS)}.0) {numbers(draw)} {numbers(draw)})'
    if draw.random() < 0.2:
        return f'(fold (silence) {few} (fn [so-far e] (+ so-far {sound})))'
    key = draw.choice((' :key e', ' :key e', ' :key (mod e 2)', ''))
    return f'(fold (silence) (for-each [e {few}{key}] {sound}) (fn [a b] (+ a b)))'


def of_an_element(draw, functions, depth):
    """The sound of the element e, which these functions can give, too, and up to so many lists in one another."""
    kind = draw.randrange(8)
    if kind < 3 and functions:
        return f'({draw.choice(functions)} e)'
    if kind == 3:
        return f'(+ {of_an_element(draw, functions, 0)} {of_an_element(draw, functions, 0)})'
    if 3 < kind < 7 and depth:
        return of_a_list(draw, of_an_element(draw, functions, depth - 1))
    return f'(audio {draw.choice(SOURCES)} (+ (seconds p) (seconds (* {draw.choice((0.02, 0.5))} (float e)))))'


def in_elements(seed, number):
    """A program in which the elements of lists have a sound each. Its time goes on with the ticks and jumps at most once."""
    draw = random.Random(f'{seed} {number} elements')
    jumps, swap = draw.randrange(1, 2 * TICKS), draw.randrange(1, TICKS)
    # After it the program says the same, has other lists, gives another sound with the same functions, or is another one.
    kind = draw.choice((None, 'same', 'lists', 'sound', 'other'))
    # The model counts the key of a list in a function twice, so no other place in the program has the same ones (#1283).
    depth = int(kind in (None, 'same', 'lists'))

    def of_functions():
        functions = {}
        for name in 'fgh'[:draw.randrange(4)]:
            functions[name] = of_an_element(draw, list(functions), depth)
        return functions

    def program(functions):
        sound = of_a_list(draw, of_an_element(draw, list(functions), 2))
        counts = f'n (+ (prev n -1.0) 1.0)\n      p (+ (if (< n {jumps}.0) 0.25 0.5) (* {1 / 60:.6f} n))'
        called, needed = '', sound                  # what e is in a function that nothing calls, nobody could say
        for name, of in reversed(functions.items()):
            if f'({name} e)' in needed:
                called, needed = f'\n      {name} (fn [e] {of}){called}', needed + of
        return written(HEAD, (counts + called, f'(output {OUTPUT} {sound})', 'n'))

    functions = of_functions()
    text = other = program(functions)
    if kind == 'same':
        other = text.replace('\n', '  ; as before\n', 1)
    elif kind == 'lists':
        other = re.sub(r'\[[0-9 ]+\]', lambda few: numbers(draw) if draw.random() < 0.5 else few[0], text)
        other = other.replace(*FILES[0]) if draw.random() < 0.3 else other
    elif kind:
        other = program(functions if kind == 'sound' else of_functions())
    return text + SCRIPT + (f'{SWAP}{swap}\n{other}{SCRIPT}' if kind else '')


def versions(text):
    """The first version of such a program, and each that replaces it with how many ticks of main lie before it."""
    first, *others = text.split(SWAP)
    return first, [(int(after), version) for after, version in (other.split('\n', 1) for other in others)]


def programs(seed, rounds):
    alone = [program(seed, number) for number in range(PROGRAMS * rounds)]
    of_tracks = [program(seed, number, on_a_timeline=True) for number in range(ON_A_TIMELINE * rounds)]
    return alone + of_tracks + [in_elements(seed, number) for number in range(IN_ELEMENTS * rounds)]
