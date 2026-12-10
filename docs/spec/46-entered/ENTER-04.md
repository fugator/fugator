---
type: rule
id: ENTER-04
title: "Das Bit"
status: proposed
source: "kern 4.4 Nr. 5 (E7)"
---
# ENTER-04 Das Bit

> Das Bit ist Zustand des umgebenden Kontexts.

Das Bit eines Kontexts hält, ob er bei der vorigen Aktivierung des umgebenden Kontexts aktiv war; daraus liest [[ENTER-01]]. Es gehört nicht dem Kontext selbst, denn es muss sich auch in den Ticks ändern, in denen er nicht läuft (Beispiel mit der Pause in ENTER-01). Als Zustand des umgebenden Kontexts läuft es mit diesem und friert mit ihm ein ([[PREV-03]]).

Im Beispiel pausiert der äußere Zweig im dritten Tick, und mit ihm das Bit des inneren. Bei der vorigen Aktivierung des äußeren Zweigs, im zweiten Tick, war der innere aktiv; im vierten Tick ist deshalb kein Eintritt:

```fuga clean value=true,false,false,false
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (if an
      (if true (entered?) false)
      false))
```

Gehörte das Bit der obersten Ebene und hielte es den vorigen Tick fest, ergäbe sich im vierten Tick `true`.

Ein Startwert hat keinen eigenen Zustand ([[PREV-06]]). Er darf `(entered?)` trotzdem lesen, wenn dessen Kontext außerhalb des Startwerts liegt, denn das Bit gehört diesem Kontext. `(entered?)` zählt zu dem, was jeder Operator lesen darf (kern 3 Nr. 8), und dem Startwert erlaubt kern 9.1 das Lesen ausdrücklich. Die Bedingung eines `if` im Startwert ist kein eigener Zweig:

```fuga clean value=true,false,false
(let [a false]
  (prev a (entered?)))
```

```fuga clean value=2,0,0
(let [a 0]
  (prev a (+ 1 (if (entered?) 1 2))))
```

Steht `(entered?)` in einem eigenen Zweig des Startwerts, sagt der Text nicht, ob das erlaubt ist ([[NR-19]]).

## Modell

Ein `if` läuft in seinem Kontext und schreibt dabei das Bit jedes seiner Zweige: wahr für den, der läuft, falsch für den anderen. Läuft der umgebende Kontext nicht, läuft das `if` nicht, und die Bits halten, was sie halten; im Körper eines `every-when` ebenso, solange der Körper nicht läuft ([[ENTER-10]]). Wo der Kontext eines `(entered?)` ein Zweig im Startwert eines `prev` ist, hält das Modell an.

```python
def note_branches(node, branch, run):
    for b in node.items[2:]:
        run.fresh[(b.path, ENTRY)] = b is branch


BRANCHING.append(note_branches)


def branch_between(start, node):
    """Does the way from this expression down to the node go into a branch of an if?"""
    here = start
    for k in node.path[len(start.path):]:
        if is_call(here) and here.items[0].text == 'if' and k >= 2:
            return True
        here = here.items[k]
    return False


@rule('ENTER-04')
def own_branch_in_start(facts):
    for node in facts.notes.get('entered', []):
        for p in facts.notes.get('prevs', []):
            if in_start_of(node.path, p) and branch_between(p.start, node):
                open_question('NR-19', f'(entered?) in Zeile {node.line} steht in einem eigenen Zweig des Startwerts von prev in Zeile {p.line}')
    return []
```
