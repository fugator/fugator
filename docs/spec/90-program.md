---
type: chapter
title: "Ein Programm prüfen und laufen lassen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[61-ports]]"
  - "[[65-stored]]"
  - "[[69-swap]]"
  - "[[72-sources]]"
  - "[[80-guarantees]]"
  - "[[88-failure]]"
---
# Ein Programm prüfen und laufen lassen

Die zwei Eingänge, die das Werkzeug und die Treiber benutzen. Dieses Kapitel enthält keine Regel der Sprache.

## Prüfen

Das Urteil über ein Programm hat zwei Teile: die Befunde und die Fragen, an denen der Prüfer nicht weiterkam. Beide gelten nebeneinander ([[FIND-01]]). An einer Frage hält er beim Gang an oder in einer Regel; die schreibt den Halt auf und prüft die anderen Stellen weiter ([[FIND-02]]). Hängt an dem Typ dessen, was `main` sendet, ein Trigger auslöst oder `merge` gibt, was eine Regel sagt, fragt er sie mit diesem Typ ein zweites Mal ([[61-ports]]).

Haben zwei Definitionen einen Namen ([[TYPE-33]]), fragt er die Regeln auch zu jedem Programm, in dem nur noch eine von ihnen ihn hat: Die andere heißt dort anders oder fehlt. Nimmt eine solche Reparatur einen Befund weg und bringt keinen neuen, kam er vom Namen und fällt weg ([[TYPE-36]]); ebenso einer, den keine Reparatur übrig lässt. Bringen zwei `use` einen Namen ([[MOD-12]]), fragt er sie zu jedem Programm, in dem nur eines der Module ihn bringt. Steht in einer Deklaration ein Loch, wo ihr Name steht, fragt er sie auch zu jedem Programm, in dem sie so heißt wie etwas, das im Programm steht und das nichts deklariert; ein Befund, den eines davon nicht hat, fällt weg, denn das Loch kann ihn noch heilen ([[FIND-17]]).

Beide Eingänge nehmen die Bezugsgröße von `main` mit ([[ADR-0062]]): `(B, H)`, wo ein Beispiel sie mit `size=` nennt; `()` für ein Beispiel ohne das Attribut, in dem `main` keine Bezugsgröße hat; nichts, wo niemand eine Größe nennt, wie in den Treibern. Was daraus folgt, sagt [[RASTER-17]].

