---
type: chapter
title: "Timeline"
status: draft
date: 2026-12-24
needs:
  - "[[53-purity]]"
  - "[[81-animation]]"
  - "[[83-state-operators]]"
  - "[[87-files]]"
  - "[[88-failure]]"
  - "[[90-program]]"
  - "[[91-sequences]]"
---
# Timeline

Ein Stück hat einen Ablaufzettel: Bei 0:28 kommt der zweite Film, um 2:00 steht der Wind auf voll, ab 4:00 läuft es im Kreis, bis jemand Go sagt. Eine `Timeline` schreibt ihn auf, als Deklaration mit Spuren aus Werten, Filmen und Tönen über der Zeit. Sie läuft nicht von selbst: Das Programm liest sie an einer Stelle, wie es einen Film an einer Zeit liest, und `playhead` gibt ihm diese Stelle Tick für Tick. Das Kapitel bringt die Regeln des Pakets „Zustände und Timeline“ ([[ADR-0145]]) zur Timeline; die zu den Zuständen stehen in [[94-states]]. Aus dem Paket „Timeline als Wert“ ([[ADR-0195]]) kommen die Clips, die rechnen, und die Partitur: ein Ablaufzettel, den ein Programm selbst schreibt, spielt und ändert.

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
| `(Track name (Clip (fn [t] …) zeit) …)` | dieselben | eine Spur, die rechnet, gelesen mit `(track t.name k :else x)`, `(texture t.name k)` oder `(audio t.name k)` |
| `(Loop anfang ende)` | keine | ein Kreis, in dem `playhead` bleibt, bis `:leave` wahr war |
| `(Marker name zeit)` | keine | eine Marke, gefragt mit `(passed? t.name k)` |

Ein `Piece` ist ein Teil, ein `Key` oder ein `Clip`, wie er dasteht; `piece` liest ihn nach `SHAPES`, und `timeline_faults` sammelt, was die Regeln unten als Fehler melden.

