---
type: rule
id: ENTER-08
title: "In einem langsameren Kontext"
status: proposed
source: "kern 4.4 Nr. 3 (E7, E14)"
---
# ENTER-08 In einem langsameren Kontext

> In einem langsameren Kontext gilt der Eintritt bis zur nächsten Aktivierung des Lesers

Der letzte Satz von kern 4.4 Nr. 3, ohne die Klammer mit den Quellen. Ein langsamerer Kontext ist der Körper eines `every-when` (E7: "In einem langsameren Kontext (`every`)"). Ein Kontext im Sinn von [[ENTER-02]] ist er nicht: `(entered?)` in ihm liest den Kontext, in dem das `every-when` steht. E14 sagt für `every-when`: "`(entered?)` ist durchsichtig und gehalten bis zum nächsten Lauf". Der Leser ist der Körper, in dem `(entered?)` steht, und seine Aktivierung ist sein Lauf ([[EVERY-02]]); stehen mehrere `every-when` ineinander, ist es der innerste.

Ein Eintritt in den Kontext gilt also von seinem Tick bis zum nächsten Lauf des Körpers, diesen eingeschlossen, auch wenn der Körper im Tick des Eintritts nicht läuft. Danach gilt er nicht mehr, auch wenn ein Reset im Kontext den Körper später wieder zum ersten Mal laufen lässt ([[EVERY-06]], [[ENTER-07]]). Beim ersten Lauf des Körpers gilt der Eintritt, mit dem der Kontext begann.

Im Beispiel pausiert der Zweig im dritten Tick und tritt im vierten wieder ein. Der Körper läuft im ersten Tick, dann erst wieder im fünften, und dieser Lauf sieht den Eintritt aus dem vierten; im sechsten gilt er nicht mehr. Wer nur den Tick des Laufs ansähe, bekäme im fünften Tick 0:

```fuga clean value=1,1,0,1,5,0
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (if an
      (every-when (< 4 t) (if (entered?) t 0))
      0))
```

Der Eintritt gilt für den Leser, nicht für den Kontext: Zwei `(entered?)` im selben Kontext können im selben Tick Verschiedenes ergeben. Im Beispiel tritt der Zweig im dritten Tick wieder ein. Der Körper läuft erst im vierten und sieht den Eintritt dann noch; das `(entered?)` neben dem `every-when` sieht ihn im vierten Tick nicht mehr. Wäre der Wert für alle Leser im Kontext derselbe, ergäbe sich im vierten Tick 0 oder 11:

```fuga clean value=11,9,11,1,1,1
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (+ (every-when (= t 4) (if (entered?) 1 0))
         (if (entered?) 10 0))
      9))
```

Auf oberster Ebene gibt es nur den Eintritt im ersten Tick ([[ENTER-03]]), und nur der erste Lauf sieht ihn:

```fuga clean value=true,false,false
(every-when true (entered?))
```

Stehen zwei `every-when` ineinander, ist der innere Körper der Leser. Im Beispiel läuft der äußere ab dem vierten Tick in jedem Tick, der innere nur im ersten und im fünften. Sein Lauf im fünften sieht den Eintritt aus dem dritten. Wäre der äußere Körper der Leser, hätte dessen Lauf im vierten Tick den Eintritt verbraucht, und es ergäbe sich 1,0,1,1,0,0:

```fuga clean value=1,0,1,1,5,5
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when (< 3 t)
        (every-when (= t 5) (if (entered?) t 0)))
      0))
```

Ein `reset-when` im Kontext ändert daran nichts ([[ENTER-07]]). Im Beispiel tritt der Zweig im vierten Tick wieder ein; der Körper läuft erst im fünften, im Tick des Resets ([[EVERY-06]]), und sieht den Eintritt noch. Wer den wartenden Eintritt mit dem Reset verwürfe, bekäme 1,1,0,1,0,0:

```fuga clean value=1,1,0,1,5,5
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (if an
      (reset-when (= t 5)
        (every-when false (if (entered?) t 0)))
      0))
```

