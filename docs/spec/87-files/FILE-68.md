---
type: rule
id: FILE-68
title: "Zu Hause ging es"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: W-HINWEIS-25
---
# FILE-68 Zu Hause ging es

> Steht an einem `File` oder `Images` kein `:watch`, gibt `check` den Hinweis `W-HINWEIS-25`.

Satz N68 zu F6 ([[ADR-0133]]). Zu F6. Zu Hause erscheint das neue Foto, im Museum nicht; der Hinweis sagt es vorher.

```fuga finding=W-HINWEIS-25@1
(Images bilder :folder "fotos/")
(count bilder)
```

```fuga finding=W-HINWEIS-25@1
(File a :file "a.txt" :type String :else "")
(file a)
```

```fuga clean value=0
(Images bilder :folder "fotos/" :watch false)
(count bilder)
```

An einem Film, einem Bild und einem Ton steht er nicht:

```fuga clean value=false
(Video film :file "wal.mp4")
(Image logo :file "logo.png")
(Sound gong :file "gong.wav")
(ok? film)
```

## Modell

```python
@rule('FILE-68')
def watch_not_said(facts):
    for tree in declared(facts, 'File', 'Images'):
        if option(read_parts(tree, 1)[1], ':watch') is None:
            yield Finding('W-HINWEIS-25', tree.line, f'ändert sich {given_name(tree)}, liest es der Host beim Entwickeln neu, in der Show nicht; :watch true oder :watch false sagt, was gilt')
```