```python
SHAPES = {                # head -> (what stands at its places, what stands behind each of its words)
    'Key': (('time', 'value'), {':ease': 'curve'}),
    'Clip': (('source', 'time'), {':until': 'time', ':from': 'time', ':fade-in': 'time', ':fade-out': 'time'}),
    'Loop': (('time', 'time'), {}),
    'Marker': (('name', 'time'), {})}
CURVES = {':in': 'ease-in', ':out': 'ease-out', ':in-out': 'ease-in-out'}
FITS = {'time': lambda node: isinstance(node, Atom) and not is_keyword(node), 'value': lambda node: not is_keyword(node),
        'name': lambda node: isinstance(node, Atom) and is_name(node), 'curve': lambda node: text_of(node) in CURVES,
        'source': lambda node: FITS['name'](node) or is_form(node, 'fn')}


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


def fns_in(track):
    """(its place in the Track, its fn) for each Clip whose source is a fn (LINE-40)."""
    return [(n, clip.args[0]) for n, clip in enumerate(pieces_in(track, 'Clip')) if is_call(clip.args[0])]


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
        for value in [key.args[1] for key in pieces_in(track, 'Key')] + [fn for n, fn in fns_in(track)]:
            scan(value, scope, owner, facts)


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
    for word, x in zip(node.items[1:], node.items[2:]):
        if not is_keyword(x):
            scan(x, *((facts.notes['around'], None) if isinstance(word, Beside) else (scope, owner)), facts)    # what stands beside sees what the Timeline sees


def or_a_source(before):
    """The scanner of texture or audio: of a Timeline, else as before."""
    def scan_either(node, scope, owner, facts):
        name, part = named_in(node)
        if not (part or timeline_named(name, facts.top)) or stands_for_a_value(Atom(name, node.line, node.items[1].path), scope, owner, facts):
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
    beside = {x.text: (fn_type([DURATION], sig.result), None) for x in node.items if isinstance(x, Beside)}    # the fns of its Clips (LINE-40)
    return call_with(replace(sig, named={**sig.named, **beside}), Seq(node.open, node.items[:1] + node.items[2:], node.line, node.path), t)


def known_now(typ, t):
    """The type of a track, which is fixed before anything reads it (track_type); any type where a finding left it open."""
    whole = substituted(seen(typ, t), {})
    return ANY if open_vars(whole) else whole


def track_typed(result, before=None):
    """The typer of a form that reads a track: result(node, typing) is the type of what it gives."""
    def type_track(node, t):
        if not reads_a_timeline(node, t.facts):
            return before(node, t)
        gives = known_now(result(node, t), t) if named_part(node, t.facts) else ANY
        track = tracks_named(node, t.facts)[0] if node.items[0].text == 'track' and named_part(node, t.facts) else None
        clips = pieces_in(track, 'Clip') if track is not None and not pieces_in(track, 'Key') else []      # LINE-43
        hole = track is not None and not pieces_in(track, 'Key') and not clips and any(map(is_blank, track.items[2:]))    # it may become a Clip
        if len(node.items) != 2:                          # LINE-10
            rest_typed(Signature(node.items[0].text, [DURATION], {':else': (gives, node if hole else None)} if clips or hole else {}, gives, {}), node, t)
        if any(clip.time(word) for clip in clips for word in (':fade-in', ':fade-out')):
            lerped(gives, node, t)                        # LINE-50
            mixed_over_texels(node, [fn_parts(fn)[1][-1] for n, fn in fns_in(track) if fn_parts(fn)] + list(as_the_text(node)[4:]), gives, t)
        return gives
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
    """(its place in the track, the name of its source, None for a fn, the time in the source, the shares of its blends) for
    each clip that holds at k."""
    out = []
    for n, clip in enumerate(clips):
        begins, ends = at(clip), clip_end(clips, n)
        if begins <= k and (ends is None or k < ends):
            left = [(clip.time(':fade-in'), k - begins), (clip.time(':fade-out'), None if ends is None else ends - k)]
            out.append((n, getattr(clip.args[0], 'text', None), k - begins + (clip.time(':from') or 0),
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

## Clips, die rechnen

An der Stelle der Quelle darf ein `fn` stehen ([[LINE-40]]). Er liest dort, wo die Spur gelesen wird ([[LINE-41]]); darum schreibt der Leser den `fn` jedes solchen `Clip` hinter jede Form, die seine Spur liest, wie einen Delegate, den sie aufruft. Kein Text zeigt ihn dort. Geprüft wird er auch in der `Timeline`, damit einer, den nichts liest, nicht ungeprüft bleibt; ein Befund, den so jede Stelle einmal gibt, zählt, wie oft ihn der Text ohne diese Stellen gibt (`said_once`).

```python
def fns_beside(trees):
    """The program with the fn of each Clip of a Track behind each form that reads it, also in a fn that stands there; a Track
    that a fn of its own reads comes once (LINE-44)."""
    if not any(fns_in(track) for tree in trees if is_form(tree, 'Timeline') for track in named_parts(tree, 'Track')):
        return trees
    facts = scanned(trees)
    readers = {node.path: tracks_named(node, facts)[:1] for node in facts.notes.get('timeline-reads', [])
               if node.items[0].text in READS_TRACK and len(node.items) > 2 and not any(isinstance(x, Beside) for x in node.items)}

    def over(node, inside):
        if isinstance(node, Atom):
            return node
        items = tuple(over(item, inside) for item in node.items)
        for track in readers.get(node.path, []):
            if track.path not in inside:
                items += tuple(x for n, fn in fns_in(track)
                               for x in (Beside(f':fn im Clip {n}', node.line, node.path, f'clip:{n}'), over(fn, inside | {track.path})))
        return Seq(node.open, items, node.line, node.path)
    return written_anew(trees, [over(tree, frozenset()) for tree in trees])


def in_a_clip(node, facts):
    """Does this stand in the fn of a Clip, as the Timeline holds it? It computes where the Track is read (LINE-41)."""
    return any(lies_in(node.path, fn.path) for tree in facts.notes.get('timelines', []) if lies_in(node.path, tree.path)
               for track in named_parts(tree, 'Track') for n, fn in fns_in(track))


WHOLE.append(fns_beside)
DELEGATES.append(lambda facts: [fn for tree in facts.notes.get('timelines', []) for track in named_parts(tree, 'Track') for n, fn in fns_in(track)])    # PURE-13
READ_ELSEWHERE.append(in_a_clip)
ONCE.extend(READS_TRACK)
TRACKS.extend(READS_TRACK)                                # LINE-55