```python
COUNTED = []              # functions(trees, findings, says) -> the findings: what counts once although the reader copied its place (chapter 95)


def check(trees, size=None):
    facts, findings = judged(trees, size)
    told = {(f.code, f.line) for f in findings}
    healed = healed_by_a_name(facts, told, size) | healed_by_a_hole(facts, told, size)
    return sorted(once_a_line([f for f in findings if (f.code, f.line) not in healed]), key=lambda f: (f.line, f.code)), list(facts.undetermined)


def healed_by_a_name(facts, told, size):
    """Of these findings, each (code, line), those that came from a name with two definitions (TYPE-36): a repair takes them
    away and brings no other but hints, or none leaves them. What is wrong with a name itself stays. Where a repaired
    program stops and this one does not, it says nothing."""
    taken, alone, others = [], [], {(code, line) for code, line in told if not code.startswith('E-NAME')}
    for named, gone in repairs(facts) if others else ():
        still, stops = said_there(facts, named, size)
        for there, lines in [(still, ())] + ([(left, gone[1]) for left, more in [said_there(facts, gone[0], size)]
                                              if left <= still and more <= stops] if gone else []):      # else something needs what is gone
            taken.append({(code, line) for code, line in others - there if line not in lines} if stops <= {*facts.undetermined} else set())
            alone += [taken[-1]] if all(code.startswith('W-') for code, _ in there - told) else []
    return set().union(*alone, set.intersection(*taken) if taken else ())


def healed_by_a_hole(facts, told, size):
    """Of these findings, each (code, line), those that go once a declaration with a hole for its name has one that stands in
    the program (FIND-17). What the program finds with that name, it says once it stands there; a name that brings a finding
    of its own is none."""
    words = {a.text.partition('.')[0] for tree in facts.top for a in atoms(tree) if is_other_leaf(a)}
    said = [said_there(facts, {d.items[1].path: replace(d.items[1], text=word)}, size)[0]
            for d in declaring(facts.top) if is_blank(d.items[1]) for word in words]
    return {at for there in said if not any(code.startswith('E-NAME') for code, _ in there - told) for at in told - there}


def said_there(facts, new, size):
    """What the checker finds, each (code, line), and where it stops, with these forms and names in the program."""
    repaired, found = judged(with_these(facts, new), size)
    return {(f.code, f.line) for f in found}, {*repaired.undetermined}


def judged(trees, size):
    """What is gathered of the program, and the findings of its rules, each as often as it counts (COUNTED)."""
    facts, findings = said_of_program(trees, size)
    for counted in COUNTED:
        findings = counted(trees, findings, lambda other: said_of_program(other, size)[1])
    return facts, findings


def said_of_program(trees, size):
    facts, findings = said_by_rules(trees, size)
    if 'other-types' in facts.notes:
        findings = said_with_types(facts, findings, said_by_rules(trees, size, {'given-types': facts.notes['other-types']}))
    return facts, findings


def repairs(facts):
    """Where two definitions have one name, for each of them the program in which it alone has the name: the others with
    another name, and, where it is the name of a whole form, without the others. Each as the names or forms that are new,
    by their place; with the second the lines of the definitions that are gone. And where two modules bring a name, for each."""
    named, twice = {}, facts.notes['two-definitions'] | {name for name in written_islands(facts.top) if written_islands(facts.top).count(name) > 1}
    for name, atom in ([(b.name, node.items[1]) for node, b in facts.notes.get('defop-names', [])] + [(n.text, n) for n, *_ in type_names_of(facts)]
                       + [(m.items[0].text, m.items[0]) for m in methods_of(facts)] + [(text_of(d.items[1]), d.items[1]) for d in definitions(facts.top, 'defisland')]):
        named.setdefault(name, {})[atom.path] = atom
    fresh = 'q' + 'q' * sum(len(a.text) for tree in facts.top for a in atoms(tree))      # longer than any name, so nothing has it, nor does a name with it
    for one, places in [(one, places) for name, places in named.items() if name in twice for one in places]:
        others = {fresh + 'q' * k: atom for k, atom in enumerate(atom for path, atom in places.items() if path != one)}      # each a name of its own
        forms = [facts.top[atom.path[0]] for atom in others.values()]
        yield {atom.path: replace(atom, text=atom.text + new) for new, atom in others.items()}, (
            {form.path: placed(read(f'(defop {new} [] -> Int 1)')[0], form.path) for new, form in zip(others, forms)},
            {line for form in forms for line in range(form.line, max(a.line for a in atoms(form)) + 1)}) if all(len(atom.path) == 2 for atom in others.values()) else None
    yield from ((words, None) for words in brought_by_one(facts))


def with_these(facts, new):
    """The program with other forms and names at these places."""
    def there(node):
        return new[node.path] if node.path in new else replace(node, items=tuple(there(i) for i in node.items)) if isinstance(node, Seq) else node
    trees = Program(there(tree) for tree in facts.top)
    trees.modules = facts.modules and replace(facts.modules, forced=[said for said in facts.modules.forced if said[1][:1] not in new])
    return trees


def check_text(text, size=None):
    if len(versions(text)) > 1:
        written_script(text, first_read(text))            # in a block with lines ;; === a script says only what the computer does (68-lag) and what a Stored held before (STORE-34)
        return check_versions(text, size)
    try:
        trees = read(text)
    except ReadError as stop:
        return [Finding('E-READ-01', stop.line, str(stop))], []
    except Unspecified as stop:                           # reading itself stops at an open question or a box
        return [], [str(stop)]
    written_script(text, trees)                           # the lines of a script are written as ADR-0091 says
    return check(trees, size)


def first_read(text):
    """The first version of a block, whose names its script knows; () where it cannot be read."""
    try:
        return read(versions(text)[0].text)
    except (ReadError, Unspecified):
        return ()


def check_versions(text, size=None):
    """A block with lines ;; ===: each version checked on its own with the lines of the block, what is checked between two
    versions (ADR-0076), and the hints of each, seen from the version that runs (SWAP-44)."""
    texts = list(dict.fromkeys(v.text for v in versions(text)))
    seen = [check_text(t, size) for t in texts]
    between = [f for before, after in zip(texts, texts[1:]) for check_between in BETWEEN for f in check_between(before, after)]
    return (sorted([f for findings, _ in seen for f in findings] + between + hints_of_block(text, size), key=lambda f: (f.line, f.code)),
            [q for _, undetermined in seen for q in undetermined])
```

