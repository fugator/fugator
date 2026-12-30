---
type: chapter
title: "Islands und Zustellung"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[44-every-when]]"
  - "[[48-for-each]]"
  - "[[52-defop]]"
  - "[[54-types]]"
---
# Islands und Zustellung

Eine Island rechnet in ihrem eigenen Takt, und Islands schicken einander Nachrichten (kern 7). Dieses Kapitel enthält, wie man eine Island schreibt, ihren Takt, `tick-dt` und `tick-rate` und die Zustellung zwischen Islands: wann ein Tick liegt, welche Sendezeit eine Nachricht trägt, wann sie abgeht, welcher Tick des Empfängers sie liest und in welcher Reihenfolge. Die Sätze stehen in [[ADR-0056]]. Wie eine Island ihre Ports liest und beschreibt und wie die Islands eines Programms nebeneinander laufen, steht in [[61-ports]].

Im Modell rechnet jeder Tick ohne Dauer zu seiner Zeit, wenn das Drehbuch nicht sagt, dass er eine Weile rechnet ([[LAG-34]]): Er beginnt, liest, was ihm zugestellt ist, rechnet, und was er sendet, geht im selben Augenblick ab. Was in einem Augenblick beginnt, hat begonnen, bevor etwas abgeht, das in diesem Augenblick gerechnet wird. Wie lange ein Tick wirklich dauert, lässt das Modell offen; der Automat am Ende des Kapitels zeigt, was jede Dauer ändern kann, und was gilt, wenn der Rechner nicht mitkommt, sagt [[68-lag]] ([[ADR-0181]]).

Der Treiber `model/drivers/islands.py` geht für einige Paare von Islands jeden Zustand dieses Automaten durch, bis kein neuer mehr kommt (KR22 in `brainstorming/formal.md` 13.5), und legt jede Lesung den Zusagen [[ZS-19]] und [[ZS-25]] vor. Weil der Takt ohne Ende weiterläuft, begrenzt der Treiber die Show-Zeit: Jede Island rechnet die Ticks, die vor dieser Grenze liegen.

## Eine Island im Programm

Eine Island schreibt man `(defisland name kopf… körper…)`: nach dem Namen der Kopf aus Schlüsselwörtern und ihren Werten, dann der Körper. Der Körper ist wie jeder Körper eine Folge von Ausdrücken (kern 2 Nr. 12), und er rechnet in jedem Tick der Island, wie die Ausdrücke auf oberster Ebene in jedem Tick von `main` ([[TICK-01]]).

![[ISLAND-09]]

![[ISLAND-14]]

![[ISLAND-10]]

![[ISLAND-11]]

![[ISLAND-12]]

![[ISLAND-13]]

### Was der Prüfer an einer Island aufschreibt

Unter `:in` und `:out` stehen die Ports der Island, ein Eintrag je Port ([[PORT-01]]). Der Prüfer liest einen Eintrag als Name, Typ und Paare aus Schlüsselwort und Wert. Was nicht so geschrieben ist, eine Angabe, die die Richtung nicht kennt, und `:read` oder `:init` an Events ([[PORT-21]]) legt er zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet.

```python
@dataclass(frozen=True)
class Entry:
    """An entry under :in or :out as it is written: (name Type keyword value …)."""
    node: object
    name: object          # of the port; under :in the body knows it by the word in the node, which may carry the mark of a module (chapter 70)
    type: object
    options: tuple        # (keyword, value)

    def get(self, word):
        return next((value for key, value in self.options if key.text == word), None)


WORDS = {':in': (':from', ':init', ':read', ':offset', ':on'), ':out': (':init', ':to')}    # PORT-01


def is_events(entry):
    return is_call(entry.type) and entry.type.items[0].text == 'Events'


def entry_of(node, words):
    """The entry, or None if it is not a name, a type and pairs of a keyword this direction knows and a value."""
    if not (is_call(node) and is_name(node.items[0]) and len(node.items) >= 2 and len(node.items) % 2 == 0):
        return None
    pairs = tuple(zip(node.items[2::2], node.items[3::2]))
    if not all(is_keyword(key) and key.text in words for key, value in pairs):
        return None
    return Entry(node, replace(node.items[0], text=node.items[0].text.partition('{')[0]), node.items[1], pairs)


def entries(head, side):
    """The entries under :in or :out of a head; None if one of them is not written as one."""
    vector = head.get(side)
    if vector is None:
        return ()
    if not (isinstance(vector, Seq) and vector.open == '['):
        return None
    found = tuple(entry_of(item, WORDS[side]) for item in vector.items)
    if None in found or any(is_events(e) and (e.get(':read') or e.get(':init')) for e in found):
        return None
    return found
```

