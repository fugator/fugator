---
type: rule
id: MEDIA-04
title: "Kein letzter Inhalt von Bildern, Filmen und Ton"
status: proposed
decisions:
  - "[[ADR-0165]]"
implementation: "`new_content` in [[72-sources]]"
---
# MEDIA-04 Kein letzter Inhalt von Bildern, Filmen und Ton

> Von einem `Image`, `Images`, `Video` oder `Sound` hebt der Host nichts für den nächsten Start auf; lässt sich die Datei dann nicht lesen, ist die Quelle nicht da.

Satz 4 von [[ADR-0165]]. Anders als bei einer `File` ([[FILE-47]]) gilt nach dem Neustart also, was für ein fehlendes Bild gilt ([[FILE-24]]): Es ist durchsichtig oder zeigt `:else`, und `(ok? finale)` ist falsch. Eine Tabelle, die jemand jeden Tag anfasst, ist oft halb fertig; ein Film wird selten getauscht, und eine Kopie wäre so groß wie er.

```pycon
>>> pictures('''(Video finale :file "finale.mp4" :watch true)
... (texture finale (seconds 1.0))
... ;; @ 0 finale :unreadable
... ;; @ 4 finale (Video :fps 25 :duration 4.0 :size 1 1)''', 4)
[None, None, None, 25.0]
```

```fuga clean value=false,false,false,true
(Sound musik :file "musik.wav" :watch true)
(ok? musik)
;; @ 0 musik :unreadable
;; @ 4 musik (Sound :duration 9.0)
```

Solange das Programm läuft, bleibt der alte Inhalt stehen, wenn sich ein neuer nicht lesen lässt ([[FILE-24]]).