Auch der Körper eines Elements von `for-each` ist ein Kontext ([[EACH-14]]). Ein Element, das dazukommt, tritt ein, und ein `every-when` in ihm läuft dort zum ersten Mal und sieht den Eintritt; ein Element, das bleibt, tritt nicht ein. Im Beispiel fehlt das Element mit dem Schlüssel 2 im zweiten Tick und kommt im dritten wieder: Es tritt wieder ein, und mit seinem Zustand beginnt auch das `every-when` in ihm von vorn ([[EACH-16]]):

```fuga clean value=[true|true],[false],[false|true],[false|false]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (= t 1) [1] [1 2]) :key x]
    (every-when true (entered?))))
```

Liegt zwischen dem `every-when` und `(entered?)` ein Zweig, ist er der Kontext, und der Satz gilt nicht für ihn; wann dessen Bit sich ändert, sagt [[ENTER-10]]. Steht `(entered?)` im Körper in einem Startwert, den nicht jeder Lauf rechnet, sagt der Text nicht, ob der Lauf oder das Rechnen des Startwerts die Aktivierung des Lesers ist ([[NR-20]]).

## Modell

Jeder Zweig schreibt jeden seiner Eintritte in eine Zelle neben seinem Bit, einen Eintrag für jeden. Bevor der Körper eines `every-when` läuft ([[44-every-when]]), merkt er sich in einer Zelle am Ort seines Kontexts, was in dieser Liste steht. `(entered?)` im Körper sieht einen Eintritt, wenn die Liste jetzt eine andere ist als beim vorigen Lauf ([[ENTER-01]]); fehlt die Zelle, ist es der erste Lauf. Beide Zellen liegen am Ort des Kontexts: Ein Reset um den Kontext löscht sie mit seinem Bit ([[ENTER-06]]), einer im Kontext nicht ([[ENTER-07]]). Die oberste Ebene schreibt keine Liste, denn sie tritt nur im ersten Tick ein. Ein Element von `for-each` schreibt keine: Es tritt nur ein, wenn es neu ist, und dann haben auch die Zellen an seinem Ort neu begonnen ([[EACH-16]]), auch die, in der sich ein Körper die Liste gemerkt hat.

Der innerste Körper um ein `(entered?)` ist der, der gerade läuft und dessen Zelle am Ort des Kontexts der Tick schon geschrieben hat. Die Bedingung eines `every-when` rechnet, bevor er die Zelle schreibt, und liest den Kontext wie jeder Ausdruck außerhalb des Körpers.

Wo `(entered?)` in einem Startwert im Körper eines `every-when` steht, ohne einen Zweig dazwischen, hält das Modell an.

```python
ENTRIES = '(entries)'     # the name of the cell in which a branch lists its entries, one item each; no name in Fuga looks like it


def list_entry(node, branch, run):
    if branch is not None and run.cells.get((branch.path, ENTRY)) is not True:
        run.fresh[(branch.path, ENTRIES)] = run.cells.get((branch.path, ENTRIES), ()) + (branch.path,)


BRANCHING.append(list_entry)


def entries(context, run):
    return run.fresh.get((context, ENTRIES), run.cells.get((context, ENTRIES), ()))


def note_run(node, run):
    context = context_of(node, run)
    run.fresh[(context, (ENTRY, node.path))] = entries(context, run)


RUNNING.append(note_run)


def slower(node, context, run):
    """The innermost every-when between the context and the node whose body runs now; None if there is none."""
    around = [name[1] for place, name in run.fresh
              if place == context and isinstance(name, tuple) and lies_in(node.path, name[1])]
    return max(around, key=len, default=None)


def held(context, body, run):
    """Has the context had an entry since the previous run of this body?"""
    return run.cells.get((context, (ENTRY, body))) != entries(context, run)


@rule('ENTER-08')
def entered_in_slower_start(facts):
    for node in facts.notes.get('entered', []):
        for form in facts.notes.get('every-whens', []):
            if any(lies_in(node.path, e.path) for e in form.items[2:]) and not branch_between(form, node, facts):
                for p in facts.notes.get('prevs', []):
                    if in_start_of(node.path, p) and lies_in(p.place, form.path):
                        open_question('NR-20', f'(entered?) in Zeile {node.line} steht in einem Startwert im Körper des every-when in Zeile {form.line}')
    return []
```
