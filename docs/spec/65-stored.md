---
type: chapter
title: "Speichern und Neustart"
status: draft
date: 2026-12-16
needs:
  - "[[20-expressions]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
---
# Speichern und Neustart: `Stored` und `:resume`

Was einen Neustart des Hosts übersteht: der Inhalt eines `Stored`, und der Zustand einer Island, die wieder aufnimmt (kern 4.2 Nr. 3 und 4). Die Sätze stehen in [[ADR-0074]]; wie ein Beispiel einen Neustart schreibt, sagt [[ADR-0076]]. Was ein Swap mit dem Zustand tut, sagt [[69-swap]].

Das Modell kennt den Host nur so weit, wie ein Beispiel ihn zeigt: Ein Lauf rechnet Ticks, und nach dem Tick, den eine Trennzeile nennt, startet der Host neu. Was ein Lauf in die `Stored` schreibt, liegt beim nächsten vor; vor dem ersten Lauf ist nichts gespeichert. Dateien kennt das Modell nicht: Was hinter `:file` steht, ändert keinen Wert, und eine Datei, die der Host nicht lesen kann, gibt es im Modell nicht.

## Ein Beispiel mit Neustart oder Swap

Ein Beispiel mit Neustart oder Swap steht in einem Block ([[ADR-0076]] Satz 1). Eine Zeile `;; === restart k` heißt: Nach dem Tick k von `main` startet der Host neu; darunter steht das Programm des nächsten Laufs, oder nichts, dann startet dieselbe Fassung neu. Eine Zeile `;; === swap k` heißt: Nach dem Tick k geschieht der Swap auf die Fassung darunter. Ein `confirm` am Ende der Zeile bestätigt jeden Verlust dieses Swaps oder Starts. Für Fuga ist die Zeile ein Kommentar. `value=` und `effects=` nennen die Ticks von `main` aus allen Läufen und Fassungen der Reihe nach, und k zählt sie durch den ganzen Block; die Zeilen zählen durch den ganzen Block, die Trennzeilen mit. Eine Zeile, die mit `;; ===` beginnt und nicht so geschrieben ist, ist ein falsch geschriebenes Beispiel; das Modell lehnt es ab, wie ein Werkzeug einen Fehler meldet.

Jede Fassung ist der ganze Block, in dem jede Zeile außerhalb der Fassung leer ist; so behält jede Zeile ihre Nummer.

```python
STAGE = ';; ==='


@dataclass
class Version:
    text: str             # the block with every line outside this version left empty
    kind: str             # how it begins: None for the first, 'restart' or 'swap' after a line ;; ===
    after: int            # the tick of main after which it begins
    confirm: bool         # the line confirms every loss of this restart or swap


def stage_of(line, n, before):
    """(kind, k, confirm) of a line ;; === kind k [confirm] (ADR-0076); k counts the ticks of main and grows."""
    words = line.split()[2:]
    if (line.split()[:2] != STAGE.split() or words[:1] not in (['restart'], ['swap']) or len(words) < 2 or not set(words[1]) <= set('0123456789')
            or words[2:] not in ([], ['confirm']) or int(words[1]) <= before):
        raise ValueError(f'Zeile {n}: {line.strip()} ist keine Zeile ;; === restart k oder ;; === swap k mit k nach {before}')
    return words[0], int(words[1]), len(words) == 3


def versions(text):
    """The versions of a block, the first and one after each line ;; === (ADR-0076)."""
    lines = text.split('\n')
    stages = []
    for n, line in enumerate(lines, 1):
        if ' '.join(line.split()).startswith(STAGE):
            stages.append((n,) + stage_of(line, n, stages[-1][2] if stages else 0))
    cuts = [0] + [n for n, *_ in stages]
    out = []
    for i, lo in enumerate(cuts):
        part = lines[lo:cuts[i + 1] - 1] if i < len(stages) else lines[lo:]
        kind, after, confirm = stages[i - 1][1:] if i else (None, 0, False)
        kept = getattr(text, 'version', str)('\n'.join([''] * lo + part + [''] * (len(lines) - lo - len(part))))    # a block of modules keeps that it is one (chapter 70)
        out.append(Version(out[-1].text if kind == 'restart' and not ''.join(part).strip() else kept, kind, after, confirm))
    return out
```