Den Körper liest der Prüfer mit den Eingängen als innerster Ebene, alle von Anfang an mit Wert: Ein Eingang steht im Körper für das, was er liest ([[PORT-20]]). Um den Körper liegt die oberste Ebene wie um jede ihrer Formen; einen `let` von außen gibt es nicht, denn eine Island steht nur auf oberster Ebene ([[ISLAND-17]]). Ein `:init` im Kopf und das `:size` liest der Prüfer auf oberster Ebene; was ein `:init` lesen darf, sagt [[PORT-22]].

```python
@dataclass
class Inputs(Frame):
    island: object = None     # the head of the island whose body this is


class Heads(dict):
    """The heads of the islands by name; main has none, its outputs stand under main (PORT-32). Show and the devices
    have outputs too, by (source, port) under outside, and each trigger its one output under triggers (72-sources).
    The devices of the program stand by name under devices, and what it gives something to beside the outputs of its
    islands under sinks (61-ports)."""
    main = {}
    outside = {}
    triggers = {}
    devices = {}
    sinks = {}

    def copy(self):
        return self                                      # a round of the types (notes_copy in 54-types) changes nothing in them


HEAD_PARTS = []           # functions(trees, heads): what a later chapter adds to the heads (61-ports: the outputs of main)
HEAD_FAULTS = []          # functions(head, heads) -> True where a later chapter finds a fault in the head, which its rule reports (chapters 61, 65)


def island_heads(trees):
    """The heads of the islands written on the top level, by name. Two of one name (ISLAND-16) and an island whose head has a
    fault are not among them: what one reads from them is like a hole (TYPE-33, FIND-12)."""
    heads = read_heads(trees)
    for name in [name for name, head in heads.items() if any(wrong(head, heads) for wrong in HEAD_FAULTS)]:
        del heads[name]
    return heads


def read_heads(trees):
    heads, names = Heads(), written_islands(trees)
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'defisland':
            head = island_head(tree)
            if head is not None and head_fault(head) is None and None not in (entries(head, ':in'), entries(head, ':out')) and names.count(head.name.text) == 1:
                heads[head.name.text] = head
    for add in HEAD_PARTS:
        add(trees, heads)
    return heads


def written_islands(trees):
    """The names of the islands of the program, also of those not written as one (FIND-11)."""
    return [node.items[1].text for node in definitions(trees, 'defisland')]


@scanner('defisland')
def scan_defisland(node, scope, owner, facts):
    if len(node.items) > 1 and is_name(node.items[1]):
        facts.note('island-names', node)
    if len(node.path) > 1:
        facts.note('nested-islands', node)
        return apart(node, (), scope, owner, facts)
    head = island_head(node)
    fault = 'defisland ist nicht als (defisland name :tick … körper) geschrieben' if head is None else head_fault(head)
    if fault is None and None in (entries(head, ':in'), entries(head, ':out')):
        fault = f'ein Eintrag unter :in oder :out der Island {head.name.text} ist nicht als (name Typ angaben…) geschrieben'
    if fault is not None:
        facts.malformed.append((node.line, fault))
        return apart(node, (), scope, owner, facts)
    if any(wrong(head, read_heads(facts.top)) for wrong in HEAD_FAULTS):
        facts.note('faulty-heads', (node, head))
        return apart(node, (), scope, owner, facts)
    facts.note('islands', node)
    words_elsewhere(head, facts)
    replicate_elsewhere(head, facts)
    if head.name.text == 'show':
        leave_open(facts, 'cluster', f'eine Island mit dem Namen show in Zeile {node.line}')
    if is_exact(head) and clock_written(head.get(':tick')) == ('display',):
        leave_open(facts, 'offline', f'die Island {head.name.text} im Bildtakt mit :replicate :exact')
    for entry in entries(head, ':in') + entries(head, ':out'):
        if entry.get(':init') is not None:
            scan(entry.get(':init'), scope, None, facts)
    if head.get(':size') is not None:
        scan(head.get(':size'), scope, None, facts)
    inputs = entries(head, ':in')
    frame = Inputs([bound_as(e.node.items[0], node.path, i) for i, e in enumerate(inputs)], len(inputs), head)
    facts.bindings.extend(frame.bindings)
    for b, e in zip(frame.bindings, inputs):
        facts.note('inputs', (b, e))
    facts.note('bodies', list(head.body))                # a sequence (LET-05, LET-12)
    for e in head.body:
        scan(e, scope + (frame,), None, facts)
```