Ein Drehbuch, das nicht so geschrieben ist, wie [[ADR-0091]] es sagt, lehnt schon die Prüfung ab, in einem Block mit Trennzeilen wie in einem ohne ([[72-sources]]):

```pycon
>>> check_text('1\n;; @ 1 nirgends 1.0')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: nirgends ist kein Gerät, keine Island, kein Control und kein Trigger des Programms
>>> check_text('(Control c :default 0.0)\n(control c)\n;; === swap 2\n(control c)\n;; @ 1 c 0.5')
Traceback (most recent call last):
    ...
ValueError: Zeile 5: ein Drehbuch steht nicht in einem Block mit Trennzeilen
```

Nur was der Rechner und die Bildschirme tun, steht auch dort ([[LAG-27]], [[LAG-28]], [[LAG-34]]), mit den Namen der ersten Fassung; lässt sich die nicht lesen, sagt das der Befund:

```pycon
>>> check_text('1\n;; @ 2 :stands 0\n;; === swap 2\n2')
Traceback (most recent call last):
    ...
ValueError: Zeile 2: 0 ist keine Zahl über 0
>>> check_text('(+ 1\n;; @ 2 :stands 0.5\n;; === swap 2\n2')
([Finding(code='E-READ-01', line=1, text='( wird nicht geschlossen')], [])
```

```pycon
>>> check_text('(let [a 1 a 2] a)')
([Finding(code='E-NAME-02', line=1, text="Name 'a' wird im selben let zweimal gebunden")], [])
>>> check_text('(let [a 1] a)')
([], [])
>>> check_text('(+ 1 [2 3)')
([Finding(code='E-READ-01', line=1, text='[ aus Zeile 1 endet mit )')], [])
>>> check_text('(+ 1\n {:a 2')
([Finding(code='E-READ-01', line=2, text='{ wird nicht geschlossen')], [])
>>> check_text('(f \ue000)')
([], ['unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1'])
```

Ein Loch, das nur das erste `h` erreicht, kann `main` noch eine Größe geben ([[RASTER-17]]), wenn der Aufruf dieses `h` meint. Ruft `main` keines von beiden, bleibt der Befund bei jeder Reparatur:

```pycon
>>> h = '(defop g [] -> Float _)\n(defop h [] -> Float (g))\n(defop h [] -> Float 1.0)\n'
>>> [f.code for f in check_text(h + '(let [a (generate (rel 1.0) (fn [p] 1.0))] (h))')[0]]
['E-NAME-02']
>>> [f.code for f in check_text(h + '(let [a (generate (rel 1.0) (fn [p] 1.0))] 1)')[0]]
['E-NAME-02', 'E-GROESSE-02']
```

Ein Programm braucht kein einziges Wort; auch dann fragt er, ob zwei Definitionen einen Namen haben:

```fuga finding=E-TYP-01@1
[]
```

```fuga finding=E-TYP-01@1
{}
```

```fuga finding=E-TYP-01@1
[[]]
```

Eine Regel kann in derselben Zeile mehr als einen Befund geben, hier für einen Startwert in einem Startwert: Die Zelle von `c` liegt in zwei Startwerten, und jeder bekommt seinen Befund ([[PREV-06]], [[PURE-09]], [[ADR-0069]]):

