---
type: chapter
title: "Cues, Presets und das Pult"
status: draft
date: 2026-12-25
needs:
  - "[[61-ports]]"
  - "[[63-transitions]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[72-sources]]"
  - "[[86-devices]]"
  - "[[95-timeline]]"
---
# Cues, Presets und das Pult

Auf der Bühne drückt jemand die Leertaste, und in acht Sekunden wird aus dem ruhigen Wald ein Sturm. Was dabei wohin geht, schreibt die Show als Daten: ein Preset je Look, eine Liste von Cues, die Looks aufrufen, und Belegungen, die Tasten und Regler am Pult damit verbinden. Das Kapitel bringt die Regeln des Pakets „Cues“ ([[ADR-0170]]).

Alles ruht auf einem Bild: Ein Cue ist eine Hand an den Fadern. Jedes Control hat einen Fader ([[SRC-16]]), und es gilt, wer ihn zuletzt bewegt hat, ein Mensch oder ein Cue ([[CUE-23]]). Das Programm merkt davon nichts als den Wert des Controls. Hier kommt der Sturm in einer Zehntelsekunde:

```fuga clean value=0.0,0.0,0.06666667014360428,0.20000000298023224,0.3333333432674408,0.46666666865348816,0.6000000238418579,0.7333333492279053,0.800000011920929
(Control wobble :default 0.0 :range [0 1])
(Presets Looks
  (Preset ruhe  {wobble 0.0})
  (Preset sturm {wobble 0.8}))
(Cues Main
  (Cue 1 "Einlass" :recall ruhe)
  (Cue 2 "Sturm"   :recall sturm :fade 0.1))
(Bindings Desk
  (Bind (midi-cc 1)  wobble)
  (Bind (key :space) (Go Main)))
(control wobble)
;; @ 0 Desk (key :space)
;; @ 2 Desk (key :space)
```

## Presets und Cues schreiben

| Deklaration | Einträge |
| --- | --- |
| `(Presets name …)` | `(Preset p {c v …})` |
| `(Cues l :update-fade t …)` | `(Cue k "titel" angaben…)` mit `:recall p`, `:set {c v …}`, `:fade t`, `:do [a …]` und `:then [a …]`; Titel, jede Angabe und `:update-fade t` dürfen fehlen |
| `(Bindings name …)` | `(Bind (midi-cc n) c)` und `(Bind (key :t) a)` |

Eine Aktion `a` hinter `:do` und `:then` ist `(Send i p v)` oder `(Send g v)`, hinter einer Taste auch `(Go l)`, `(Go l :cue k)`, `(Panic)` oder der Name eines Triggers. Einen Eintrag, der anders dasteht, kennt das Modell nicht (Kasten `library` in [[20-expressions]]), etwa `:start` an einem Cue, `:as` an einer Bindung oder dasselbe Control zweimal in einem Preset; die Einträge daneben liest es. Diese Wörter gehören der Show: Ein Enum-Fall `(Go)` oder ein Operator `key` des Programms stört nicht (Z4 in [[ADR-0170]]).