```pycon
>>> [(v.kind, v.after, v.confirm) for v in versions('1\n;; === swap 2 confirm\n2\n;; === restart 3')]
[(None, 0, False), ('swap', 2, True), ('restart', 3, False)]
>>> [v.text for v in versions('1\n;; === swap 2\n2\n;; === restart 3')]
['1\n\n\n', '\n\n2\n', '\n\n2\n']
>>> versions('1\n;; === swop 2')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; === swop 2 ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 0
>>> versions('1\n;; === swap 2\n2\n;; === swap 2')
Traceback (most recent call last):
    ...
ValueError: Zeile 4: ;; === swap 2 ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 2
>>> versions('1\n;; ===swap 2')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; ===swap 2 ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 0
>>> versions('1\n;; ===x swap 2')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; ===x swap 2 ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 0
>>> versions('1\n;; === swap x')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; === swap x ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 0
>>> versions('1\n;; === swap 2 bitte')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; === swap 2 bitte ist keine Zeile ;; === restart k oder ;; === swap k mit k nach 0
```

Ein Befund in einer Fassung, die nach einem Neustart wieder läuft, zählt einmal:

```fuga finding=E-TYP-09@1
(Stored n :type Int :else 0.5)
0
;; === restart 1
```

Der Prüfer prüft jede Fassung für sich, mit den Zeilen des Blocks ([[90-program]]); zwischen zwei Fassungen sieht er, ob ein `Stored` den Namen wechselt ([[STORE-19]]). Wie die Läufe rechnen, sagt `run_session` unter „Neustart“, was ein Swap tut, [[69-swap]].

## Die Deklaration `Stored`

![[STORE-01]]

Von einer Deklaration `(Stored name angaben…)` liest das Modell den Namen und die Angaben `:type`, `:else`, `:file` und `:was`. Den Ausdruck hinter `:else` liest der Prüfer auf oberster Ebene. Eine Deklaration, die nicht so dasteht, deren `:was` kein Vektor aus Namen ist oder die nicht auf oberster Ebene steht, kennt das Modell nicht (Kasten `library` in [[20-expressions]]), wie jede Deklaration dort ([[61-ports]]).

```python
STORED_WORDS = (':type', ':else', ':file', ':was')
STORED_FAULTS = []        # functions(node) -> what is wrong with the options of a Stored, None where nothing is (STORE-09 to STORE-11)


@scanner('Stored')
def scan_stored_declaration(node, scope, owner, facts):
    if len(node.items) > 1 and is_name(node.items[1]):
        facts.note('stored-names', node.items[1].text)   # a name (stored x) may name, though the model may not know the declaration
    parts = read_parts(node, 1)
    was = option(parts[1], ':was') if parts is not None else None
    if parts is None or len(node.path) != 1 or (was is not None and not names_vector(was)):
        leave_open(facts, 'library', f'Stored in Zeile {node.line}')
        return
    facts.note('stored-written', node)
    if any(fault(node) for fault in STORED_FAULTS):
        return apart(node, (), scope, owner, facts)      # E-FORM-03 (STORE-09 to STORE-11)
    facts.note('stored', node)
    if option(parts[1], ':else') is not None:
        scan(option(parts[1], ':else'), scope, owner, facts)


def names_vector(node):
    return isinstance(node, Seq) and node.open == '[' and all(is_name(n) for n in node.items)


def declarations(trees):
    """The Stored on the top level by name; of two with the same name the first (STORE-12)."""
    out = {}
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'Stored' and read_parts(tree, 1) is not None:
            out.setdefault(tree.items[1].text, tree)
    return out
```

```fuga open=library
(Stored n :type Int :else 0 :was besucher)
(stored n)
```

```fuga open=library
(let [a (Stored n :type Int :else 0)]
  1)
```

```fuga clean open=library
(Stored)
0
```