![[ISLAND-15]]

![[ISLAND-16]]

![[ISLAND-17]]

## Zustand in einer Island

![[ISLAND-18]]

![[ISLAND-19]]

Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (kern 7 Nr. 11, W5 Regeln 4 und 5). Steht sie in einem Zweig oder in einer Island im Bildtakt, gibt `check` einen Hinweis; den Code dafür bringt [[61-ports]], das die Ports kennt.

![[ISLAND-37]]

![[ISLAND-38]]

![[ISLAND-39]]

![[ISLAND-43]]

![[ISLAND-44]]

![[ISLAND-42]]

## Der Takt

![[ISLAND-01]]

Den Takt einer Island beschreibt im Modell eine Uhr: wann ihr Tick k liegt und wann er beginnt. Auf dem Raster liegt Tick k bei ⌊k·254.016.000.000/f⌋ und beginnt dort. Im Block-Takt ist ein Tick ein Block von n Samples ([[ISLAND-21]]); im Sample-Takt beginnen die Ticks eines Blocks zusammen ([[ISLAND-22]]). `after(t)` zählt die Ticks, deren Zeit bei t oder davor liegt, und ist damit der erste Tick nach t.

Kommt der Rechner nicht mit, beginnt ein Tick später, als er liegt, oder fällt aus, und der Bildtakt kann sich im Lauf ändern; beides steht in [[68-lag]]. Eine Uhr hält dafür, wann die Island nichts rechnet (`stands`), welcher Tick wie lange rechnet (`busy`), wie weit sie aufholt (`catchup`) und ab welchem Tick der Bildtakt ein anderer ist (`turns`); ohne das beginnt jeder Tick, wo er liegt. Beginnen mehrere Ticks im selben Augenblick, weil sie gewartet haben, geht es nach der Zeit, zu der sie fällig waren ([[LAG-11]]); ein Augenblick (`moment`) ist deshalb ein Paar aus beidem.

```python
import math


@dataclass(frozen=True)
class Clock:
    """Where the ticks of an island lie in show time, and when they begin."""
    rate: int              # ticks per second; on the block clock samples per second
    step: int = 1          # samples per tick on the block clock; on the display clock what the rate is divided by (LAG-23); else 1
    block: int = 1         # on the sample clock, the ticks of a block, which begin together; else 1
    turns: tuple = ()      # on the display clock (tick, its time, rate and step after it, since when it is known) for each change (LAG-26)
    stands: tuple = ()     # (from, to) for each time in which the island computes nothing (LAG-27)
    catchup: int = 0       # how far back a tick that waited may be due and is still computed (LAG-02)
    screen: bool = False   # is this the display clock, whose ticks send when they begin (ISLAND-24)?
    busy: tuple = field(default=(), repr=False)           # (moment, end) for each tick that computes for a while (LAG-34)
    swap: tuple = field(default=(math.inf, math.inf), repr=False)     # (when the next version begins, when the first tick of the island in it is due, inf for none) (LAG-12)

    def part(self, k):
        """(tick, its time, rate and step after it, since when it is known) for the last change before tick k."""
        return next((turn for turn in reversed(self.turns) if turn[0] < k), (0, 0, self.rate, self.step, 0))

    def time(self, k):
        first, at, rate, step, _ = self.part(k)
        return at + tick_time(rate, (k - first) * step)

    def due(self, k):
        """When the tick could begin: at its time, on the sample clock at that of the first of its block."""
        return self.time(k - k % self.block)

    def known(self, k):
        """When it is due and the island knows so: of a tick after a change it does not before the change (LAG-26)."""
        return max(self.due(k), self.part(k)[4])

    def begins(self, k):
        """When it begins: when it is due, or when the island computes again and has ended the tick before."""
        now, due = self.known(k), self.due(k)
        while waits := [end for start, end in self.stands if start <= now < end] + [end for moment, end in self.busy if moment < (now, due) and now < end]:
            now = max(waits)
        return now

    def moment(self, k):
        return self.begins(k), self.due(k)

    def leaves(self, k):
        """The moment at which what the tick sends leaves: when it ends (ISLAND-07), at once where nothing says how long it computes."""
        return dict(self.busy).get(self.moment(k), self.begins(k)), self.due(k)

    def sends(self, k):
        """The send time of what the tick sends: its time (ISLAND-02), on the display clock when it begins (ISLAND-24)."""
        return self.begins(k) if self.screen else self.time(k)

    def next_run(self, k):
        """The first tick from k on that the island computes. It leaves out one that was due longer ago than it catches up,
        unless it is the last one due (LAG-02, LAG-08)."""
        while self.begins(k) - self.due(k) > self.catchup and self.follows(k) <= self.begins(k):
            k += self.block - k % self.block
        return k

    def follows(self, k):
        """When the tick after it, or after its block, is due and known: behind the last one before a swap that of the next version."""
        after = k - k % self.block + self.block
        return self.swap[1] if self.known(k) < self.swap[0] <= self.known(after) else self.known(after)

    def left_out(self, k):
        """The first of the ticks right before tick k that the island leaves out; k where there is none."""
        while k and self.next_run(k - 1) != k - 1:
            k -= 1
        return k

    def after(self, t):
        """How many ticks lie at time t or before: the first tick whose time lies after t. Tick 0 lies at 0, before every t."""
        k = 1
        while self.time(k) <= t:
            k += 1
        return k

    def begun(self, t, due=math.inf):
        """How many ticks have begun at time t: every tick of each block that begins at t or before, of those that begin at t
        for they waited, only the ones due until then."""
        k = -(-self.after(t) // self.block) * self.block
        while k > 0 and self.moment(k - 1) > (t, due):
            k -= self.block
        return k

    def first(self, sent, computed):
        """The first tick from `computed` on whose time lies after `sent` (ISLAND-03 on this clock)."""
        k = computed
        while self.time(k) <= sent:
            k += 1
        return k
```