```python
def lists_of(trees, head):
    """The declarations of one of these heads that have a name."""
    return [t for t in trees if is_form(t, head) and len(t.items) > 1 and is_name(t.items[1])]


def braces(node):
    """The pairs of {c v …}, the name of a control and its value; None where it is written otherwise."""
    if not isinstance(node, Seq) or node.open != '{' or len(node.items) % 2:
        return None
    pairs = tuple(zip(node.items[::2], node.items[1::2]))
    return pairs if all(is_name(c) for c, v in pairs) and twice(pairs) is None else None


def preset_of(node):
    """(its name, its pairs) of (Preset p {c v …}); None where it is written otherwise."""
    if not is_form(node, 'Preset') or len(node.items) != 3 or not is_name(node.items[1]) or braces(node.items[2]) is None:
        return None
    return node.items[1], braces(node.items[2])


def names_a_cue(node):
    return is_name(node) or is_number(node)


def go_of(node):
    """(the list, the cue or None) of (Go l) and (Go l :cue k); None where it is written otherwise."""
    words = node.items[1:] if is_form(node, 'Go') else ()
    if len(words) not in (1, 3) or not is_name(words[0]) or len(words) == 3 and (text_of(words[1]) != ':cue' or not names_a_cue(words[2])):
        return None
    return words[0], words[2] if len(words) == 3 else None


def send_of(node):
    """(the island or the device, the input or None, the value) of (Send i p v) and (Send g v); None where it is written
    otherwise."""
    if not is_form(node, 'Send') or len(node.items) not in (3, 4) or not all(is_name(n) for n in node.items[1:-1]):
        return None
    return node.items[1], node.items[2] if len(node.items) == 4 else None, node.items[-1]


def is_panic(node):
    return is_form(node, 'Panic') and len(node.items) == 1


def is_action(node):
    return go_of(node) is not None or send_of(node) is not None or is_panic(node)


def sends_of(node):
    """Does a vector of Send stand here?"""
    return isinstance(node, Seq) and node.open == '[' and all(send_of(a) is not None for a in node.items)


SAID = {':recall': is_name, ':set': braces, ':fade': lambda node: True, ':do': sends_of, ':then': sends_of}     # a word of a cue -> does this stand behind it as it must


@dataclass(frozen=True)
class Cue:
    node: object
    said: dict            # a word of SAID -> what stands behind it

    @property
    def key(self):
        return text_of(self.node.items[1])


def cue_of(node):
    """The Cue that (Cue k "titel" angaben…) writes (CUE-02, CUE-03); None where it is written otherwise."""
    if not is_form(node, 'Cue') or len(node.items) < 2 or not names_a_cue(node.items[1]):
        return None
    rest = node.items[3 if len(node.items) > 2 and is_string(node.items[2]) else 2:]
    said = {word.text: x for word, x in zip(rest[::2], rest[1::2]) if is_keyword(word) and SAID.get(word.text, lambda x: None)(x) not in (None, False)}
    return Cue(node, said) if 2 * len(said) == len(rest) else None


def update_fade(tree):
    """What stands behind :update-fade; None where it is left out."""
    return tree.items[3] if len(tree.items) > 3 and text_of(tree.items[2]) == ':update-fade' else None


def written_cues(tree):
    """What stands where the cues of a list stand."""
    return tree.items[2 if update_fade(tree) is None else 4:]


def cues_of(tree):
    return [cue for cue in map(cue_of, written_cues(tree)) if cue is not None]


def source_of(node):
    """('midi-cc', n) or ('key', ':t'), what a Bind listens to; None where it is written otherwise."""
    if is_form(node, 'midi-cc') and len(node.items) == 2 and of_digits(text_of(node.items[1])) and int(node.items[1].text) < 128:
        return 'midi-cc', int(node.items[1].text)
    return ('key', node.items[1].text) if is_form(node, 'key') and len(node.items) == 2 and is_keyword(node.items[1]) else None


def bind_of(node):
    """(its source, what stands behind it) of (Bind q a); None where it is written otherwise, or names an action that
    the model does not know."""
    if not is_form(node, 'Bind') or len(node.items) != 3 or source_of(node.items[1]) is None:
        return None
    source, does = source_of(node.items[1]), node.items[2]
    unknown = is_blank(does) or source[0] == 'key' and is_declaration(does) and not is_action(does)
    return None if unknown else (source, does)


ENTRY_OF = {'Presets': preset_of, 'Cues': cue_of, 'Bindings': bind_of}


def entries_in(tree):
    """Where the entries of one of these declarations stand."""
    return written_cues(tree) if tree.items[0].text == 'Cues' else tree.items[2:]


def presets_in(trees):
    """(the Preset, its name, its pairs) for each Preset of a program, in the order of the text."""
    return [(p, *preset_of(p)) for tree in lists_of(trees, 'Presets') for p in tree.items[2:] if preset_of(p) is not None]


def all_cues(trees):
    return [cue for tree in lists_of(trees, 'Cues') for cue in cues_of(tree)]


def binds_in(trees):
    """(the Bind, its source, what stands behind it) for each Bind of a program."""
    return [(b, *bind_of(b)) for tree in lists_of(trees, 'Bindings') for b in tree.items[2:] if bind_of(b) is not None]


def actions_in(trees):
    """Each action of a program."""
    behind = [a for cue in all_cues(trees) for word in (':do', ':then') if word in cue.said for a in cue.said[word].items]
    return behind + [does for bind, source, does in binds_in(trees) if is_action(does)]


def pairs_in(trees):
    """(the name of a control, its value) for each value that a Preset or a :set writes."""
    return [pair for p, name, pairs in presets_in(trees) for pair in pairs] + [
        pair for cue in all_cues(trees) if ':set' in cue.said for pair in braces(cue.said[':set'])]


def fades_in(trees):
    """What stands behind each :fade and :update-fade."""
    return [cue.said[':fade'] for cue in all_cues(trees) if ':fade' in cue.said] + [
        x for x in map(update_fade, lists_of(trees, 'Cues')) if x is not None]


def by_the_host(trees):
    """The expressions in these declarations (CUE-12)."""
    return [v for c, v in pairs_in(trees)] + fades_in(trees) + [send_of(a)[2] for a in actions_in(trees) if send_of(a) is not None]


def scan_desk(node, scope, owner, facts):
    """Presets, Cues or Bindings: scans the expressions in it; an entry that is written otherwise it does not read."""
    if len(node.path) != 1 or not lists_of([node], node.items[0].text):
        leave_open(facts, 'library', f'{text_of(node)} in Zeile {node.line}')
        return
    facts.note('desk', node)
    for entry in entries_in(node):
        if ENTRY_OF[node.items[0].text](entry) is None:
            unread(entry, scope, facts, 'library', f'{text_of(entry)} in Zeile {entry.line}')
    for x in by_the_host([node]):
        scan(x, scope, owner, facts)


for head in ENTRY_OF:
    SCANNERS[head] = scan_desk
    NO_PAIRS.append(head)
```