Den Namen einer Deklaration, der eine Angabe fehlt, nennt `(stored x)` trotzdem; der Prüfer meldet dort nur, was fehlt ([[STORE-09]], [[STORE-13]]):

```fuga finding=E-FORM-03@1
(Stored n)
(stored n)
```

![[STORE-09]]

![[STORE-10]]

![[STORE-11]]

![[STORE-12]]

![[STORE-07]]

![[STORE-08]]

![[STORE-14]]

![[STORE-15]]

![[STORE-13]]

## Lesen und Speichern

![[STORE-03]]

![[STORE-04]]

![[STORE-05]]

![[STORE-06]]

![[STORE-02]]

![[STORE-16]]

![[STORE-20]]

![[STORE-34]]

![[STORE-32]]

## Ein `:else`, das umgebungsfrei ist

Den Ausdruck hinter `:else` rechnet das Modell, wenn ein Lauf beginnt und nichts vorhanden ist ([[STORE-16]]). Er muss umgebungsfrei sein ([[PURE-21]]): Er liest nichts, auch kein anderes `Stored`, und hat keinen Zustand (P14 im Dokument des Pakets, [[ADR-0074]]). Die Orte, die das verletzen, kennt `environment_places` ([[61-ports]]); `stored` zählt dort zu dem, was liest ([[PORT-22]]).

```fuga finding=E-FREI-01@2
(Stored a :type Int :else 0)
(Stored b :type Int :else (stored a))
(stored b)
```

```fuga finding=E-FREI-01@1
(Stored a :type Int :else (let [x (prev x 0)] x))
(stored a)
```

Ebenso der bloße Name eines Operators, der liest: Er steht für den `fn`, der ihn dort aufruft ([[FN-05]]):

```fuga finding=E-FREI-01@2
(defop r [(x Float)] -> Float (* x tick-rate))
(Stored a :type Float :else (let [g (fn [h] (h 1.0))] (g r)))
(stored a)
```

Ebenso eine Wirkung:

```fuga finding=E-FREI-01@1
(Stored a :type Int :else (let [x 1] (Save a 2) x))
(stored a)
```

```fuga clean value=6
(Stored a :type Int :else (let [x 2] (* x 3)))
(stored a)
```

```python
@rule('PURE-21')
def else_free(facts):
    """The :else of a Stored is free of the environment."""
    places = environment_places(facts)
    for node in facts.notes.get('stored', []):
        given = option(read_parts(node, 1)[1], ':else')
        if given is not None and found_in(given, places, facts):
            yield Finding('E-FREI-01', node.line, f':else des Stored {stored_name(node)} ist nicht umgebungsfrei')
```

## Ein neuer Name

![[STORE-17]]

![[STORE-18]]

![[STORE-19]]

## Neustart

Nach einem Neustart beginnt `main` wie beim ersten Start, denn sie hat keinen Kopf und damit kein `:resume` ([[ISLAND-15]]). Eine Island, die nicht wieder aufnimmt, beginnt ebenso; eine, die wieder aufnimmt, rechnet mit ihren Zellen weiter, und ihren nächsten Tick in ihrem Takt, als hätte der Host nicht angehalten (Z4; E6: „Die Show-Zeit läuft weiter, wo sie stand.“). Eine Nachricht aus dem alten Lauf kommt im neuen nicht an. Eine Island, die neu beginnt, tut es mit dem ersten Tick ihres Takts, der dann oder später liegt ([[STORE-33]]).

Ein Lauf ist eine `Session`: die Islands des Programms, ihre Zellen, wie viele Ticks jede begonnen hat und welche in ihm schon gerechnet haben. `begin` beginnt einen Lauf zur Zeit `now`: Jede Island beginnt mit ihrem ersten Tick, der dann oder später beginnt (`first_from`), ohne Zellen, außer denen, die ihre Zellen und Ticks mitbringen. `run_session` rechnet die Läufe und Fassungen eines Blocks nacheinander und gibt, was `main` in ihren Ticks gibt, wie `run_ticks` ([[TICK-01]]). Eine Trennzeile gilt, wenn der Tick von `main` nach dem, den sie nennt, beginnt; ein Tick einer anderen Island, der vorher beginnt, gehört zum Lauf davor. `restart` beginnt den neuen Lauf; ist das Programm ein anderes, folgt der Swap beim Start ([[STORE-29]]).

