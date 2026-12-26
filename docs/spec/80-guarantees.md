---
type: chapter
title: "Zusagen und Annahmen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[71-incremental]]"
---
# Zusagen und Annahmen

Eine Zusage ist ein Satz über alle Programme oder alle Abläufe. Sie kann scheitern, obwohl jede Regel für sich stimmt. Hier steht zu jeder der Satz und eine Funktion, die an einem einzelnen Fall sagt, ob er hält. Die Fälle legen die Treiber unter `model/drivers/` vor: alle kleinen, oder zufällige.

Eine Annahme ist ein Satz über das, was außerhalb der Regeln liegt: fremder Code, Rechner, GPU. Aus den Regeln lässt sie sich nicht zeigen; jemand löst sie ein, und sie wird gemessen. Jede Zusage nennt die Annahmen, auf denen sie ruht.

## Annahmen

![[AN-01]]

![[AN-02]]

![[AN-03]]

## Zusagen

![[ZS-10]]

![[ZS-19]]

![[ZS-25]]

## Zusagen über ganze Programme

Manche Zusagen vergleichen zwei Programme: eines, das ein Ausdruck `p` ist, und eines, in dem eine Form um `p` steht. Solche Zusagen sprechen über ganze Programme (`'program'`, [[ADR-0048]]). Ihre Funktion bekommt `p` und eine Funktion, die ein Programm beurteilt, in dem `p` oder ein anderer Ausdruck an dieser Stelle steht; eine Definition vor `p` bleibt davor stehen. Ein Urteil ist ein Paar: die Codes der Befunde des Prüfers, oder `None`, wo er anhält, und die Werte der ersten vier Ticks, oder `None`, wo das Programm einen Fehler hat oder das Modell beim Rechnen anhält. Der Treiber `small.py` legt diesen Zusagen jedes kleine Programm vor, das einen Fehler oder Werte bekommt.

Die Funktion gibt `True`, wo der Fall hält, `False`, wo er nicht hält, und `None`, wo sie nicht vergleicht: wo ihr Satz über `p` nichts sagt, oder wo das Modell nicht sagt, was zu vergleichen wäre. `check` zählt diese Fälle für sich. Eine Zusage, die keinen ihrer Fälle vergleicht, scheitert wie eine, der kein Treiber einen Fall vorlegt.

Was "dieselben Werte und Fehler" heißt, schlägt [[ADR-0049]] vor: "Zwei Programme geben dieselben Werte und Fehler, wenn ihre Fehler dieselben Codes haben, gleich wie oft jeder vorkommt, und sie, wo keines einen Fehler hat, in jedem Tick denselben Wert geben; Befunde, die keine Fehler sind, zählen nicht." Fehler sind die Befunde, deren Code mit `E-` beginnt ([[00-foundations]]). `same` vergleicht erst die Fehler und nur, wo keines der beiden Programme einen hat, die Werte, auf das Bit wie bei [[ZS-10]]: `1`, `1.0` und `true` sind drei verschiedene Werte. Hält der Prüfer an einem der beiden Programme an, vergleicht `same` nicht, ebenso wenig, wo keines einen Fehler hat und das Modell eines der beiden nicht zu Ende rechnet. Hat aber eines einen Fehler und das andere keinen, unterscheiden sie sich, auch wenn das Modell das andere nicht zu Ende rechnet: Dessen Prüfer hat ohne Fehler und ohne Halt zu Ende gelesen.

```python
def same(seen, got):
    """Whether two programs give the same values and errors; None where the model does not tell."""
    (codes, values), (other_codes, other_values) = seen, got
    if codes is None or other_codes is None:
        return None
    errors, other_errors = ({code for code in found if code.startswith('E-')} for found in (codes, other_codes))
    if errors or other_errors:
        return errors == other_errors
    if values is None or other_values is None:
        return None
    return repr(values) == repr(other_values)
```

Derselbe Kreis, ob einmal oder zweimal gemeldet, und derselbe Zähler; Befunde, die keine Fehler sind, zählen weder neben einem Fehler noch neben Werten:

```pycon
>>> circle, counter = (('E-KAUSAL-01',), None), ((), (1, 2, 3, 4))
>>> same(circle, (('E-KAUSAL-01', 'E-KAUSAL-01'), None)), same(counter, ((), (1, 2, 3, 4)))
(True, True)
>>> same(circle, (('E-KAUSAL-01', 'W-ZUSTAND-03'), None)), same(counter, (('W-ZUSTAND-03',), (1, 2, 3, 4)))
(True, True)
```

Ein anderer Fehler, ein Fehler, der fehlt, obwohl das Modell das andere Programm nicht zu Ende rechnet, und ein Wert anderer Art sind Unterschiede:

```pycon
>>> circle, counter = (('E-KAUSAL-01',), None), ((), (1, 2, 3, 4))
>>> same(circle, (('E-KAUSAL-02',), None)), same(circle, ((), None)), same(counter, ((), (1, 2, 3, 4.0)))
(False, False, False)
```