Jeder Eintrag für sich, ob das Modell ihn liest:

```pycon
>>> def reads(head, *entries):
...     return [ENTRY_OF[head](read(entry)[0]) is not None for entry in entries]
>>> reads('Presets', '(Preset a {})', '(Preset a {w 0.1})', '(Preset a {w 0.1 w 0.2})', '(Preset a {w})')
[True, True, False, False]
>>> reads('Cues', '(Cue 1)', '(Cue 1 "Einlass")', '(Cue sturm :fade 1.0)', '(Cue)', '(Step 1)', '(Cue 1 :fade)')
[True, True, True, False, False, False]
>>> reads('Cues', '(Cue 1 :do [])', '(Cue 1 :do [(Send a b 1)])', '(Cue 1 :do (Send a b 1))', '(Cue 1 :do [(Send 5 b 1)])', '(Cue 1 :do [(Send a 5 1)])')
[True, True, False, False, False]
>>> reads('Bindings', '(Bind (midi-cc 127) w)', '(Bind (midi-cc 128) w)', '(Bind (key :a) neu)', '(Bind key neu)')
[True, False, True, False]
>>> reads('Bindings', '(Bind (key :a) (Go M))', '(Bind (key :a) (Go M :cue 1))', '(Bind (key :a) (Go M :on 1))', '(Bind (key :a) (Go M :cue [1]))')
[True, True, False, False]
```

Die Namen darin löst das Modul auf wie im Code ([[MOD-14]]): Wer in einem Modul `(Send welt …)` schreibt, braucht `use`, und ebenso, wer ein Control, eine Cue-Liste oder einen Trigger eines anderen Moduls nennt. Wie ein Preset und ein Cue heißen, wissen nur die Presets und die Cues selbst.

Hier heißen ein Preset, ein Cue und ein Eingang wie ein Operator des Moduls, und zwei Fälle eines Enums wie `Go` und `Send`:

