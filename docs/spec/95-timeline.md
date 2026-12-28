---
type: chapter
title: "Timeline"
status: draft
date: 2026-12-24
needs:
  - "[[83-state-operators]]"
  - "[[87-files]]"
  - "[[88-failure]]"
  - "[[91-sequences]]"
---
# Timeline

Ein Stück hat einen Ablaufzettel: Bei 0:28 kommt der zweite Film, um 2:00 steht der Wind auf voll, ab 4:00 läuft es im Kreis, bis jemand Go sagt. Eine `Timeline` schreibt ihn auf, als Deklaration mit Spuren aus Werten, Filmen und Tönen über der Zeit. Sie läuft nicht von selbst: Das Programm liest sie an einer Stelle, wie es einen Film an einer Zeit liest, und `playhead` gibt ihm diese Stelle Tick für Tick. Das Kapitel bringt die Regeln des Pakets „Zustände und Timeline“ ([[ADR-0145]]) zur Timeline; die zu den Zuständen stehen in [[94-states]].

Ein Stück, das nach drei Ticks im Kreis läuft, bis in Tick 7 das Go kommt, und dann weitergeht. Gezeigt sind der Teil und der Tick, bei dem der Kopf steht:

```fuga clean value=[0|0],[0|1],[0|2],[1|3],[1|4],[1|5],[1|3],[1|4],[1|5],[2|6]
(Timeline stueck
  (Track teil (Key 0:00 0) (Key 0:00.05 1) (Key 0:00.1 2))
  (Loop 0:00.05 0:00.1))
(let [n (+ (prev n -1) 1)
      k (playhead stueck :leave (= n 7))]
  [(track stueck.teil k) (round-int (* 60.0 (seconds k)))])
```

## Wie sie geschrieben ist

| Teil | Angaben | heißt |
| --- | --- | --- |
| `(Track name (Key zeit wert) …)` | `:ease` mit `:in`, `:out` oder `:in-out` | eine Spur aus Werten, gelesen mit `(track t.name k)` |
| `(Track name (Clip quelle zeit) …)` | `:until`, `:from`, `:fade-in`, `:fade-out`, jedes eine Zeit | eine Spur aus Bildern, Filmen oder Tönen, gelesen mit `(texture t.name k)` und `(audio t.name k)` |
| `(Loop anfang ende)` | keine | ein Kreis, in dem `playhead` bleibt, bis `:leave` wahr war |
| `(Marker name zeit)` | keine | eine Marke, gefragt mit `(passed? t.name k)` |

Ein `Piece` ist ein Teil, ein `Key` oder ein `Clip`, wie er dasteht; `piece` liest ihn nach `SHAPES`, und `timeline_faults` sammelt, was die Regeln unten als Fehler melden.

