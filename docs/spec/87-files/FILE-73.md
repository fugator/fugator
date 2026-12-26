---
type: rule
id: FILE-73
title: "Der Pfad steht im Text"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-FORM-03
---
# FILE-73 Der Pfad steht im Text

> Hinter `:file` und `:folder` steht ein `String` im Text; anderes ist `E-FORM-03`.

Satz N73 zu P18 ([[ADR-0133]]). Der Host lädt die Dateien, bevor das Programm rechnet.

```fuga finding=E-FORM-03@1
(Images b :folder (str "fo" "tos") :watch true)
(count b)
```

```fuga finding=E-FORM-03@1
(Video film :file wal.mp4)
(ok? film)
```

Auch kein Ausdruck mit einem Loch, denn der wird kein String im Text ([[FIND-18]]); ein Loch allein kann noch einer werden ([[HOLE-05]]):

```fuga finding=E-FORM-03@1
(Video film :file (if _ "wal.mp4" "hai.mp4"))
(ok? film)
```

```fuga clean open=holes unfinished=1
(Video film :file _)
(ok? film)
```

Ein `_` als Muster ist kein Loch:

```fuga finding=E-FORM-03@1
(Sound s :file (match 1 (_ "a.wav")))
(ok? s)
```

Welches Bild aus einem Ordner gemeint ist, darf das Programm rechnen ([[FILE-34]], [[FILE-35]]):

```pycon
>>> pictures('''(Images b :folder "fotos/" :watch true)
... (texture b (str "a" ".jpg"))
... ;; @ 0 b (Images :size 1 1 :names "b.jpg" "a.jpg")''', 1)
[1.0]
```

```fuga clean value=0
(Images b :folder "fotos/" :watch true)
(count b)
```

## Modell

```python
@rule('FILE-73')
def path_not_written(facts):
    for tree in declared(facts, *FILES):
        for word in PATHS:
            written = option(read_parts(tree, 1)[1], word)
            if written is not None and not is_string(written) and not with_hole(written):
                yield Finding('E-FORM-03', tree.line, f'hinter {word} steht {text_of(written)}, kein String im Text')
```