```fuga clean value=[0.0|0.0],[0.0|0.0],[0.25|3.0],[0.25|3.0]
(module haupt)
(use pult)
[(control w) (float (port welt n))]
;; @ 2 Desk (key :space)
;; ---
(module pult)
(defop ruhe [] -> Float 0.25)
(defop einlass [] -> Int 3)
(defop cmd [] -> Int 4)
(defenum Signal (Go) (Send))
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset ruhe {w (ruhe)}))
(Cues M (Cue einlass :recall ruhe :do [(Send welt cmd (cmd)) (Send welt zahl (einlass))]))
(Bindings Desk (Bind (key :space) (Go M :cue einlass)))
(defisland welt :tick 120 :in [(cmd (Events Int)) (zahl (Events Int))] :out [(n Int :init 0)]
  (let [n (+ (prev n 0) (fold 0 zahl (fn [a b] (+ a b))))] (send n -> n)))
```

Auch `Preset`, `Cue` und `Bind` bleiben die Wörter der Show, wo ein Typ oder ein Fall des Moduls so heißt:

```fuga clean value=0.0,0.0,1.0,1.0
(module haupt)
(use pult)
(control w)
;; @ 2 Desk (key :space)
;; ---
(module pult)
(defrecord Preset (nummer Int))
(defenum Art (Cue) (Bind))
(Control w :default 0.0 :range [0 1])
(Presets Looks (Preset hell {w 1.0}))
(Cues M (Cue 1 :recall hell))
(Bindings Desk (Bind (key :space) (Go M)))
```

```python
def places_of(tree, nodes):
    """The places in a tree where these nodes of it stand."""
    wanted, found, todo = {id(n) for n in nodes}, set(), [((), tree)]
    while todo:
        place, node = todo.pop()
        if id(node) in wanted:
            found.add(place)
        todo += [(place + (i,), item) for i, item in enumerate(getattr(node, 'items', ()))]
    return found


def desk_words(tree):
    """The places of the words of the show in Presets, Cues and Bindings, and of those that name a control, a trigger, a
    list of cues, an island or a device (OWN_WORDS in 70-modules)."""
    if not lists_of([tree], tree.items[0].text):
        return set(), set()
    own, named = [], [c for c, v in pairs_in([tree])]
    for entry in entries_in(tree):
        own += entry.items[:2] if isinstance(entry, Seq) else []                      # Preset and its name, Cue and its key, Bind and its source
    own += [cue.said[':recall'] for cue in all_cues([tree]) if ':recall' in cue.said]
    for action in actions_in([tree]):
        target, word, *value = send_of(action) or go_of(action) or (None, None)     # word: the input of the island, the key of the cue
        own += [action.items[0], word]
        named.append(target)
    named += [does for bind, source, does in binds_in([tree]) if is_name(does)]
    return places_of(tree, own), places_of(tree, named)


for head in ENTRY_OF:
    OWN_WORDS[head] = desk_words


def from_elsewhere(node, facts):
    """May this name come from a module that is not in the program (MOD-52)?"""
    return facts.modules is not None and any(node.path[:1] in m.places for m in facts.modules.outside)


def later_ones(entries):
    """Those of these pairs (node, what it is called) whose name stood there before."""
    return [(node, name) for k, (node, name) in enumerate(entries) if name in [n for _, n in entries[:k]]]


def control_there(name, facts):
    """Does the program declare this Control?"""
    return any(n.items[1].text == name for n in facts.notes.get('controls', []))


def desk_kept(facts):
    """What stays as it was where a value in these declarations lacks: the control it would move, the port a Send would
    reach (CUE-62, CUE-64; the hint of FAIL-37)."""
    sends = [send_of(a) for a in actions_in(facts.top) if send_of(a) is not None]
    return [Stays(value.path, f'der Port {c.text}', 'effect') for c, value in pairs_in(facts.top)] + [
        Stays(value.path, f'die Wirkung an {text_of(port or target)}', 'effect') for target, port, value in sends]


STAYS.append(desk_kept)
```