```python
SHAPES = {                # head -> (what stands at its places, what stands behind each of its words)
    'Key': (('time', 'value'), {':ease': 'curve'}),
    'Clip': (('name', 'time'), {':until': 'time', ':from': 'time', ':fade-in': 'time', ':fade-out': 'time'}),
    'Loop': (('time', 'time'), {}),
    'Marker': (('name', 'time'), {})}
CURVES = {':in': 'ease-in', ':out': 'ease-out', ':in-out': 'ease-in-out'}
FITS = {'time': lambda node: isinstance(node, Atom) and not is_keyword(node), 'value': lambda node: not is_keyword(node),
        'name': lambda node: isinstance(node, Atom) and is_name(node), 'curve': lambda node: text_of(node) in CURVES}


@dataclass(frozen=True)
class Piece:
    """A Key, a Clip, a Loop or a Marker: its form, what stands at its places, and what stands behind its words."""
    node: object
    args: tuple
    options: dict

    def time(self, word):
        """The time behind this word; None where it does not stand there."""
        return time_on(self.options[word]) if word in self.options else None


def piece(node):
    """The Piece of a form with one of these heads; None where it is written otherwise (LINE-29)."""
    places, options = SHAPES[node.items[0].text]
    args, rest = node.items[1:][:len(places)], node.items[1:][len(places):]
    behind = {w.text: v for w, v in zip(rest[::2], rest[1::2]) if is_keyword(w) and w.text in options}
    if len(args) < len(places) or 2 * len(behind) != len(rest):
        return None
    found = [*zip(places, args), *((options[w], v) for w, v in behind.items())]
    return Piece(node, args, behind) if all(is_blank(x) or FITS[what](x) for what, x in found) else None


def at(p):
    """The time at which a Key, a Clip or a Marker stands."""
    return time_on(p.args[0] if p.node.items[0].text == 'Key' else p.args[1])


def named_parts(tree, head):
    """The parts of a Timeline with this head, as they stand; a head alone is none (LINE-29)."""
    return [p for p in tree.items[2:] if is_form(p, head) and len(p.items) > 1]


def track_of(tree, name):
    """The first Track of this name; the forms that read one know that it is there (LINE-28)."""
    return next(p for p in named_parts(tree, 'Track') if text_of(p.items[1]) == name)


def pieces_in(track, head):
    """The Keys or the Clips of a Track; an entry that is neither or is written otherwise is left out."""
    return [p for p in (piece(e) for e in track.items[2:] if is_form(e, head)) if p is not None]


def loops_of(tree):
    """(beginning, end) of each Loop."""
    return [(time_on(p.args[0]), time_on(p.args[1])) for p in map(piece, named_parts(tree, 'Loop'))]


def marker_of(tree, name):
    """The time of the Marker of this name; None where there is none."""
    return next((at(p) for p in map(piece, named_parts(tree, 'Marker')) if p is not None and p.args[0].text == name), None)


@scanner('Timeline')
def scan_timeline(node, scope, owner, facts):
    if len(node.path) != 1 or len(node.items) < 2 or not is_name(node.items[1]):
        leave_open(facts, 'library', f'Timeline in Zeile {node.line}')
        return
    facts.note('timelines', node)
    for track in named_parts(node, 'Track'):
        for key in pieces_in(track, 'Key'):
            scan(key.args[1], scope, owner, facts)


NO_PAIRS.append('Timeline')
LEAVES_READ.append('Timeline')


def way_from_a_track(node, k, facts):
    """What stands in a Track goes to what reads it (FAIL-37)."""
    if not noted(node, 'timelines', facts):
        return None
    name = text_of(node.items[1]), text_of(node.items[k].items[1])
    return [n.path for n in facts.notes.get('timeline-reads', []) if named_in(n) == name], [], []


WAYS.append(way_from_a_track)


def said_of(facts, rule, code='E-TIMELINE-01'):
    """The findings of one rule about how each Timeline is written."""
    return [Finding(code, line, text) for tree in facts.notes.get('timelines', []) for found, line, text in timeline_faults(tree) if found == rule]


def timeline_faults(tree):
    """(rule, line, text) for each thing in a Timeline that is not written as the rules say."""
    out = []
    for part in [p for p in tree.items[2:] if not is_blank(p)]:      # what a hole leaves open is no fault (HOLE-02)
        head = next((h for h in ('Track', 'Loop', 'Marker') if is_form(part, h)), None)
        if head != 'Track':
            out += piece_faults(part, head)
            continue
        entries = [e for e in part.items[2:] if not is_blank(e)]
        kinds = {next((h for h in ('Key', 'Clip') if is_form(e, h)), None) for e in entries}
        if len(part.items) < 2 or not (is_name(part.items[1]) or is_blank(part.items[1])):
            out.append(('LINE-29', part.line, f'{text_of(part)} ist nicht als (Track name …) geschrieben'))
        elif len(kinds) > 1 or None in kinds or len(part.items) == 2:
            out.append(('LINE-05', part.line, f'die Spur {part.items[1].text} besteht nicht aus Keys oder aus Clips'))
        else:
            for kind in kinds:
                out += [fault for e in entries for fault in piece_faults(e, kind)] + order_faults(pieces_in(part, kind))
            out += endless([] if is_blank(part.items[-1]) else pieces_in(part, 'Clip')) + fades_below_zero(pieces_in(part, 'Clip'))
    return out + loop_faults([p for p in map(piece, named_parts(tree, 'Loop')) if p is not None])


def piece_faults(node, head):
    p = None if head is None else piece(node)
    if p is None and any(map(is_blank, getattr(node, 'items', ()))):
        return []
    if p is None:
        return [('LINE-29', node.line, f'{text_of(node)} kennt eine Timeline nicht')]
    places, options = SHAPES[head]
    times = [x for what, x in zip(places, p.args) if what == 'time'] + [x for w, x in p.options.items() if options[w] == 'time']
    return [('LINE-04', x.line, f'{x.text} ist keine Zeit in einer Timeline: m:ss, h:mm:ss oder eine Zahl in Sekunden') for x in times
            if time_on(x) is None and not is_blank(x)]
```