def without_beside(node):
    """The tree as the text has it."""
    return node if isinstance(node, Atom) else Seq(node.open, tuple(map(without_beside, as_the_text(node))), node.line, node.path)


def lines_of(node):
    """The lines on which something of a tree stands."""
    return {node.line}.union(*map(lines_of, getattr(node, 'items', ())))


def said_once(trees, findings, says):
    """What is wrong in the fn of a Clip counts where it stands, and not again behind each form that reads its Track, nor
    for a fn around such a form (per_place)."""
    lines = set().union(*(lines_of(fn) for tree in trees if is_form(tree, 'Timeline') for track in named_parts(tree, 'Track') for n, fn in fns_in(track)))
    if not any(f.line in lines for f in findings):
        return findings
    kind = lambda f: (f.code, f.line, f.text.split('; Stelle ')[0])
    there, seen, out = says(tuple(map(without_beside, trees))), set(), []
    for f in findings:
        if f.line not in lines:
            out.append(f)
        elif kind(f) not in seen:
            out += [g for g in there if kind(g) == kind(f)] or [f]
            seen.add(kind(f))
    return out


COUNTED.append(said_once)


def fn_beside(node, n, env, run):
    """The function of the n-th Clip of the Track that a form reads: it sees what the Timeline sees."""
    fn = next(x for word, x in zip(node.items, node.items[1:]) if isinstance(word, Beside) and word.step == f'clip:{n}')
    return evaluate(fn, defined_env(env.values[PROGRAM]), run)


def from_a_clip(node, n, t, env, run):
    """What the fn of the n-th Clip gives at the time t of its source (LINE-40)."""
    return call(fn_beside(node, n, env, run), [Duration(t)], run, node)


def laid_in_turn(layers, below, node, env, run):
    """What clips give that hold at one place, below where none does: the last one (LINE-44), and where it blends, that and
    what there would be without it (LINE-48). layers: (the shares of its blends, a function that gives its value)."""
    if not layers:
        return below
    *before, (shares, gives) = layers
    value = gives()
    if not shares:
        return value
    return mixed([laid_in_turn(before, below, node, env, run), value, blended(1.0, shares)],
                 lambda typ, values: interpolated(typ, *values, node, env, run), node, env, run, node.items[0].text)
```

Liest ein `Clip` die Spur eines anderen, steht dessen `fn` auch in ihm. Ein Zustand darin gehört trotzdem nur zu dem `fn`, in dem er im Text steht, und der Befund steht einmal dort:

```fuga finding=E-REIN-01@1,E-REIN-03@1
(Timeline b (Track l (Clip (fn [t] (let [x (+ 1.0 (prev x 0.0))] x)) 0:01)))
(Timeline a (Track l (Clip (fn [t] (track b.l (seconds 1.5) :else 1.0)) 0:01)))
(track a.l (seconds 1.5) :else 1.0)
```

Steht er im Text schon in zwei `fn`, bekommt jeder seinen ([[PURE-09]]):

```fuga finding=E-REIN-01@1,E-REIN-01@1,E-REIN-03@1
(Timeline a (Track l (Clip (fn [t] (let [g (fn [] (let [x (+ 1.0 (prev x 0.0))] x))] (g))) 0:01)))
(track a.l (seconds 1.5) :else 1.0)
```

Heißen zwei Zeitleisten oder zwei ihrer Spuren gleich, hat der Name seinen Befund, und wer ihn liest, keinen zweiten:

```fuga finding=E-NAME-02@2
(Timeline a (Track l (Clip (fn [t] 1.0) 0:00)))
(Timeline a (Track l (Clip (fn [t] 1.0) 0:00)))
(track a.l (seconds 1.5) :else 1.0)
```

```fuga finding=E-NAME-02@3
(Timeline a
  (Track l (Clip (fn [t] 1.0) 0:00))
  (Track l (Clip (fn [t] 1.0) 0:00)))