```python
SWAPS = []                # function(session, trees, confirm) -> the session after a swap to the program (69-swap)
RESTARTED = []            # functions(), told that the host starts anew (chapter 71)
RESUMED = []              # functions(islands before, islands after, names), told which islands resume after a restart (75-identity)


@dataclass
class Session:
    islands: object       # Islands of the program that runs
    cells: dict           # island -> its cells
    done: dict            # island -> how many ticks it has begun; main counts its ticks through the whole block
    ran: set              # the islands that computed a tick in this run or bring their cells along
    size: tuple = None    # the reference size of main, where the run names one (67-rasters)
    types: dict = field(default_factory=dict)      # the name of a type in the text of this version -> the one its values carry, where it is another (69-swap)


def first_from(clock, now):
    """The first tick of a clock that is due at now or later."""
    k = 0
    while clock.due(k) < now:
        k += 1
    return k


def begin(trees, kept, now=0, carried=None, text=None, before=None):
    """A run of the program from time now on, the Stored holding what kept says: each island without cells from its first
    tick that begins at now or later, except those that bring their cells and ticks along. With the text of the block,
    the script it writes (72-sources). The computer, the display clock and the ticks that compute for a while stay those of the islands before."""
    islands = islands_of(trees, text=text, kept=kept, now=now, **({'host': before.host, 'display': before.display, 'busy': before.busy} if before else {}))
    islands.since = {g: now for g in islands.heads.devices}
    names = names_of(islands)
    done = {n: first_from(islands.clock(n), now) for n in names}
    cells = {n: {} for n in names}
    for n, (c, d) in (carried or {}).items():
        cells[n], done[n] = c, d
    return Session(islands, cells, done, set(carried or ()))


def over(s, end):
    """How many ticks of each island are over at the swap or restart at `end`: also what it left out before is."""
    return {n: max(k, first_from(s.islands.clock(n), end)) for n, k in s.done.items()}


def know_the_next(s, rest, end):
    """The islands that still have a tick to compute from before `end`, when the version ends: which of them is the last one due
    hangs on the first tick after it, in the first version of `rest` that has one before it ends, too (LAG-02, LAG-08, LAG-12).
    Says of each swap it has tried for that whether it is accepted."""
    clocks = {n: s.islands.clock(n) for n in s.done}
    waits = max(clock.begins(first_from(clock, end) - clock.block) for n, clock in clocks.items() if s.done[n] < first_from(clock, end))
    firsts, accepted, now, at = dict.fromkeys(s.done, math.inf), [], s, end
    for nxt, later in zip(rest, rest[1:] + [None]):
        before = replace(now, done=over(now, at))
        now = begin(read(nxt.text), {}, at, before=now.islands) if nxt.kind == 'restart' else SWAPS[0](before, read(nxt.text), nxt.confirm)
        accepted.append(now.islands is not before.islands)
        at = now.islands.clock('main').due(later.after) if later else math.inf
        for n in now.done:
            first = now.islands.clock(n).known(now.done[n])
            if firsts.get(n) == math.inf and first < at:
                firsts[n] = first
        if at > waits:
            break
    s.islands.coming = {n: (end, first) for n, first in firsts.items()}
    s.islands.arrivals.clear()                           # a tick that is computed now after all reads, too
    for read_on in SCRIPT_READ:                          # and may compute for a while
        read_on(s.islands)
    return accepted


def run_session(text, ticks, size=None):
    """What main gives in its first ticks over the runs and versions of a block (ADR-0076): its value and its effects
    in each tick."""
    return run_versions(versions(text), text, ticks, size)[0]


def session_before(i, text, size=None):
    """The session as version i of a block comes upon it (69-swap); a later one may be broken."""
    return run_versions(versions(text)[:i + 1], text, math.inf, size, i)[1]


def run_versions(vs, text, ticks, size, last=None):
    seen, tried = [], []
    s = begin(read(vs[0].text), {}, text=text)
    s.size = size
    for i, nxt in enumerate(vs[1:] + [None], 1):
        end = s.islands.clock('main').due(nxt.after) if nxt else math.inf
        if runs_until(s, seen, ticks, end, end):
            return seen, s
        waited = over(s, end) != s.done
        tried = know_the_next(s, vs[i:], end) if waited else tried[1:]
        runs_until(s, seen, ticks, end, math.inf)        # what waited; whether it runs hangs on the swap, so go on to that
        if i == last:
            return seen, s
        s.done, before = over(s, end), s.islands
        s = restart(s, read(nxt.text), nxt.confirm) if nxt.kind == 'restart' else SWAPS[0](s, read(nxt.text), nxt.confirm)
        if tried and tried[0] != (s.islands is not before):
            if waited:
                open_question('NR-251', 'ob ein Swap etwas verliert, das erst der letzte Tick davor anlegt')
            not_modelled('lag-swaps', 'der zweite Swap einer Lücke hängt an einem Tick zwischen beiden')


def runs_until(s, seen, ticks, end, until):
    """Computes the ticks due before `end` that begin before `until`, what main gives into `seen`; True once main has all its ticks."""
    while (now := next_moment(s.islands, s.done, end)) is not None and now[0] < until:
        clock = s.islands.clock('main')
        if len(seen) == ticks and now >= clock.moment(clock.next_run(s.done['main'])):
            return True
        for n, value, effects in next_instant(s.islands, s.cells, s.done, s.size, end):
            s.ran.add(n)
            seen += [(value, effects)] if n == 'main' else []
    return len(seen) == ticks


def restart(s, trees, confirm):
    """The host starts anew: main and each island that does not resume begin as at the first start, with the first tick
    of their clock from then on (STORE-33), one that resumes computes on; the Stored hold what the run left; no message
    of the run before arrives. A host that starts anew in a standstill, or while a tick computes, would end it, and no line of the script says so (68-lag)."""
    for note in RESTARTED:
        note()
    now = s.islands.clock('main').due(s.done['main'])
    if any(begins < now < ends for _, begins, ends in s.islands.host.stands):
        raise ValueError('ein Neustart liegt nicht in einem Stillstand des Drehbuchs')
    if any(due < now < ends for _, (_, due), ends in s.islands.busy.values()):
        raise ValueError('ein Neustart liegt nicht in einem Tick, der nach dem Drehbuch noch rechnet')
    carried = {n: (s.cells[n], s.done[n]) for n, head in s.islands.heads.items() if resumes(head)}
    again = begin(s.islands.trees, left(s.islands), now, carried, before=s.islands)
    again.islands.last = {n: at for n, at in s.islands.last.items() if n in carried}
    again.size, again.types = s.size, s.types
    again.islands.computed = s.islands.computed
    again.islands.forced = s.islands.forced              # what waits runs on; in an island that begins anew every body runs first anyway
    again.islands.went = {port: value for port, value in s.islands.went.items() if port[0] in carried}
    for note in RESUMED:
        note(s.islands, again.islands, carried)
    return again if [as_code(t) for t in trees] == [as_code(t) for t in s.islands.trees] else SWAPS[0](again, trees, confirm)
```

Ein Block ohne Trennzeile rechnet wie `run_ticks`:

```pycon
>>> run_session('(let [n (+ (prev n 0) 1)] n)', 3) == run_ticks(read('(let [n (+ (prev n 0) 1)] n)'), 3)
True
>>> [value for value, effects in run_session('(let [n (+ (prev n 0) 1)] n)\n;; === restart 2', 4)]
[1, 2, 1, 2]
```

![[STORE-21]]

![[STORE-33]]

![[STORE-22]]

![[STORE-23]]

![[STORE-24]]

![[STORE-25]]

![[STORE-26]]

![[STORE-27]]

![[STORE-28]]

![[STORE-29]]

![[STORE-30]]

![[STORE-31]]