![[LINE-01]]

![[LINE-02]]

![[LINE-29]]

### Zeiten

![[LINE-03]]

![[LINE-04]]

![[LINE-35]]

### Spuren

![[LINE-05]]

![[LINE-06]]

![[LINE-07]]

![[LINE-08]]

![[LINE-37]]

![[LINE-30]]

## Eine Stelle lesen

`track`, `passed?` und `playhead` nennen immer eine `Timeline`, `texture` und `audio` nur manchmal ([[LINE-38]]); sonst lesen sie eine Quelle ([[87-files]]).

```python
READS_TRACK = {'track': 'Key', 'texture': 'Clip', 'audio': 'Clip'}      # a form that reads a track -> what the track is made of


def named_in(node):
    """(the name of the Timeline, the name of its part) that a reader names; two empty words where it names none."""
    text = node.items[1].text if len(node.items) > 1 and is_other_leaf(node.items[1]) else ''
    name, dot, part = text.partition('.')
    return name, part


def tracks_named(node, facts):
    """The Track a form reads, where named_part says that there is one (LINE-28); more only where a name stands twice."""
    name, part = named_in(node)
    return [track for tree in facts.notes.get('timelines', []) if text_of(tree.items[1]) == name
            for track in named_parts(tree, 'Track') if text_of(track.items[1]) == part]


def timeline_named(name, trees):
    return next((t for t in trees if is_form(t, 'Timeline') and len(t.items) > 1 and text_of(t.items[1]) == name), None)


def scan_timeline_read(node, scope, owner, facts):
    facts.note('timeline-reads', node)
    for hole in filter(is_blank, node.items[1:2]):        # it names a part once the hole is filled
        facts.note('holes', hole)
        leave_open(facts, 'library', f'{text_of(node)} in Zeile {node.line}')
    for x in node.items[2:]:
        if not is_keyword(x):
            scan(x, scope, owner, facts)


def or_a_source(before):
    """The scanner of texture or audio: of a Timeline, else as before."""
    def scan_either(node, scope, owner, facts):
        name, part = named_in(node)
        if not (part or timeline_named(name, facts.top)) or resolve(Atom(name, node.line, node.items[1].path), scope, owner).binding is not None:
            return before(node, scope, owner, facts)
        facts.note('timeline-files', node)
        scan_timeline_read(node, scope, owner, facts)
    return scan_either


for head in ('texture', 'audio'):
    SCANNERS[head] = or_a_source(SCANNERS[head])
SCANNERS['track'] = scan_timeline_read
READERS.append(lambda facts: [(n.line, n.path, text_of(n)) for n in facts.notes.get('timeline-files', [])])    # PURE-49
READING.append('track')                                   # what stands in the Timeline is an input of what reads it (INCR-09)


def reads_a_timeline(node, facts):
    return any(n.path == node.path for n in facts.notes.get('timeline-reads', []))


def rest_typed(sig, node, t):
    """The type of a reader whose first word names a part of a Timeline and is no argument; where it names none, the
    checker does not look at what stands behind it (LINE-28), as at a source (FILE-76)."""
    if not named_part(node, t.facts):
        t.give_up(*[type_of(x, t) for x in node.items[2:] if not is_keyword(x)])
        return sig.result
    return call_with(sig, Seq(node.open, node.items[:1] + node.items[2:], node.line, node.path), t)


def track_typed(result, before=None):
    """The typer of a form that reads a track: result(node, typing) is the type of what it gives."""
    def type_track(node, t):
        if not reads_a_timeline(node, t.facts):
            return before(node, t)
        if len(node.items) != 2:                          # LINE-10
            rest_typed(Signature(node.items[0].text, [DURATION], {}, DURATION, {}), node, t)
        return result(node, t) if named_part(node, t.facts) else ANY
    return type_track


@functools.lru_cache(maxsize=32)
def timelines_of(trees):
    """For the run: ('Timeline', name) -> the Timeline of this name and the program it stands in."""
    return {('Timeline', text_of(t.items[1])): (t, trees) for t in trees if is_form(t, 'Timeline') and len(t.items) > 1}


TYPED.append(timelines_of)


def timeline_read(node, run):
    """The Timeline that a form names, in the run."""
    return run.types[('Timeline', named_in(node)[0])][0]


def tracks_read(places, facts):
    """The Tracks that a form at one of these places reads; the whole Timeline where it names none that is there."""
    out = []
    for node in facts.notes.get('timeline-reads', []):
        if any(lies_in(node.path, p) for p in places):
            out += [t.path for t in (tracks_named(node, facts) if named_part(node, facts) else [t for t in facts.top if is_form(t, 'Timeline')])]
    return out


FIXED.append('Timeline')                                  # what the checker computes for a Control may read one (LINE-08, SRC-12)
READ_THERE.append(tracks_read)


def track_read(node, run):
    """The Keys or Clips of the track that a form reads, in the run."""
    return pieces_in(track_of(timeline_read(node, run), named_in(node)[1]), READS_TRACK[node.items[0].text])


def share(part, whole):
    """The share part/whole of a time, rounded once (LINE-33, LINE-34)."""
    return rounded(part, whole, False)
```

