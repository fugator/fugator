---
type: rule
id: FILE-75
title: "Groß und klein in einem Pfad"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-75 Groß und klein in einem Pfad

> In einem Pfad zählen Groß- und Kleinbuchstaben auf jedem System.

Satz N75 zu P18 ([[ADR-0133]]). Zu P18. Sonst liefe unter Windows, was auf dem Rechner im Museum fehlt. Liegt `fotos/` da und steht `"Fotos/"` im Programm, fehlt der Ordner:

```pycon
>>> [is_there(path, ['fotos/b.jpg', 'wal.mp4']) for path in ('fotos/', 'fotos', 'fotos/b.jpg', 'wal.mp4')]
[True, True, True, True]
>>> [is_there(path, ['fotos/b.jpg', 'wal.mp4']) for path in ('Fotos/', 'foto', 'fotos/B.jpg', 'WAL.mp4')]
[False, False, False, False]
```

## Modell

```python
def is_there(path, there):
    """Is there a file with this path, or a folder with this name in which one lies?"""
    return any(file == path or file.startswith(path.rstrip('/') + '/') for file in there)
```