```pycon
>>> check_text('(let [a (prev a (let [b (prev b (let [c (prev c 0)] c))] b))] a)')
([Finding(code='E-REIN-05', line=1, text="der Startwert hat eigenen Zustand: die Zelle von 'b' liegt in ihm"), Finding(code='E-REIN-05', line=1, text="der Startwert hat eigenen Zustand: die Zelle von 'c' liegt in ihm; Stelle 1 von 2, an der Form in Zeile 1"), Finding(code='E-REIN-05', line=1, text="der Startwert hat eigenen Zustand: die Zelle von 'c' liegt in ihm; Stelle 2 von 2, an der Form in Zeile 1")], [])
```

Was an einem Programm noch unfertig ist, ist kein Befund. `check` führt es daneben auf ([[HOLE-02]]):

```python
def beside_the_findings(text, told):
    """What told says of a program, or of the versions of a block with lines ;; ===: (line, what), in the order of the lines."""
    found = []
    for t in dict.fromkeys(v.text for v in versions(text)):
        try:
            found += told(read(t))
        except (ReadError, Unspecified):                  # check_text says it
            pass
    return sorted(found)


def unfinished_text(text):
    return beside_the_findings(text, unfinished_in)
```

```pycon
>>> unfinished_text('(let [a 1]\n  (+ a _))')
[(2, '_, erwartet: Int')]
```

Neben einem bekannten Typ hat das Loch den seinen ([[TYPE-34]]), im Zweig eines `if` oder `match`, im Startwert eines `prev` und in den Schritten eines Ablaufs:

```pycon
>>> unfinished_text('(if true 1 _)')
[(1, '_, erwartet: Int')]
>>> unfinished_text('(match (Some 1) ((Some y) _) ((None) "x"))')
[(1, '_, erwartet: String')]
>>> unfinished_text('(let [x (prev [1.5] _)] x)')
[(1, '_, erwartet: (List Float)')]
>>> unfinished_text('(sequence (stay _ :for 0.1) (stay true))')
[(1, '_, erwartet: Bool')]
>>> unfinished_text('(match (Some (Some 1)) ((None) 1))')
[(1, 'einem match fehlt (Some _)')]
```

Ebenso kein Befund ist, dass ein `defop` scheitern kann ([[FAIL-34]]); auch das zeigt `check` daneben, mit dem, woran es liegt:

```python
def can_fail_text(text):
    return beside_the_findings(text, lambda trees: can_fail(gather(trees)))
```

```pycon
>>> can_fail_text('(defop zweites [(xs (List Int))] -> Int\n  (at! xs 1))\n(defop ruhig [(xs (List Int))] -> Int (try (zweites xs) :else 0))\n(ruhig [1])')
[(1, 'zweites: at! in Zeile 2')]
```

## Laufen lassen

Gerechnet wird nur, was der Prüfer ohne Fehler durchlässt und wozu er ein Urteil hat. Von jedem Tick sieht das Werkzeug den Wert von `main` und die Folge seiner Wirkungen (P1 in [[ADR-0041]]); ein Beispiel nennt sie mit `value=` und `effects=` ([[ADR-0057]]).

```python
class Rejected(Exception):
    """The checker reports an error; the program has no meaning."""


def run_text(text, ticks, size=None):
    findings, undetermined = check_text(text, size)
    errors = [f for f in findings if is_error(f)]
    if errors:
        raise Rejected(', '.join(f.code for f in errors))
    if undetermined:
        question, _, what = undetermined[0].partition(': ')
        raise Unspecified(question, what)
    try:
        return run_session(text, ticks, size)
    except RecursionError:                                # the stack of Python ends before the limit of PURE-59
        not_modelled('depth', 'zu viele Aufrufe ineinander')
```

```pycon
>>> run_text('(let [n (+ (prev n 0) 1)] n)', 4)
[(1, []), (2, []), (3, []), (4, [])]
>>> run_text('(let [a (+ a 1)] a)', 1)
Traceback (most recent call last):
    ...
Rejected: E-KAUSAL-01
>>> run_text('(no-such-op 3)', 1)
Traceback (most recent call last):
    ...
Unspecified: library: Operator no-such-op in Zeile 1
```