```pycon
>>> raster, samples = Clock(120), Clock(48000, block=256)
>>> [raster.after(raster.time(k)) for k in range(4)], raster.after(raster.time(1) - 1)
([1, 2, 3, 4], 1)
>>> samples.begins(300), samples.begun(samples.time(300)), samples.begun(samples.time(511)), samples.begun(samples.time(512))
(1354752000, 512, 512, 768)
>>> late = Clock(100, block=4, stands=((SECOND // 25, SECOND // 10),))     # the block of ticks 4 to 7 waits until the one of 8 to 11 is due
>>> [late.next_run(k) for k in range(3, 13)], late.left_out(8), late.left_out(7), raster.catchup
([3, 8, 8, 8, 8, 8, 9, 10, 11, 12], 4, 4, 0)
>>> asleep = Clock(120, stands=((0, SECOND // 20),))                       # it stands from its first tick on
>>> [asleep.begun(asleep.time(k)) for k in (0, 5, 6)]
[0, 0, 7]
```

![[ISLAND-20]]

![[ISLAND-21]]

![[ISLAND-22]]

![[ISLAND-23]]

## `tick-dt` und `tick-rate`

`tick-dt` misst das Modell in Einheiten der Show-Zeit ([[ISLAND-01]]). Wie es im Körper eines `every-when` wird, steht in [[EVERY-07]].

![[ISLAND-27]]

![[ISLAND-29]]

![[ISLAND-28]]

![[ISLAND-40]]

![[ISLAND-41]]

![[ISLAND-31]]

![[ISLAND-30]]

`tick-dt`, `tick-rate` und `now` kennt das Modell; die Werte von `tick-dt` und `now` geben [[TIME-04]] und [[TIME-03]] in [[74-time]]. Was ein `fn` liest, liest er dort, wo er steht, nicht dort, wo er aufgerufen wird (kern 3 Nr. 4); das hält das Modell ein, denn `tick-dt` hängt am Ort ([[EVERY-07]]), und der Körper eines `fn` liest dort, wo er steht ([[FN-03]]), auch wo er an einem anderen Ort gerechnet wird ([[INCR-20]]).

```python
TIME = ('tick-dt', 'now', 'wall-clock')


def time_values(facts):
    """Where the model stops: a prev over a name the language gives, such as tick-rate, or one of TIME."""
    for p in facts.notes.get('prevs', []):
        if p.target is not None and p.target.binding is None and p.target.name in (*GIVEN, *TIME):
            leave_open(facts, 'time-values', f'prev über {p.target.name} in Zeile {p.line}')


AFTER.append(time_values)
```

