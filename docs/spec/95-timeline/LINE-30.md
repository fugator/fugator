---
type: rule
id: LINE-30
title: "Woher ein Clip kommt"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-DATEI-03
---
# LINE-30 Woher ein Clip kommt

> Die Quelle eines `Clip` ist der Name eines `Image`, eines `Video` oder eines `Sound`; sonst meldet der Prüfer `E-DATEI-03`.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 2), wie an `texture` und `audio` ([[FILE-76]]). Ein Ordner brauchte eine Stelle darin und fehlt darum:

```fuga finding=E-DATEI-03@4,E-DATEI-03@5,E-DATEI-03@6
(Images bilder :folder "fotos/" :watch true)
(Camera kamera)
(Timeline stueck (Track v
  (Clip bilder 0:00)
  (Clip kamera 0:10)
  (Clip flim 0:20)))
1
```

```fuga clean value=1
(Image titel :file "titel.png")
(Video film :file "wal.mp4")
(Timeline stueck (Track v (Clip film 0:00) (Clip titel 0:10)))
1
```

Ein `fn` an dieser Stelle ist keine Quelle mit einem Namen ([[LINE-40]]). Wer dort einen Operator nennt, erfährt, wie er rechnet:

```pycon
>>> [f.text for f in no_source_of_a_clip(gather(read('(defop welle [(t Duration)] -> Float 1.0)\n(Timeline stueck (Track v (Clip welle 0:00) (Clip flim 0:20)))')))]
['welle ist kein Bild, kein Film und kein Ton; er rechnet als (fn [t] (welle t))', 'flim ist kein Bild, kein Film und kein Ton']
```

In mehreren Modulen meint der Name die Quelle, die das Modul sieht ([[MOD-14]]):

```fuga clean value=Ton[film@1.0]
(module haupt)
(use technik :as t)
(defop film [] -> Float 1.0)
(Timeline stueck (Track v (Clip t/film 0:00)))
(audio stueck.v (seconds (film)))
;; ---
(module technik)
(Video film :file "wal.mp4")
;; @ 0 film (Video :fps 10 :duration 60.0 :size 1 1)
```

```fuga finding=E-NAME-07@3
(module haupt)
(use technik :only [eins])
(Timeline stueck (Track v (Clip film 0:00)))
1
;; ---
(module technik)
(defop eins [] -> Int 1)
(Video film :file "wal.mp4")
```

## Modell

```python
CLIPS = ('Image', 'Video', 'Sound')


@rule('LINE-30')
def no_source_of_a_clip(facts):
    for tree in facts.notes.get('timelines', []):
        for clip in [c for track in named_parts(tree, 'Track') for c in pieces_in(track, 'Clip') if not (is_blank(c.args[0]) or is_call(c.args[0]))]:
            name = clip.args[0].text
            known = declaration_of(name, facts) is None or of_known_kind(name, facts)
            if kind_of(name, facts) not in CLIPS and known and not from_outside(clip.node, name, facts):
                operator = any(is_form(tree, 'defop') and name in map(text_of, tree.items[1:2]) for tree in facts.top)
                yield Finding('E-DATEI-03', clip.node.line, f'{name} ist kein Bild, kein Film und kein Ton' + f'; er rechnet als (fn [t] ({name} t))' * operator)
```