![[CUE-01]]

![[CUE-02]]

![[CUE-03]]

![[CUE-04]]

![[CUE-05]]

![[CUE-06]]

![[CUE-07]]

![[CUE-08]]

![[CUE-09]]

![[CUE-10]]

![[CUE-11]]

![[CUE-12]]

![[CUE-13]]

## Go

Was `show` sich von den Cue-Listen, den Blenden und Panic merkt, steht in `Desk`; ein Programm mit Cues, mit Belegungen oder mit einem Drehbuch, das ein `Go` oder ein `Panic` schreibt, hat einen. In jedem Tick von `show` geht erst jede laufende Blende weiter; dann gilt der Reihe nach, was in diesem Tick ankommt ([[CUE-58]]), und dann, was hinter `:then` dran ist. Was ein Cue bewegt, schreibt das Modell als Bewegung des Faders in diesem Tick; aus dem Fader rechnet `show` wie bei einer Hand, was es sendet ([[SRC-11]], [[SRC-14]]).

```python
@dataclass
class Stand:
    """What a list has set at its active cue: the cue, those that followed it, and for each control (the cue its value
    comes from, the value) (CUE-20)."""
    cue: object = None
    after: tuple = ()
    values: dict = field(default_factory=dict)


@dataclass
class Blend:
    """A fader on its way: from where, to where, since which tick of show, in how many seconds. For an enum, from where
    says the weights of the cases."""
    start: object
    goal: object
    since: int
    lasts: float


@dataclass
class Waits:
    """What stands behind the :then of a cue, and when its time is over."""
    actions: tuple
    since: int
    lasts: float


@dataclass
class Desk:
    stands: dict = field(default_factory=dict)      # list of cues -> its Stand, the list that had a Go last at the end
    blends: dict = field(default_factory=dict)      # control -> its Blend
    weights: dict = field(default_factory=dict)     # control with an enum that a cue has moved -> {case: (value, weight)}
    waiting: dict = field(default_factory=dict)     # list of cues -> its Waits
    panics: list = field(default_factory=list)      # the times at which Panic went on, off, on …


def begin_desk(islands, text):
    if lists_of(islands.trees, 'Cues') or lists_of(islands.trees, 'Bindings') or any(line.kind in ON_A_LINE for line in islands.script):
        islands.desk = Desk()


BEGUN.append(begin_desk)


def desk_sends(islands, k):
    """What show sends in tick k beside the values of its controls: the weights of the enums on their way, then what the
    script and the cues let it send (CUE-59)."""
    if islands.desk is None:
        return lines_sent(islands, k)
    blends_on(islands, k)
    stands_anew(islands, k)
    sent = [s for line in lines_for(islands, k) for s in ON_A_LINE.get(line.kind, by_a_line)(islands, line, k)]
    return weights_sent(islands) + sent + sent_after(islands, k)


LINES_SENT[0] = desk_sends


def by_a_line(islands, line, k):
    """A line that no word of the show begins: a hand at a fader, or what show sends."""
    if line.kind == 'control':
        by_hand(islands, line.word, k, line.value)
    return line_sent(line)


def seconds_since(k, since):
    """The time between two ticks of show in seconds."""
    return seconds(SHOW.time(k - since))


def host_value(islands, node, k):
    """The value of an expression in these declarations, which the host computes outside of any tick (CUE-12); a NoValue
    where it fails."""
    return tried(once, islands, node, turn_of(islands, 'show', k, ()))


def finite_or_none(islands, node, k):
    """What moves a fader, or the seconds of a fade: None where it has no value or one that is not finite (CUE-62, CUE-63)."""
    value = host_value(islands, node, k)
    return None if isinstance(value, NoValue) or not GUARD['finite'](value) else value


def list_named(islands, name):
    return next((t for t in lists_of(islands.trees, 'Cues') if t.items[1].text == name), None)


def declared_control(islands, name):
    return next((c for c in islands.controls if c.items[1].text == name), None)


def go_to(islands, name, key, k):
    """A Go to the cue of this key, or without one to the next (CUE-15 to CUE-17): moves the faders (CUE-21, CUE-22),
    and gives what the cue sends at once (CUE-34)."""
    desk, tree = islands.desk, list_named(islands, name)
    cue = next_cue(tree, desk.stands.get(name, Stand()), key)
    if cue is None:
        return []
    desk.waiting.pop(name, None)                          # CUE-36
    before = desk.stands.pop(name, Stand())
    desk.stands[name] = stand_at(islands, tree, cue, k)
    lasts = finite_or_none(islands, cue.said[':fade'], k) if ':fade' in cue.said else None
    for control, value in moved_by(islands, name, before, k).items():
        bring(islands, control, k, value, lasts or 0.0)
    desk.waiting[name] = Waits(behind_word(cue, ':then'), k, lasts or 0.0)
    return [s for action in behind_word(cue, ':do') for s in do_action(islands, action, k)]


def behind_word(cue, word):
    """The actions behind :do or :then; none where the cue does not have it or is not there."""
    return cue.said[word].items if cue is not None and word in cue.said else ()


def do_action(islands, action, k):
    """What show sends by an action (CUE-33); a Go and a Panic do what they do."""
    if is_panic(action):
        return panic(islands, k)
    if go_of(action):
        name, key = go_of(action)
        return go_to(islands, name.text, key and text_of(key), k)
    target, port, written = send_of(action)
    value = host_value(islands, written, k)
    if isinstance(value, NoValue):                        # CUE-64
        return []
    if port is not None:
        return [((target.text, port.text), value)]
    gave(islands, 'show', k, [(Shown(target.text), value, action.line)])
    return []
```