Wo `tick-rate`, `tick-dt`, `now`, `wall-clock` und die Konstanten der Bibliothek ([[MATH-07]], [[MATH-08]]) definiert sind, kennt das Modell nicht: Dort liegt die Zelle eines `prev` über dem Namen ([[PREV-02]], [[ADR-0067]]). An einem `prev` über einem dieser Namen hält das Modell deshalb an, auch im Körper eines Operators:

```fuga clean open=time-values
(let [t (+ (prev t 0) 1)]
  (if (< t 3) 0.0 (prev tick-rate 0.0)))
```

```fuga clean open=time-values
(defop vorher [] -> Float (prev tick-rate 0.0))
(vorher)
```

```fuga clean open=time-values
(prev wall-clock.time 00:00)
```

```fuga clean open=time-values
(let [t (+ (prev t 0) 1)]
  (if (< t 3) 0.0 (prev pi 0.0)))
```

Bindet ein `let` den Namen, liegt die Zelle dort:

```fuga clean value=0.0,1.0,1.0
(let [tick-rate 1.0]
  (prev tick-rate 0.0))
```

### Der Hinweis zu `tick-dt` und `tick-rate`

Wird ein `fn` im Körper eines `every-when` aufgerufen, in dem er nicht steht, gibt `check` den Hinweis `W-HINWEIS-03`, wenn er `tick-dt` oder `tick-rate` liest ([[FN-17]], [[FN-19]]), am Aufruf ([[FN-21]]). Er liest es dort, wo er steht, wenn es in seinem Körper außerhalb der Körper eines `every-when` darin steht, auch in einem `fn` darin, oder wenn er dort einen reinen Operator aufruft, der es an seiner Aufrufstelle liest ([[FN-22]]); rein ist ein Operator ohne Zustand und ohne Wirkung ([[PURE-05]]). Wie [[FN-17]] und [[FN-22]] sieht der Hinweis dabei nur auf den Zustand ([[DEFOP-19]]): Wirkungen meldet das Modell noch nicht als unrein (Kasten `effect-purity` in [[62-effects]]). Ein Operator liest es an seiner Aufrufstelle, wenn es in seinem Körper ebenso steht (kern 3 Nr. 8). Den Hinweis zu `(entered?)` gibt [[FN-17]]; wo er an einem Aufruf schon steht, kommt kein zweiter. Wie dort entscheidet der Text ([[FN-26]]), und Aufrufe sind die des Namens, an den ein `let` den `fn` bindet. Steht statt des `fn` der bloße Name eines Operators, gilt dasselbe ([[FN-16]]), und bekommt ein `defop` die Funktion als Argument, steht der Hinweis an dem Aufruf, der sie übergibt ([[FN-24]]).

```python
def bodies_between(start, node, facts):
    """The bodies of an every-when, or of an every that stands for one, the way from this expression down to the node goes into (FN-19)."""
    here, found = start, []
    for k in node.path[len(start.path):]:
        if is_call(here) and k >= 2 and (here.items[0].text == 'every-when' or any(n is here for n in facts.notes.get('everys', []))):
            found.append(here.items[k])
        here = here.items[k]
    return found


def tick_names(facts):
    return [u for u in facts.uses if u.binding is None and u.name in ('tick-dt', 'tick-rate')]


def time_where_it_stands(part, facts, pure, seen=()):
    """The way to a tick-dt or tick-rate that this fn or defop reads where it stands, as a text; None if it reads none.
    pure holds the calls of an operator without state (DEFOP-19)."""
    for u in tick_names(facts):
        if lies_in(u.path, part.path) and not bodies_between(part, u, facts):
            return f'{u.name} in Zeile {u.line}'
    for call, callee in calls_and_names(facts):
        if lies_in(call.path, part.path) and not bodies_between(part, call, facts) and id(call) in pure and id(callee) not in seen:
            rest = time_where_it_stands(callee, facts, pure, seen + (id(callee),))
            if rest is not None:
                return f'{callee.items[1].text}, {rest}'
    return None


@rule('FN-19')
def hint_for_time(facts):
    if not tick_names(facts):
        return
    pure = {id(call) for call, cell, read in derived(facts) if cell is None}
    ways = (hints_at_calls, hints_at_names, hints_at_passing)     # FN-17, FN-16, FN-24: one hint for a call (FIND-06)
    there = {call for hints in ways for call, *_ in hints(facts, lambda part: bit_it_reads(part, facts), contexts_between)}
    for hints in ways:
        for call, _, found in hints(facts, lambda part: time_where_it_stands(part, facts, pure), bodies_between):
            if call not in there:
                yield found
```

