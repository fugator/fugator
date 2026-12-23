---
type: rule
id: FILE-66
title: "Beim Entwickeln liest der Host neu"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-66 Beim Entwickeln liest der Host neu

> In `:develop` und `:rehearsal` liest der Host eine Datei oder einen Ordner neu, wenn sie sich ändern, außer mit `:watch false`.

Satz N66 zu F6 ([[ADR-0133]]). Zu F6, Karte 6 (Antwort A). `None` heißt: ohne `:watch`.

```pycon
>>> [(mode, reads_anew(mode, None), reads_anew(mode, False)) for mode in (':develop', ':rehearsal')]
[(':develop', True, False), (':rehearsal', True, False)]
```

An einer Quelle mit `:watch false` steht darum nur ein Inhalt im Drehbuch:

```pycon
>>> run_session('(File a :file "a.json" :type Int :else 1 :watch false)\n(file a)\n;; @ 0 a 2\n;; @ 2 a 3', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 4: a hat :watch false und wird nicht neu gelesen
>>> run_session('(File a :file "a.json" :type Int :else 1 :watch false)\n(file a)\n;; @ 2 a 2\n;; @ 4 a 3', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 4: a hat :watch false und wird nicht neu gelesen
```

```fuga clean value=1,1,3
(File a :file "a.json" :type Int :else 1 :watch false)
(file a)
;; @ 2 a 3
```

## Modell

```python
def reads_anew(mode, watch):
    """Does the host read a file or a folder again when it changes? watch: what stands behind :watch, None where nothing does."""
    return mode in (':develop', ':rehearsal') if watch is None else watch
```
