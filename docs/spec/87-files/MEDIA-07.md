---
type: rule
id: MEDIA-07
title: "Ein Bild in einer Island ohne Größe"
status: proposed
decisions:
  - "[[ADR-0180]]"
diagnostic: E-GROESSE-02
---
# MEDIA-07 Ein Bild in einer Island ohne Größe

> Liest eine Island ohne Bezugsgröße mit `texture` eine Spur oder eine Quelle, die kein `:size :original` hat, ist es `E-GROESSE-02`.

Satz N9, Antwort 1 auf [[NR-246]] ([[ADR-0180]], ohne Karte). Ein solches Bild hat die Bezugsgröße der Island ([[FILE-26]], [[LINE-31]]), und die gibt es hier nicht. So ist es schon an einem `(rel k)` ([[RASTER-17]]) und an einem `draw` ohne `:size` ([[DRAW-22]]). Man schreibt `:size` an die Island oder `:size :original` an die Quelle:

```fuga finding=E-GROESSE-02@2
(Video film :file "wal.mp4")
(sample (texture film) (vec2 0.5 0.5))
```

```fuga clean value=2x2 size=2x2
(Video film :file "wal.mp4")
(size-of (texture film))
```

```fuga clean value=4x1
(Image logo :file "logo.png" :size :original)
(size-of (texture logo))
;; @ 0 logo (Image :size 4 1)
```

```fuga finding=E-GROESSE-02@2
(Images bilder :folder "fotos/" :watch true)
(size-of (texture bilder 0))
```

Ein `:else` steht nur dort, wo die Datei fehlt; ist sie da, braucht das Bild die Größe doch ([[FILE-24]]):

```fuga finding=E-GROESSE-02@2
(Image logo :file "logo.png")
(size-of (texture logo :else (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0)))))
```

An einer Spur zählt das `:size` der Quelle nicht ([[LINE-31]]):

```fuga finding=E-GROESSE-02@3
(Image logo :file "logo.png" :size :original)
(Timeline stueck (Track v (Clip logo 0:00)))
(size-of (texture stueck.v (seconds 1.0)))
```

Was weder eine Spur noch ein Bild ist, hat schon seinen eigenen Fehler ([[LINE-28]], [[FILE-76]]):

```fuga finding=E-TIMELINE-02@1
(size-of (texture stueck.v (seconds 1.0)))
```

```fuga finding=E-DATEI-03@2
(Sound gong :file "gong.wav")
(size-of (texture gong))
```

Wie bei [[RASTER-17]] misst die Regel ein `defop` an der Island, die es aufruft, und der Befund steht im `defop`; eines, das niemand aufruft, misst sie nicht ([[RASTER-64]]):

```fuga finding=E-GROESSE-02@2
(Image logo :file "logo.png")
(defop bild [] -> (Texture Color) (texture logo))
(size-of (bild))
```

```fuga clean value=1
(Image logo :file "logo.png")
(defop bild [] -> (Texture Color) (texture logo))
1
```

Steht ein Loch hinter `:size`, kann es noch `:original` werden:

```fuga unfinished=1 open=holes
(Image logo :file "logo.png" :size _)
(size-of (texture logo))
```

## Modell

```python
def without_size(facts):
    """The forms that read a picture of a source without :size (FILE-26); where a hole stands behind :size it may still get one (FIND-17)."""
    for node in (n for tree in facts.top for n in nodes_in(tree) if built_in(n, facts) == 'texture' and reads_a_source(n, facts)):
        name, kind = source_and_kind(node, facts)
        if kind in GIVES['texture'] and all(option(read_parts(d, 1)[1], ':size') is None for d in declared(facts, kind) if given_name(d) == name):
            yield node


AT_THE_ISLAND = [without_size]      # functions(facts) -> the forms whose picture has the reference size of the island (95-timeline)


@rule('MEDIA-07')
def picture_without_size(facts):
    if size_lacks(facts):
        for node in (n for found in AT_THE_ISLAND for n in found(facts)):
            if measured_at_main(node, facts):
                yield Finding('E-GROESSE-02', node.line, f'{text_of(node)} hat die Bezugsgröße der Island, und die fehlt: '
                                                         ':size an der Island, :size :original an der Quelle oder ein Ausgang')
```