![[CUE-14]]

![[CUE-15]]

![[CUE-16]]

![[CUE-17]]

![[CUE-18]]

![[CUE-19]]

![[CUE-20]]

![[CUE-21]]

![[CUE-22]]

![[CUE-23]]

![[NR-238]]

![[CUE-62]]

![[CUE-63]]

![[CUE-64]]

![[CUE-65]]

## Blenden

Ein Fader auf dem Weg steht in `blends`. Bevor in einem Tick etwas ankommt, rückt `blends_on` jeden weiter; so beginnt, was dann kommt, dort, wo der Fader in diesem Tick steht ([[CUE-32]]). Ein Enum springt am Fader, und seine Gewichte stehen in `weights`: `show` sendet sie neben den Controls, und `xfade` liest sie wie eine Nachricht.

```python
WEIGHTS = ':weights'      # the port of show for the weights of a control: (control, WEIGHTS), which no program reads by name


def fader_stands(islands, name, k):
    """Where the fader of a control stands in tick k, on the bound where it is beyond one (SRC-11); None where it has no
    value yet."""
    declared, turn = declared_control(islands, name), turn_of(islands, 'show', k, ())
    default, bounds = (option(read_parts(declared, 1)[1], word) for word in (':default', ':range'))
    f = fader_of(islands, name, k, None if default is None else tried(lambda: as_start(once(islands, default, turn))))
    if f is None or isinstance(f, NoValue) or bounds is None:
        return None if isinstance(f, NoValue) else f
    lo, hi = (host_value(islands, b, k) for b in bounds_of(bounds))
    return f if isinstance(lo, NoValue) or isinstance(hi, NoValue) else clamped(f, lo, hi)


def put(islands, name, k, value):
    """The fader of a control stands on this value from tick k on."""
    islands.faders.setdefault(name, {})[k] = value


def by_hand(islands, name, k, value):
    """A hand moves the fader: what a cue did with it is over (CUE-23, CUE-32)."""
    islands.desk.blends.pop(name, None)
    put(islands, name, k, value)
    if name in islands.desk.weights:
        islands.desk.weights[name] = {value.name: (value, 1.0)}


def blends_on(islands, k):
    """Each fader on its way goes to where it stands in tick k."""
    for name, blend in list(islands.desk.blends.items()):
        on_its_way(islands, name, blend, k)


@functools.lru_cache(maxsize=32)
def way_between(trees, name):
    """How the fader of a control goes from one value to another: ENUM, the type the library or an instance mixes, or None for a jump
    (CUE-26, CUE-27) and where nobody reads a control without :default, so that it has no type."""
    t = typing(gather(trees))
    typ, declared = resolved(control_type(name, t)), next(n for n in t.facts.notes['controls'] if n.items[1].text == name)
    if cases_of(typ, t) is not None:
        return ENUM
    return typ if not isinstance(typ, Var) and has('Lerp', typ, declared, t) else None


ENUM = 'enum'
```