Nicht verglichen wird, wo der Prüfer an einem der beiden anhält, und wo keines einen Fehler hat und das Modell eines nicht zu Ende rechnet:

```pycon
>>> circle, counter = (('E-KAUSAL-01',), None), ((), (1, 2, 3, 4))
>>> same(circle, (None, None)), same((None, None), counter), same(counter, ((), None))
(None, None, None)
```

Ob ein Name in `p` vorkommt, sagt ein Blatt von `p`, das so heißt. Ob `p` ein Ausdruck ist und keine Definition, sagt [[TICK-03]]; Deklarationen ([[TICK-05]]) kennt das Modell nicht, an ihnen hält es an. Ob `p` eine Funktion liefert, wovon [[ZS-20]], [[ZS-21]] und [[ZS-23]] es ausnehmen ([[ADR-0063]], F5), sagt der Typ, den der Prüfer der Typen dem Wert von `main` gibt ([[54-types]]); eine Definition vor `p` kennt er dabei nicht, und ein Name, den sie brächte, hat hier keinen Typ. `wrapped` vergleicht `p` mit `p` in einer Form; hält der Prüfer schon an `p` an, gibt es nichts zu vergleichen, und die Form wird gar nicht erst beurteilt. Ruft das Programm irgendwo `random`, `random2`, `random3` oder `new-id` auf, vergleicht es nicht: Die fünf Gesetze nehmen diese Aufrufe aus, auch über etwas, das `p` aufruft, und jede Hülle verschiebt ihre Aufrufstelle ([[RAND-02]]).

```python
def occurs(name, text):
    """Whether a leaf of the program is this name."""
    def leaves(node):
        return (node.text,) if isinstance(node, Atom) else tuple(t for item in node.items for t in leaves(item))
    return any(name in leaves(tree) for tree in read(text))


def expression(text):
    """Whether the program is an expression and no definition."""
    return bool(expressions(read(text)))


def gives_function(text):
    """Whether the expression gives a function, by the type the checker of types finds for the value of main."""
    typ = resolved(typing(gather(read(text))).main)
    return isinstance(typ, Con) and typ.name == 'Fn'


SITE_BOUND = ('random', 'random2', 'random3', 'new-id')       # calls that hang on their call site (RAND-02)


def site_bound(text):
    """Whether the program calls random or new-id anywhere, which the laws leave out."""
    def calls(node):
        return isinstance(node, Seq) and (is_call(node) and node.items[0].text in SITE_BOUND or any(calls(i) for i in node.items))
    return any(calls(tree) for tree in read(text))


def wrapped(text, judge, form):
    """Whether the program gives the same values and errors with its expression in the form; None where it is a
    definition, calls random or new-id or the checker stops at it, and where same() does not tell."""
    if not expression(text) or site_bound(text) or judge(text)[0] is None:
        return None
    return same(judge(text), judge(form.format(text)))
```

```pycon
>>> occurs('w', '(let [w 1] w)'), occurs('w', '(let [x 1] (+ x 1))')
(True, False)
>>> expression('(+ 1 2)'), expression('(defop g [] -> Int 1)')
(True, False)
>>> site_bound('(let [f (fn [] (new-id))] 1)'), site_bound('(hash-float 1)')
(True, False)
>>> gives_function('(fn [x] (* x 2.0))'), gives_function('(let [f (fn [x] (* x 2.0))] (f 1.0))'), gives_function('[(fn [x] x)]')
(True, False, False)
```

![[ZS-20]]

![[ZS-21]]

![[ZS-22]]

![[ZS-23]]

![[ZS-24]]

Eine Hülle dieser Art hat auch das Fangen: Wer einen Fehler fängt und unverändert weiterreicht, ändert nichts ([[88-failure]]).

![[ZS-31]]

## Zusagen über Swap und Neustart

Vier Zusagen sprechen über Läufe mit einem Swap oder einem Neustart ([[65-stored]], [[69-swap]]), alle aus N1 ([[ADR-0074]], Z6). Auch sie sprechen über ganze Programme: Das Programm, das ihre Funktion beurteilen lässt, ist ein Block mit Zeilen `;; === swap k` oder `;; === restart k`, und eine Definition vor `p` steht vor jeder Fassung ([[ADR-0076]]). Sie vergleichen nur, wo das Modell `p` Werte gibt: Ein Programm mit einem Fehler läuft nicht und hat keinen Zustand, den ein Swap oder Neustart ändern könnte.

![[ZS-26]]

![[ZS-27]]

![[ZS-28]]

![[ZS-29]]

## Gehalten gleich

Ob die Runtime etwas stehen lässt oder neu rechnet, ändert nichts, was ein Programm gibt ([[71-incremental]]). Auch diese Zusage spricht über ganze Programme: Ihre Funktion rechnet `p` selbst zweimal, einmal alles und einmal mit dem, was stehen bleibt; das Urteil, das sie bekommt, sagt ihr nur, ob das Modell `p` Werte gibt.

![[ZS-30]]

## Endlich

NaN und Unendlich gibt es nur innerhalb eines Ticks ([[98-finite]]).

![[ZS-32]]
