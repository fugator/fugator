---
type: rule
id: DEVICE-49
title: "Kein Gerät, nach dem man fragen kann"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-03
---
# DEVICE-49 Kein Gerät, nach dem man fragen kann

> Nennt `ok?` weder ein Gerät noch eine andere Quelle oder `ready?` oder `age` nichts, das etwas liefert, meldet der Prüfer `E-GERAET-03`.

Satz N49 zu P11 ([[ADR-0124]]). Andere Quellen sind Bilder, Filme, Töne und Dateien ([[87-files]]); ein `CsvLog` und ein `Folder`, in die ein Programm schreibt, sind Geräte.

```fuga finding=E-GERAET-03@1
(let [abstand 0.5] (ok? abstand))
```
```fuga finding=E-GERAET-03@2
(Control hell :default 0.5)
(ok? hell)
```
```fuga clean value=false
(Video meer :file "meer.mp4")
(ok? meer)
```
```fuga open=library
(Film meer :file "meer.mp4")
(ok? meer)
```

`ready?` und `age` gibt es nur an einem Gerät und einer Quelle, die etwas liefern:

```fuga clean value=false
(Video meer :file "meer.mp4")
(ready? meer)
```

```fuga finding=E-GERAET-03@2
(AudioOut boxen)
(ready? boxen)
```
```fuga finding=E-GERAET-03@2
(AudioOut boxen)
(seconds (age boxen))
```
```fuga clean value=true
(AudioOut boxen)
(ok? boxen)
```

`ok?` und `ready?` sind `Bool`:

```fuga finding=E-TYP-09@2
(AudioIn mic)
(+ 1 (ok? mic))
```

Eine Lampe ist kein Gerät, das Gerät heißt `licht`; und ein Bild-Ausgang liefert nichts. Was `ok?` an ihm sagt, ist offen (Kasten `output-status` in [[86-devices]]):

```fuga finding=E-GERAET-03@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht.front)
```
```fuga finding=E-GERAET-03@2
(Venue Foyer (Output wand :display 1))
(ready? wand)
```

Auch die `Venue` ist keines:

```fuga finding=E-GERAET-03@2,E-GERAET-03@3
(Venue Foyer (Output wand :display 1))
[(if (ok? Foyer) 1.0 0.0)
 (seconds (age Foyer))]
```

An einer Art, von der kein Satz sagt, in welchem Modul der Bibliothek sie liegt, hält das Modell an und meldet nichts, was an ihr hängt ([[MOD-23]]):

```fuga clean open=library
(use input :as i)
(i/Gpio knopf :pin 17)
(ok? knopf)
```

Kann der Name aus einem Modul kommen, das nicht im Programm steht, meldet ihn der Prüfer nicht ([[MOD-52]]):

```fuga finding=E-MODUL-01@1
(use buehne)
(ok? kamera)
```

## Modell

```python
@rule('DEVICE-49')
def no_status(facts):
    devices = heads_in(facts).devices
    for node in facts.notes.get('status-reads', []):
        head, name = node.items[0].text, node.items[1].text
        if head not in STATUS:                            # TC-10
            continue
        if name in devices:
            if head != 'ok?' and DEVICES[devices[name].items[0].text].delivers is delivers_nothing:
                yield Finding('E-GERAET-03', node.line, f'{name} liefert nichts; {head} gibt es nur an einem Gerät, das etwas liefert')
        elif names_no_device(node, name, facts, head == 'ok?' and venue_unfinished(facts)) and not (head == 'ok?' and is_shown_on(name, facts)):
            yield Finding('E-GERAET-03', node.line, f'{name} ist kein Gerät')


def names_no_device(node, name, facts, unfinished=False):
    """Does this name, which no device has, surely mean none? unfinished: a declaration could still bring it."""
    return (declaration_of(name, facts) is None and not unfinished or of_known_kind(name, facts)) and not from_outside(node, name, facts)
```
