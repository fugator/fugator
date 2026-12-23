---
type: rule
id: FILE-76
title: "Keine Quelle, die das liefert"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-03
---
# FILE-76 Keine Quelle, die das liefert

> Nennt `texture`, `audio`, `file`, `ended?`, `duration` oder `count` keine Deklaration, die das liefert, meldet der Prüfer `E-DATEI-03`.

Satz N76 zu W2 ([[ADR-0133]]). Die Meldung nennt, was es gibt, hier `film`:

```fuga finding=E-DATEI-03@2
(Video film :file "wal.mp4")
(texture flim)
```

```pycon
>>> facts = gather(read('(Video film :file "wal.mp4")\n(Sound gong :file "gong.wav")\n(texture flim)'))
>>> [f.text for f in nothing_to_read(facts)]
['flim liefert nichts für texture; das tut film']
>>> [f.text for f in nothing_to_read(gather(read('(file a)')))]
['a liefert nichts für file']
```

```fuga finding=E-DATEI-03@2
(Images bilder :folder "fotos/" :watch true)
(audio bilder)
```

```fuga finding=E-DATEI-03@2
(Image logo :file "logo.png")
(seconds (duration logo))
```

```fuga finding=E-DATEI-03@2
(Video film :file "wal.mp4")
(+ 1 (count film))
```

```fuga finding=E-DATEI-03@2
(AudioIn mic)
(file mic)
```

`texture` und `count` über einem Bild oder einer Liste bleiben, wie sie sind (oben und [[COLL-18]]). Kann der Name aus einem Modul kommen, das nicht im Programm steht, meldet ihn der Prüfer nicht ([[MOD-52]]), und an einer Deklaration, die er nicht kennt, hält er an:

```fuga finding=E-MODUL-01@1
(use buehne)
(ended? film)
```

```fuga open=library
(Clip film :source "wal.mp4")
(ended? film)
```

```fuga clean value=true
(Sound gong :file "gong.wav")
(= (duration gong) (seconds 1.5))
;; @ 0 gong (Sound :duration 1.5)
```

Was dahinter steht, prüft der Prüfer dann nicht mehr:

```fuga finding=E-DATEI-03@2
(Sound gong :file "gong.wav")
(let [l (list)] (texture gong l))
```

## Modell

```python
@rule('FILE-76')
def nothing_to_read(facts):
    for node in facts.notes.get('file-reads', []):
        head, (name, kind) = node.items[0].text, source_and_kind(node, facts)
        known = declaration_of(name, facts) is None or of_known_kind(name, facts)
        if kind not in GIVES[head] and known and not from_outside(node, name, facts):
            others = ', '.join(given_name(tree) for tree in declared(facts, *GIVES[head]))
            yield Finding('E-DATEI-03', node.line, f'{name} liefert nichts für {head}' + (f'; das tut {others}' if others else ''))
```
