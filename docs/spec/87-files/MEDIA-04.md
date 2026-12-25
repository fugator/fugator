---
type: rule
id: MEDIA-04
title: "Kein letzter Inhalt von Bildern, Filmen und Ton"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-04 Kein letzter Inhalt von Bildern, Filmen und Ton

> Von einem `Image`, `Images`, `Video` oder `Sound` hebt der Host nichts für den nächsten Start auf; was sich dann nicht lesen lässt, ist nicht da.

Satz 4 von [[ADR-0165]]. Anders als bei einer `File` ([[FILE-47]]) gilt nach dem Neustart also, was für ein fehlendes Bild gilt ([[FILE-24]]): Es ist durchsichtig oder zeigt `:else`, `(ok? finale)` ist falsch, und der Host nennt die Datei ([[FILE-72]]). Eine Tabelle, die jemand jeden Tag anfasst, ist oft halb fertig; ein Film wird selten getauscht, und eine Kopie wäre so groß wie er. Abends stand überall `alt`, und am Morgen ist jede Datei kaputt:

```pycon
>>> [at_start(True, None, kept_for_the_next_start(kind, 'alt'), 'nichts') for kind in ('File', 'Image', 'Images', 'Video', 'Sound')]
['alt', 'nichts', 'nichts', 'nichts', 'nichts']
```

```pycon
>>> pictures('''(Video finale :file "finale.mp4" :watch true)
... (texture finale (seconds 1.0))
... ;; @ 0 finale :unreadable
... ;; @ 4 finale (Video :fps 25 :duration 4.0 :size 1 1)''', 4)
[None, None, None, 25.0]
```

Ob der Film da ist, sieht das Programm, und hinter `:else` steht, was es dann zeigt:

```pycon
>>> kaputt = '''(Video finale :file "finale.mp4" :watch true)
... (texture finale (seconds 1.0) :else (generate (rel 1.0) (fn [p] (rgb 0.5 0.5 0.5))))
... ;; @ 0 finale :unreadable'''
>>> pictures(kaputt, 2)
[0.5, 0.5]
```

```fuga clean value=false
(Video finale :file "finale.mp4")
(ok? finale)
;; @ 0 finale :unreadable
```

In einem Ordner ist das einzelne Bild nicht da, das sich nicht lesen lässt, und die übrigen stehen da ([[FILE-32]]):

```fuga clean value=1
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg" :unreadable "b.jpg")
```

Solange das Programm läuft, bleibt der alte Inhalt stehen, wenn sich ein neuer nicht lesen lässt ([[FILE-24]]).

## Modell

```python
def kept_for_the_next_start(kind, content):
    """What the host keeps of the content of a source for the next start; None for nothing."""
    return content if kind == 'File' else None
```
