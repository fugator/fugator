---
type: rule
id: FILE-88
title: "Einen Text oder ein Bild schreiben"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-88 Einen Text oder ein Bild schreiben

> `(Folder f :folder pfad)` nimmt `(WriteImage name bild)` und `(WriteText name text)` und schreibt sie unter diesem Namen in den Ordner.

Satz N88 zu W7 ([[ADR-0133]]). Was gesendet wird, ist ein Wert der Bibliothek, ein `WriteText` oder ein `WriteImage`, wie eine `OscMessage` ([[DEVICE-91]]):

```fuga clean value=() effects=WriteText["a.txt"|"x"]->fotos
(Folder fotos :folder "fotos/")
(send (WriteText "a.txt" "x") -> fotos)
```

```fuga clean value=() effects=WriteImage["bild-1.png"|2x1[0.25;0.75]]->fotos size=2x1
(Folder fotos :folder "fotos/")
(let [bild (generate (rel 1.0) (fn [p] p.uv.x)) n 1]
  (send (WriteImage (format "bild-{}.png" n) bild) -> fotos))
```

Wie jeder Wert steht er in einem Ausdruck; auf oberster Ebene wäre die Klammer eine Deklaration ([[TICK-05]]).

```pycon
>>> written({}, 'fotos/', WriteText('a.txt', 'x'))
({'fotos/a.txt': 'x'}, Case(name='Ok', payload=('a.txt',)))
>>> written({}, 'fotos', WriteText('listen/a.txt', 'x'))[0]
{'fotos/listen/a.txt': 'x'}
```

Anderes nimmt ein `Folder` nicht, und als Bild geht, was ein Bild-Ausgang nimmt ([[DEVICE-67]]):

```fuga finding=E-TYP-09@2
(Folder fotos :folder "fotos/")
(send "x" -> fotos)
```

```fuga finding=E-TYP-09@1
(let [w (WriteText "a.txt" 1)] w)
```

```fuga finding=E-TYP-09@1 size=2x1
(let [w (WriteImage 1 (generate (rel 1.0) (fn [p] 1.0)))] w)
```

```fuga finding=E-TYP-09@1
(let [w (WriteImage "a.png" 0.5)] w)
```

```fuga finding=E-AUFRUF-01@1,E-AUFRUF-01@2
(let [a (WriteText "a.txt")
      b (WriteImage "a.png")]
  [a])
```

```fuga clean open=raster-signatures size=2x1
(let [bild (WriteImage "a.png" (reset-when false (generate (rel 1.0) (fn [p] 1))))] bild)
```

Vergleichen lassen sich zwei solche Werte nicht:

```fuga finding=E-TYP-12@1
(= (WriteText "a.txt" "x") (WriteText "a.txt" "x"))
```

```fuga finding=E-TYP-09@2
(let [w (WriteText
          1
          "x")] w)
```

Als Typ stehen beide, wo ein Typ steht:

```fuga clean value=WriteText["a.txt"|""],WriteText["b.txt"|"x"]
(defisland a :tick 60 :out [(w WriteText :init (WriteText "a.txt" ""))]
  (send (WriteText "b.txt" "x") -> w))
(port a w)
```

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(w WriteText :init (WriteText "a.txt" ""))]
  (send "x" -> w))
(port a w)
```

## Modell

```python
@dataclass(frozen=True)
class ToWrite:
    """What a Folder takes: the kind of the message, a name and what is to stand under it."""
    kind: str
    name: str
    content: object

    def __str__(self):
        return f'{self.kind}[{show_value(self.name)}|{show_value(self.content)}]'


def WriteText(name, content):
    return ToWrite('WriteText', name, content)


def WriteImage(name, content):
    return ToWrite('WriteImage', name, content)


def type_to_write(node, t):
    kind = node.items[0].text
    if len(node.items) != 3:
        t.report('E-AUFRUF-01', node.line, f'{kind} hat einen Namen und einen Inhalt')
        return Con(kind)
    name, content = [type_of(a, t) for a in node.items[1:]]
    t.expect(STRING, name, node.items[1].line, f'der Name von {kind}')
    if kind == 'WriteText':
        t.expect(STRING, content, node.items[2].line, 'der Text von WriteText')
    else:
        for_a_picture(None, node.items[2], content, node, t)
    return Con(kind)


def eval_to_write(node, env, run):
    kind, (name, content) = node.items[0].text, [evaluate(a, env, run) for a in node.items[1:]]
    if kind == 'WriteImage' and not is_a_picture(content):
        not_modelled('raster-signatures', f'WriteImage in Zeile {node.line} mit {show_value(content)}')
    return ToWrite(kind, name, content)


WRITES = ('WriteText', 'WriteImage')
MESSAGES['Folder'] = WRITES
for kind in WRITES:
    LIBRARY_TYPES[kind] = Con(kind)
    TYPERS[kind], FORMS[kind] = type_to_write, eval_to_write
    HOLDS[kind] = lambda value, args, holds, kind=kind: isinstance(value, ToWrite) and value.kind == kind
library_calls(*WRITES)


def written(files, folder, message, fault=None):
    """The files after a message to a Folder, and its event in results; a fault is why the host could not write."""
    fault = not_written(message) or fault
    if fault:
        return files, Case('Err', (fault,))
    return {**files, plain_path(f'{folder}/{message.name}'): message.content}, Case('Ok', (message.name,))
```