(track a.l (seconds 1.5) :else 1.0)
```

Ein `fn`, der keiner ist, hat seinen Befund auch dort, wo ein Bild die Spur liest:

```fuga finding=E-FORM-03@1
(Timeline a (Track l (Clip (fn [(x)] 1.0) 0:00)))
(generate (pixels 2 2) (fn [p] (track a.l (seconds 1.5) :else 1.0)))
```

![[LINE-40]]

![[LINE-41]]

![[LINE-42]]

![[LINE-43]]

![[LINE-44]]

![[LINE-45]]

![[LINE-46]]

![[LINE-47]]

![[LINE-48]]

![[LINE-49]]

![[LINE-50]]

![[LINE-51]]

![[LINE-52]]

![[LINE-53]]

![[LINE-54]]

![[LINE-55]]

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
    runs: bool = None     # eval_playhead says these two at the end of a tick
    leave: bool = None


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
        if at < ends <= end:
            if not (leaves and begins <= at):
                return Head(begins + (end - begins) % (ends - begins), False)
            at, leaves = ends, False                      # out at its end (LINE-24)
    return head_at(end, loops, leaves and around(end, loops) == around(at, loops))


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

## Die Partitur

Eine Partitur ist ein Wert aus Clips. Ein Programm schreibt sie mit (`record`), spielt sie (`play`, `score-at`) und ändert sie (`edit`); halten muss sie ein `prev` oder ein `Stored`, das im Programm steht, denn keine dieser Formen hat Zustand. Wie `Anim` ist `Score` ein Typ der Bibliothek mit einem Typ darin, wie `Quat` ist `Clip` ein Record der Bibliothek, und wie `Result` ist `Edit` ein Enum.

Ein Abend, der sich mitschreibt. Ab Tick 3 läuft die Welle, und die Hand legt in Tick 4 für zwei Ticks eine Pause darüber, ohne die Mitschrift zu ändern. Gezeigt sind, was zu sehen ist, und wie viele Clips die Mitschrift hat:

```fuga clean value=[0.25|1.0],[0.25|1.0],[0.25|1.0],[1.0|2.0],[0.0|2.0],[0.0|2.0],[0.25|2.0]
(defenum Look (Ruhe) (Welle (tempo Float)) (Pause))
(defop spiel [(l Look) (t Duration)] -> Float
  (match l ((Ruhe) 0.25) ((Welle tempo) (/ 1.0 (+ 1.0 (* tempo (seconds t))))) ((Pause) 0.0)))
(let [n    (+ (prev n -1) 1)
      k    (seconds n)
      look (if (< n 3) (Ruhe) (Welle 1.0))
      log  (record (prev log (score Look)) k look)
      hand (edit (prev hand (score Look))
             (if (= n 4) [(Insert (clip (Pause) k :until (Some (+ k (seconds 2)))))] (list (Edit Look))))]
  [(play hand k spiel :else (play log k spiel :else 0.0)) (float (count (clips log)))])
```

Beide überstehen einen Swap wie jede Zelle, und ein `Stored` trägt eine Partitur über einen Neustart ([[65-stored]]):

```fuga clean value=1,1,2,2,2,2
(Stored band :type (Score Int) :else (score Int))
(let [n (+ (prev n -1) 1)
      log (record (stored band) (seconds n) (if (< n 2) 1 2))]
  (Save band log)
  (count (clips log)))
;; === restart 4
```

Das Modell hält die Clips in der Folge, in der `clips` sie gibt ([[SCORE-08]]), dazu die nächste freie Nummer ([[SCORE-34]]) und den Stand ([[SCORE-17]]). Alles drei zeigt es: `score[…]`, die Nummer hinter `+` und den Stand hinter `@`, wo es einen gibt.

```python
SCORE, CLIP, EDIT = 'Score', 'Clip', 'Edit'


@dataclass(frozen=True)
class Score:
    """A score: its clips in their order, the next free number, and how far record has written, in units; None for nowhere."""
    clips: tuple
    free: int
    reach: object = None

    def __str__(self):
        return f'score{Items(self.clips)}+{self.free}' + ('' if self.reach is None else f'@{self.reach}')


def fields_of_clip(what):
    """The fields of a (Clip what) with their types (SCORE-03)."""
    return {'nr': INT, 'what': what, 'at': DURATION, 'until': Con(OPTION, (DURATION,)), 'from': DURATION, 'fade-in': DURATION, 'fade-out': DURATION}


def field_of_clip(clip, name):
    return dict(clip.fields)[name]


def with_fields(clip, **new):
    return replace(clip, fields=tuple((name, new.get(name, value)) for name, value in clip.fields))


