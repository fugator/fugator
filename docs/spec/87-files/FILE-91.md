---
type: rule
id: FILE-91
title: "Ein Name, der aus dem Ordner führt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-91 Ein Name, der aus dem Ordner führt

> Ein Name mit `..` und ein absoluter ist `(Err …)`, und nichts ist geschrieben.

Satz N91 zu P17 ([[ADR-0133]]). Zu W7. Wie bei den Pfaden der Quellen ([[FILE-74]]):

```pycon
>>> written({}, 'fotos', WriteText('../a.txt', 'x'))
({}, Case(name='Err', payload=('../a.txt liegt nicht im Ordner',)))
>>> [written({}, 'fotos', WriteText(name, 'x'))[0] for name in ('/a.txt', 'C:/a.txt', 'b/../../a.txt')]
[{}, {}, {}]
```

Der Prüfer sagt dazu nichts, auch wo der Name im Programm steht:

```fuga clean value=WriteText["../a.txt"|"x"]
(let [w (WriteText "../a.txt" "x")] w)
```

## Modell

```python
def not_written(message):
    """Why the host writes nothing for this message, whatever the disk holds; None where it writes."""
    if leaves_the_project(message.name):
        return f'{message.name} liegt nicht im Ordner'
    if message.kind == 'WriteImage' and not message.name.endswith('.png'):                  # FILE-94
        return f'{message.name} endet nicht auf .png'
    return None
```