![[CUE-24]]

![[CUE-25]]

![[CUE-26]]

![[CUE-27]]

![[CUE-28]]

![[CUE-29]]

![[CUE-30]]

![[CUE-31]]

![[CUE-32]]

![[CUE-66]]

## Aktionen

![[CUE-33]]

![[CUE-34]]

![[CUE-35]]

![[CUE-36]]

![[CUE-37]]

![[CUE-38]]

## Am Pult

Was am Pult geschieht, schreibt ein Drehbuch ([[72-sources]]) als Aktion oder als Quelle einer Deklaration `Bindings`: `;; @ k (Go l)`, `;; @ k (Go l :cue c)`, `;; @ k (Panic)`, `;; @ k Desk (key :space)` und `;; @ k Desk (midi-cc 1) 0.5`. Der Wert eines Reglers ist wie bei `MidiIn` schon durch 127 geteilt ([[DEVICE-25]]).

```python
def one_or_two(text):
    """The nodes a line writes, None where it is no text the reader takes."""
    try:
        return read(text)
    except ReadError:
        return ()


def go_on_a_line(rest):
    """(list, cue or None) of the rest of a line that begins with (Go; None where it is written otherwise."""
    nodes = one_or_two('(Go ' + rest)
    said = go_of(nodes[0]) if len(nodes) == 1 else None
    return said and (said[0].text, said[1] and text_of(said[1]))


def go_is_there(islands, line):
    tree = list_named(islands, line.value[0])
    if tree is None or line.value[1] not in [None, *(cue.key for cue in cues_of(tree))]:
        raise ValueError(f'Zeile {line.line}: diesen Cue gibt es nicht')


SCRIPT_WORDS['(Go'] = go_on_a_line, go_is_there
SCRIPT_WORDS['(Panic)'] = lambda rest: None if rest else UNIT, lambda islands, line: None


def source_on_a_line(tree, rest):
    """(the source, the value of a midi-cc) of a line that names Bindings; ValueError where they have no such source."""
    nodes = one_or_two(rest)
    source = source_of(nodes[0]) if nodes else None
    if source not in [source_of(b.items[1]) for b, _, _ in binds_in([tree])] or source is None:
        raise ValueError(f'{tree.items[1].text} hat keine Quelle {rest}')
    written = nodes[1:]
    at = [as_float(w) if '.' not in w.text else number_of(w) for w in written if is_number(w)]
    if len(written) != (source[0] == 'midi-cc') or len(at) != len(written) or any(not 0.0 <= w <= 1.0 for w in at):
        raise ValueError(f'{rest} ist kein Druck auf eine Taste und kein Regler zwischen 0 und 1')
    return source, at[0] if at else None


SCRIPT_KINDS['Bindings'] = source_on_a_line


def at_the_desk(islands, line, k):
    """A key or a control of the desk does what is bound to it, if the program still binds it."""
    source, w = line.value
    for bind, bound, does in binds_in(islands.trees):
        if bound == source and w is not None:
            turned_to(islands, does.text, w, k)
        elif bound == source:
            return do_action(islands, does, k) if is_action(does) else [(does.text, UNIT)]
    return []


ON_A_LINE = {'(Go': lambda islands, line, k: go_to(islands, *line.value, k), '(Panic)': lambda islands, line, k: panic(islands, k),
             'Bindings': at_the_desk}     # the kind of a line -> what it does: what show sends by it
```

