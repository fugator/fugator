---
type: rule
id: ENTER-04
title: "Das Bit"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# ENTER-04 Das Bit

> Ob ein Kontext bei der vorigen Aktivierung seines umgebenden Kontexts aktiv war, hält ein Bit im Zustand des umgebenden Kontexts.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Das Bit ist Zustand des umgebenden Kontexts.“, mit der Quelle kern 4.4 Nr. 5 (E7). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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

Steht `(entered?)` in einem eigenen Zweig des Startwerts, ist das ein Fehler ([[ENTER-09]]).

## Modell

Ein `if` läuft in seinem Kontext und schreibt dabei das Bit jedes seiner Zweige: wahr für den, der läuft, falsch für den anderen. Läuft der umgebende Kontext nicht, läuft das `if` nicht, und die Bits halten, was sie halten; im Körper eines `every-when` ebenso, solange der Körper nicht läuft ([[ENTER-10]]).

```python
def note_branches(node, branch, run):
    for b in node.items[2:]:
        run.fresh[(b.path, ENTRY)] = b is branch


BRANCHING.append(note_branches)
```