`an` ist in jedem zweiten Tick wahr. Ruft `f` einen Operator auf, der `tick-rate` liest, liest der Operator dort, wo `f` steht, und der Hinweis steht am Aufruf `(f)` in Zeile 4 ([[FN-22]]):

```fuga finding=W-HINWEIS-03@4 value=60.0,60.0,60.0,60.0 ticks=4
(defop takt [] -> Float tick-rate)
(let [an (not (prev an true))
      f (fn [] (takt))]
  (every-when an (f)))
```

Hat der Operator Zustand, ist er nicht rein, und der Hinweis gilt nicht durch ihn; `f` darf ihn ohnehin nicht aufrufen ([[FN-13]]):

```fuga finding=E-REIN-01@3
(defop z [] -> Float (let [n (+ (prev n 0.0) tick-rate)] n))
(let [an (not (prev an true))
      f (fn [] (z))]
  (every-when an (f)))
```

Liest `f` `tick-rate` im Körper eines eigenen `every-when`, liest er es dort und nicht, wo er steht; einen Hinweis gibt es nicht, nur den Befund, dass ein `fn` keinen Zustand definiert ([[FN-02]]):

```fuga finding=E-REIN-01@2
(let [an (not (prev an true))
      f (fn [] (every-when true tick-rate))]
  (every-when an (f)))
```

Liest `f` auch `(entered?)`, gibt [[FN-17]] den Hinweis am Aufruf schon, und es kommt kein zweiter. `f` liest das Bit der obersten Ebene, wahr nur im Tick 0:

```fuga finding=W-HINWEIS-03@3 value=60.0,0.0,0.0,0.0 ticks=4
(let [an (not (prev an true))
      f (fn [] (if (entered?) tick-rate 0.0))]
  (every-when an (f)))
```

## Eine Island im Automaten

Der Automat sieht eine Island von außen: Er kennt ihren Namen, ihren Takt auf dem Raster und für ihre ersten Ticks die Zahl der Nachrichten, die jeder davon an die andere Island sendet. Alle späteren Ticks senden nichts.

```python
from dataclasses import replace


@dataclass(frozen=True)
class Island:
    name: str
    rate: int              # ticks per second on the raster
    sends: tuple = ()      # sends[k]: how many messages tick k sends to the other island; later ticks send none

    def count(self, k):
        return self.sends[k] if k < len(self.sends) else 0
```

```pycon
>>> [Island('a', 120, (2, 0, 1)).count(k) for k in range(5)]
[2, 0, 1, 0, 0]
```

## Die Nachricht

Eine Nachricht trägt die Island und den Tick, die sie senden, eine Nummer, die die Nachrichten desselben Ticks in der Folge zählt, in der er sie sendet ([[EFFECT-17]]), und ihre Sendezeit. In den Beispielen steht `a0` für die erste Nachricht von Tick 0 der Island a und `a0.1` für die zweite; die Sendezeit zeigt diese Kurzform nicht.

```python
@dataclass(frozen=True)
class Message:
    sender: str            # the island that sends it
    tick: int              # the tick that sends it
    n: int                 # counts the messages of one tick in the order in which the tick sends them
    sent: int              # the send time

    def __repr__(self):
        return f'{self.sender}{self.tick}' + (f'.{self.n}' if self.n else '')
```

```pycon
>>> Message('a', 0, 0, 0), Message('a', 0, 1, 0), Message('b', 12, 0, 25401600000)
(a0, a0.1, b12)
```

![[ISLAND-02]]

![[ISLAND-24]]

## Die Zustellung

![[ISLAND-03]]

![[ISLAND-32]]

![[ISLAND-33]]

![[ISLAND-36]]

![[ISLAND-26]]

## Zwei Islands nebeneinander

