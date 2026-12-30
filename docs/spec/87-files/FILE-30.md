---
type: rule
id: FILE-30
title: "Wie viele Bilder"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-30 Wie viele Bilder

> `(count bs)` ist die Zahl der Bilder eines `Images`.

Satz N30 zu P10 ([[ADR-0133]]).

```fuga clean value=2
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "b.jpg" "a.jpg")
```

Kommt ein Foto dazu, zählt es, sobald der neue Inhalt ankommt ([[FILE-65]]):

```fuga clean value=1,1,2
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "a.jpg")
;; @ 2 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")
```

Fehlt der Ordner, sind es 0:

```fuga clean value=0
(Images bilder :folder "fotos/" :watch true)
(count bilder)
```

Aus einem Modul, das nicht benutzt wird, kommt auch ein Ordner nicht ([[MOD-23]]); eine Typvariable, die wie etwas darin heißt, ist davon nicht betroffen ([[TYPE-08]]):

```fuga finding=E-NAME-07@5
(module haupt)
(use zeit)
(Images bilder :folder "fotos/" :watch true)
(defop gleich [(x a)] -> a x)
(+ (gleich (count bilder)) (count alte))
;; ---
(module zeit)
(use lager)
;; ---
(module lager)
(Images alte :folder "alt/" :watch true)
(defop a [] -> Int 1)
```

## Modell

```python
TYPERS['count'] = typed_read(lambda node, t: INT, TYPERS['count'])


def pictures_counted(trees):
    """For the run: (PICTURES, its place) for each count of a source."""
    return dict.fromkeys((PICTURES, node.path) for node in facts_of(trees).notes.get('file-reads', []) if node.items[0].text == 'count')


PICTURES = 'pictures'
TYPED.append(pictures_counted)
text_place = written      # the place as it is written (20-expressions); FILE-88 gives the word another meaning


def eval_count_of(before):
    """count: the pictures of a folder where its name stands there, else what it counted before (COLL-18)."""
    def evaluate_count(node, env, run):
        if (PICTURES, text_place(node.path)) not in run.types:
            return before(node, env, run)
        content = content_of(run.island, node.items[1].text)
        return 0 if content is None else len(pictures_in(content))
    return evaluate_count


FORMS['count'] = eval_count_of(FORMS['count'])
```
