---
type: rule
id: FILE-47
title: "Beim Start"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-47 Beim Start

> Lässt sich eine Datei beim Start nicht lesen, gilt der letzte Inhalt, der sich lesen ließ; der Host hebt ihn auf.

Satz N47 zu F5 ([[ADR-0133]]). Am Morgen, wenn jemand den Rechner einschaltet, gilt derselbe Stand wie am Abend davor. Das gilt für eine `File`; von einem Bild, einem Film und einem Ton hebt der Host nichts auf ([[MEDIA-04]]). Fehlt die Datei beim Start, gilt `:else`, denn wer sie wegnimmt, will ihren Inhalt nicht mehr:

```pycon
>>> at_start(True, 'neu', 'alt', 'else'), at_start(True, None, 'alt', 'else')
('neu', 'alt')
>>> at_start(True, None, None, 'else'), at_start(False, None, 'alt', 'else')
('else', 'else')
```

Ein Drehbuch beginnt ohne einen Inhalt, den der Host aufgehoben hat:

```fuga clean value=1,1,1,2
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(file zahl)
;; @ 0 zahl :unreadable
;; @ 4 zahl 2
```

## Modell

```python
def at_start(there, content, kept, otherwise):
    """What a File gives when the host starts. content: what stands in its file, None where it cannot be read; kept:
    the last content that could be read before the start, None where there was none."""
    if not there:
        return otherwise
    return next((value for value in (content, kept) if value is not None), otherwise)
```