![[LINE-28]]

![[LINE-38]]

![[LINE-10]]

## Werte

![[LINE-09]]

![[LINE-11]]

![[LINE-12]]

![[LINE-33]]

![[LINE-13]]

![[LINE-14]]

## Bilder, Filme und Töne

```python
def clip_end(clips, n):
    """The time before which the n-th clip of a track holds; None without an end (LINE-15)."""
    if ':until' in clips[n].options:
        return clips[n].time(':until')
    return at(clips[n + 1]) + (clips[n + 1].time(':fade-in') or 0) if n + 1 < len(clips) else None


def clips_at(clips, k):
    """(its place in the track, its source, the time in the source, the shares of its blends) for each clip that holds
    at k."""
    out = []
    for n, clip in enumerate(clips):
        begins, ends = at(clip), clip_end(clips, n)
        if begins <= k and (ends is None or k < ends):
            left = [(clip.time(':fade-in'), k - begins), (clip.time(':fade-out'), None if ends is None else ends - k)]
            out.append((n, clip.args[0].text, k - begins + (clip.time(':from') or 0),
                        [share(gone, whole) for whole, gone in left if whole is not None and gone < whole]))
    return out
```

![[LINE-15]]

![[LINE-16]]

![[LINE-17]]

![[LINE-31]]

![[LINE-18]]

![[LINE-36]]

![[LINE-19]]

![[LINE-34]]

![[LINE-20]]

![[LINE-39]]

## Der Kopf

Ein `playhead` hält, wo er steht, und ob der Wert hinter `:leave` wahr war, seit er in dem Kreis ist, in dem er steht.