![[CUE-39]]

![[CUE-40]]

![[CUE-41]]

![[CUE-42]]

![[CUE-43]]

![[CUE-44]]

![[CUE-45]]

## Panic

![[CUE-46]]

![[CUE-47]]

![[CUE-48]]

![[CUE-49]]

![[NDI-17]]

![[CUE-50]]

## Swap

Was `show` sich merkt, geht über einen Swap mit; in jedem Tick vergleicht es den Stand jeder Liste mit dem, was im Programm steht, und nach einem Swap kann das etwas anderes sein. Was ein Neustart des Hosts mit dem aktiven Cue, den Fadern und Panic tut, sagt [[ADR-0170]] nicht; das Modell rechnet kein Beispiel, in dem beides vorkommt. In einem Beispiel mit Trennzeilen steht vom Drehbuch nur, was der Rechner und die Bildschirme tun ([[72-sources]]). Für die Regeln hier rechnet `over_swaps` eine Sitzung, in der das Drehbuch der ersten Fassung weitergeht.

```python
def desk_after_swap(s, new):
    """What show holds goes on in the new version, for the lists and the controls it still has (CUE-51, CUE-57)."""
    old, there = s.islands.desk, control_names(new.islands)
    new.islands.script, new.islands.faders = s.islands.script, {c: moves for c, moves in s.islands.faders.items() if c in there}
    if old is not None:
        blends, weights = ({c: x for c, x in held.items() if c in there} for held in (old.blends, old.weights))
        stands = {name: stand for name, stand in old.stands.items() if list_named(new.islands, name) is not None}
        new.islands.desk = Desk(stands, blends, weights, {}, old.panics)
        new.islands.desk.waiting = {name: still_there(new.islands, name, waits) for name, waits in old.waiting.items() if name in stands}
        new.islands.letters = {(sender, port): letters for (sender, port), letters in new.islands.letters.items()
                               if port[1:] != (WEIGHTS,) or port[0] in there}


SWAPPED.append(desk_after_swap)


def over_swaps(text, ticks, *later):
    """What main gives in its first ticks, where the program is swapped for others: later says after which tick for which text, and so on."""
    s, seen = begin(read(text), {}, text=text), []
    for until, following in zip(later[::2] + (ticks,), later[1::2] + (None,)):
        end = s.islands.clock('main').due(until)
        while next_moment(s.islands, s.done, end) is not None:
            for name, value, effects in next_instant(s.islands, s.cells, s.done, None, end):
                seen += [value] if name == 'main' else []
        s = s if following is None else SWAPS[0](s, read(following), True)
    return seen
```

Was dabei an Zustand verloren geht, gilt als bestätigt ([[SWAP-30]]):

```pycon
>>> over_swaps('(let [n (+ (prev n 0) 1)] n)', 4, 1, '0')
[1, 0, 0, 0]
```

![[CUE-51]]

![[CUE-52]]

![[CUE-53]]

![[CUE-54]]

![[CUE-55]]

![[CUE-56]]

![[CUE-57]]

## Reihenfolge und Hinweise

![[CUE-58]]

![[CUE-59]]

```python
def enums_blended(facts):
    """The names of the controls with an enum that a cue with :fade sets."""
    t = typing(facts)
    return {c for cue in all_cues(facts.top) if ':fade' in cue.said for c in set_by(cue, facts.top)
            if cases_of(resolved(control_type(c, t)), t) is not None}


def weighed_by(node, facts, seen=()):
    """The control whose value the first argument of an xfade is, itself or by a name a let binds to it; None for another."""
    b = next((u.binding for u in facts.uses if u.path == node.path), None) if is_name(node) else None
    value = let_value(b, facts) if b is not None and b not in seen else None
    if value is not None:
        return weighed_by(value, facts, (*seen, b))
    return control_read(node) if any(n is node for key in ('control-reads', 'port-reads') for n in facts.notes.get(key, [])) else None
```

![[CUE-60]]

![[CUE-61]]