Der Automat hält von jeder der beiden Islands fest, wie viele ihrer Ticks begonnen haben, ob der zuletzt begonnene noch rechnet, und welche Nachrichten ihr zugestellt, aber noch von keinem Tick gelesen sind, jede mit dem Tick, der sie lesen wird. Am Anfang hat keine Island einen Tick begonnen. Ein Schritt ist der Beginn oder das Ende eines Ticks einer Island. Was dazwischen geschieht, sieht die andere Island nicht: Ein Tick liest bei seinem Beginn ([[ISLAND-05]]), und was er sendet, geht bei seinem Ende ab ([[ISLAND-07]]). Anders als im Lauf eines Programms ([[61-ports]]) dauert ein Tick hier beliebig lang.

```python
@dataclass(frozen=True)
class Side:
    begun: int = 0         # how many ticks of the island have begun
    busy: bool = False     # the tick that began last is still computing
    inbox: tuple = ()      # (tick, message) for every message delivered to the island that no tick has read yet
```

Die Beispiele spielen die Schritte vom Anfang an in einer Folge durch, die sie selbst wählen: `play(islands, order)` lässt bei `0` die erste Island ihren nächsten Schritt tun, bei `1` die zweite, und gibt zurück, was bei jedem Schritt geschah. Beim Beginn eines Ticks ist das, was er liest; beim Ende, was er sendet, jede Nachricht mit dem Tick des Empfängers, der sie lesen wird.

```python
def play(islands, order):
    """From the start, the islands take their steps in the given order; what happened at each step."""
    sides, steps = (Side(), Side()), []
    for i in order:
        happened, sides = take_turn(islands, sides, i)
        steps.append(happened)
    return steps
```

![[ISLAND-04]]

![[ISLAND-05]]

![[ISLAND-07]]

## Die Reihenfolge

Liest ein Tick mehr als eine Nachricht, kommt es auf ihre Reihenfolge an: `:latest` liest den letzten Wert vor dem eigenen Tick, `:all` eine Liste, ein Event-Port Events "mit Position in der Tick-Ordnung" (E2). Was die Tick-Ordnung ist, sagte lange kein entschiedener Text (`brainstorming/formal.md` Abschnitt 10). Seit dem 10.12.2026 sagt es [[ISLAND-08]] ([[ADR-0041]]), und seit [[ADR-0056]] auch, nach welcher festen Kennung die Islands geordnet werden: nach ihrem Namen ([[ISLAND-25]]).

![[ISLAND-06]]

![[ISLAND-08]]

![[ISLAND-25]]

![[NR-16]]

![[NR-46]]

## Was eine Island liest

![[ISLAND-34]]

![[ISLAND-35]]

## Was das Modell weglässt

> [!missing] journal
> `:exact` und das Journal (kern 7 Nr. 5 und 6, kern 4.2 Nr. 3): In `:exact`-Islands steht der Tick der Zustellung im Journal, für eine nicht exakte Island als Nummer des sendenden Ticks (NE 8.2), und jede Änderung eines `Stored` ([[STORE-02]]). Der Automat zeigt, welche Ticks möglich sind; welcher es in einem Lauf war, hielte das Journal fest.

> [!missing] hang
> Ein Tick, der nicht endet, und Speicher, der nicht reicht (`brainstorming/ne-abschluss.md` 6.6 Punkt 4 bis 9): `:max-tick`, das Ende eines laufenden Ticks, der Ausdruck, der danach gesperrt ist, der Tick, der für einen bereiten Swap entfällt, und `:max-size`. Was gilt, wenn ein Tick zu spät kommt oder ausfällt, sagt [[68-lag]].

> [!missing] phase
> `:phase` an festen Takten, das die Verzögerung zwischen Islands verkleinert (E15).

> [!missing] cluster
> Wo eine Island läuft und wie oft (kern 7 Nr. 5, NL): `:runs-on`, `:placement`, `:reanchor` und `:replicate` mit einem anderen Wert als `:exact`. Dazu eine Island mit dem Namen `show`, den die eingebaute Island trägt ([[PORT-24]]); was dann gilt, sagt die Gruppe NL.

> [!missing] offline
> Eine Island im Bildtakt mit `:replicate :exact`: Ohne Bildschirm hat sie einen festen Takt ([[ISLAND-23]]), mit einem nicht. Was beim Rechnen ohne Echtzeit gilt, sagt die Gruppe NI.

> [!missing] time-values
> Ein `prev` über einem Namen, den die Sprache gibt, wie `tick-rate`, `now` oder `pi`, dessen Zelle dort liegt, wo der Name definiert ist, und der Wert von `now` in einem Tick ohne Nummer, wie ihn ein Treiber allein rechnet ([[TIME-03]]).