```python
HEAD = '(playhead)'       # the cell of a playhead
PASSED = '(passed?)'      # the cell of a passed?: the place of the tick before


@dataclass(frozen=True)
class Head:
    """What a playhead holds: its place, in units of show time, whether :leave was true since it came into the loop,
    whether it runs, and whether :leave was true in this tick."""
    at: int
    leaves: bool
    runs: bool = True
    leave: bool = False


def holding_a_place(head, sig, what):
    """A form with state that names a Timeline first (LINE-21, LINE-26)."""
    @scanner(head)
    def scan_place(node, scope, owner, facts):
        facts.note('state-calls', (node, what))
        scan_timeline_read(node, scope, owner, facts)

    @typer(head)
    def type_place(node, t):
        return rest_typed(sig, node, t)
    HOLDING.append(head)
    TIMED.append(head)


holding_a_place('playhead', Signature('playhead', [], {':run': (BOOL, 'true'), ':to': (Con(OPTION, (DURATION,)), '(None)'), ':leave': (BOOL, 'false')}, DURATION, {}),
                'die Stelle auf einer Timeline')
holding_a_place('passed?', Signature('passed?', [DURATION], {}, BOOL, {}), 'passed? hält die Stelle des vorigen Ticks')


def through(head, time, loops):
    """The head after the part of a gap that is no period, in which each of these Loops held it as often as the time brought
    it round (LAG-18)."""
    at, leaves, end = head.at, head.leaves, head.at + time
    for begins, ends in sorted(loops):
        if begins <= at < ends and leaves and end >= ends:
            at, leaves = ends, False                      # out at its end (LINE-24)
        elif at < ends and end >= ends:
            return replace(head, at=begins + (end - begins) % (ends - begins), leaves=False)
        elif begins <= end < ends:
            return replace(head, at=end, leaves=leaves and begins <= at)
    return replace(head, at=end, leaves=False)


@form('playhead')
def eval_playhead(node, env, run):
    behind = {w.text: evaluate(x, env, run) for w, x in zip(node.items[2::2], node.items[3::2])}
    loops = loops_of(timeline_read(node, run))
    leave, to, runs = behind.get(':leave', False), behind.get(':to', Case('None', ())), behind.get(':run', True)
    if to.name == 'Some':
        now = head_at(to.payload[0].units, loops, leave)  # LINE-22
    elif (node.path, HEAD) not in run.cells:
        now = head_at(0, loops, leave)
    else:
        before, time = run.cells[(node.path, HEAD)], lapse(node.path, run)
        if runs and before.runs and time.whole > time.beat:     # a head that begins to run in this tick saw no gap (LAG-15)
            held = [] if leave and before.leave else loops      # a :leave that is true on both sides was true all the time (LAG-18)
            before = through(before, time.whole - time.beat, [loop for loop in held if loop[1] - loop[0] >= time.beat])
        now = moved(before, time.beat if runs else 0, loops, leave)
    run.fresh[(node.path, HEAD)] = replace(now, runs=runs, leave=leave)
    return time_counted(Duration, now.at)                      # TIME-49
```

![[LINE-21]]

![[LINE-22]]

### Kreise

![[LINE-23]]

![[LINE-24]]

![[LINE-25]]

### Marken

![[LINE-26]]

![[LINE-27]]

## Beim Swap

Eine Zeit und ein Wert in einer `Timeline` sind Literale im Text. Wer sie ändert, ändert keinen Zustand: Der Kopf steht, wo er stand, und die Spur gilt sofort (Z6). Hier rückt beim Swap ein `Key` vor:

```fuga clean value=0.0,0.0,1.0,1.0
(Timeline stueck (Track licht (Key 0:00 0) (Key 0:00.05 1)))
(let [k (playhead stueck)] (if (= (track stueck.licht k) 1) 1.0 0.0))
;; === swap 2
(Timeline stueck (Track licht (Key 0:00 0) (Key 0:00.03 1)))
(let [k (playhead stueck)] (if (= (track stueck.licht k) 1) 1.0 0.0))
```

## Module

![[LINE-32]]

## Muster für die kleinen Programme

Wie in [[94-states]] stehen ein Kopf, der läuft oder steht, und einer in einem Kreis in jedem anderen Muster:

```small top 4
(Timeline t (Track a (Key 0:00 0) (Key 0:00.03 1)) (Loop 0:00 0:00.05) (Marker m 0:00.03))
(track t.a (playhead t :run {}))
(track t.a (playhead t :leave {}))
(passed? t.m (playhead t :run {}))
```