def in_their_order(clips, free, reach):
    """The score of these clips (SCORE-08)."""
    return Score(tuple(sorted(clips, key=lambda c: (field_of_clip(c, 'at').units, field_of_clip(c, 'nr')))), free, reach)


def end_of_clip(clip):
    """Where a clip of a score ends, in units; None for an open one (SCORE-10)."""
    until = field_of_clip(clip, 'until')
    return until.payload[0].units if until.name == 'Some' else None


def clips_holding(score, k):
    """The clips of a score that hold at k, the latest at the end (SCORE-09, SCORE-10)."""
    return [c for c in score.clips if field_of_clip(c, 'at').units <= k and (end_of_clip(c) is None or k < end_of_clip(c))]


def time_in(clip, k):
    """The time of a clip at k (SCORE-12)."""
    return k - field_of_clip(clip, 'at').units + field_of_clip(clip, 'from').units


OF_THE_SCORE = {}         # name of the score -> its Signature


def score_signature(name, positional, named, result, where=()):
    """The signature of a name of the score: a what a clip holds, t what play gives."""
    sig = OF_THE_SCORE[name] = Signature(name, positional, named, result, {'a': Con('a'), 't': Con('t')}, list(where))
    library_calls(name)
    TYPERS[name] = lambda node, t: call_with(sig, node, t, pure=True)


def score_values(node, env, run):
    """The arguments of a call of a name of the score, and what stands behind its words. As many as it has positional
    parameters come first, and there a keyword is a value (DEFOP-25)."""
    n, args = len(OF_THE_SCORE[node.items[0].text].positional), node.items[1:]
    return [evaluate(a, env, run) for a in args[:n]], {word.text: evaluate(x, env, run) for word, x in zip(args[n::2], args[n + 1::2])}


SCORE_A, CLIP_A, CARRIED = Con(SCORE, (Con('a'),)), Con(CLIP, (Con('a'),)), Con('a')
WITH_ONE_TYPE.extend([SCORE, CLIP, EDIT])
LIBRARY_RECORDS[CLIP] = fields_of_clip
POOL_PARTS.append(lambda typ, t: {CLIP: typ.args, EDIT: (Con(CLIP, typ.args),)}.get(typ.name))      # a pool of them waits until it is known what they carry (COLL-73)
```

### Was sie ist

![[SCORE-01]]

![[SCORE-02]]

![[SCORE-03]]

![[SCORE-04]]

![[SCORE-05]]

![[SCORE-06]]

![[SCORE-07]]

### Lesen

![[SCORE-08]]

![[SCORE-09]]

![[SCORE-10]]

![[SCORE-11]]

### Spielen

![[SCORE-12]]

![[SCORE-13]]

![[SCORE-14]]

![[SCORE-15]]

![[SCORE-16]]

### Mitschreiben

![[SCORE-17]]

![[SCORE-18]]

![[SCORE-19]]

![[SCORE-20]]

![[SCORE-21]]

![[SCORE-22]]

![[SCORE-23]]

![[SCORE-24]]

![[SCORE-25]]

![[SCORE-26]]

![[SCORE-27]]

### Bearbeiten

![[SCORE-28]]

![[SCORE-29]]

![[SCORE-30]]

![[SCORE-31]]

![[SCORE-32]]

![[SCORE-33]]

![[SCORE-34]]

![[SCORE-35]]

### Vergleichen, GPU, Kosten, Zahlen und Module

![[SCORE-36]]

![[SCORE-37]]

![[SCORE-38]]

![[SCORE-39]]

![[SCORE-41]]

![[SCORE-40]]

## Module

![[LINE-32]]

## Muster für die kleinen Programme

Wie in [[94-states]] stehen ein Kopf, der läuft oder steht, und einer in einem Kreis in jedem anderen Muster, dazu eine Spur, die rechnet und eine Lücke hat, und eine Mitschrift:

```small top 4
(Timeline t (Track a (Key 0:00 0) (Key 0:00.03 1)) (Track b (Clip (fn [x] 1) 0:00.03)) (Loop 0:00 0:00.05) (Marker m 0:00.03))
(track t.a (playhead t :run {}))
(track t.a (playhead t :leave {}))
(passed? t.m (playhead t :run {}))
(track t.b (playhead t) :else {})
(count (clips (let [s (record (prev s (score Int)) (playhead t) {})] s)))
```
