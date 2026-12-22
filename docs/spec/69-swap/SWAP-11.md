---
type: rule
id: SWAP-11
title: "Nur bei verträglichem Typ"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
---
# SWAP-11 Nur bei verträglichem Typ

> In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.

Aus Schritt 4, Satz 4 ([[ADR-0074]], Satz N42). Was E17 entscheidet, gehört zum Ablauf eines Swaps (Kasten `shapes` in [[69-swap]]); das Modell nimmt eine Zelle nur, wo ihr Typ gleich bleibt, und hält sonst an:

```fuga clean open=shapes ticks=4
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Ebenso die Zelle eines `every-when`, die der Bindung folgt, deren ganzer Wert es ist ([[SWAP-18]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) t)]
  h)
;; === swap 3
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) 2.5)]
  h)
```

Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports. Ändert der Swap ihn, liest `main` sie nach dem Swap unter dem neuen; was dann gilt, sagt E17, und das Modell hält an ([[69-swap]]):

```fuga clean open=shapes ticks=4
(defisland a :tick 60
  :out [(o Int :init 0)]
  (send 1 -> o))
(port a o)
;; === swap 2
(defisland a :tick 60
  :out [(o Float :init 0.0)]
  (send 1.5 -> o))
(port a o)
```

Ebenso eine Nachricht an einen Ausgang von `main`, dessen Typ die Typprüfung aus dem gibt, was `main` an ihn sendet ([[PORT-34]]):

```fuga clean open=shapes ticks=4
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0 (port main p :init 0)) 1 0) -> y))
(send 1 -> p)
(port w y)
;; === swap 2
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0.0 (port main p :init 0.0)) 1 0) -> y))
(send 1.5 -> p)
(port w y)
```

Nennt der Typ einer Zelle einen Record oder ein Enum des Programms, nimmt das Modell sie nur, wo auch dessen Definition bleibt; ob ein Record mit einem Feld mehr verträglich ist, entscheidet E17. Bekommt der Record `Lauf` ein Feld, hält das Modell an:

```fuga clean open=shapes ticks=4
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defrecord Lauf (t Float) (nr Int))
(let [a (prev l (Lauf :t 0.0 :nr 0))
      l (with a :t (+ a.t 1.0))]
  (+ l.t (float l.nr)))
```

Ebenso, wo ein Enum, das ein Feld nennt, einen Fall bekommt, auch wenn `Lauf` selbst bleibt:

```fuga clean open=shapes ticks=4
(defenum Akt (Eins) (Zwei))
(defrecord Lauf (t Float) (akt Akt))
(let [a (prev l (Lauf :t 0.0 :akt (Eins)))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defenum Akt (Eins) (Zwei) (Drei))
(defrecord Lauf (t Float) (akt Akt))
(let [a (prev l (Lauf :t 0.0 :akt (Eins)))
      l (with a :t (+ a.t 1.0))]
  l.t)
```

Bleibt die Definition, behält die Zelle ihren Wert, und der Zähler läuft weiter; nach dem Swap zeigt `main` das Doppelte:

```fuga clean value=1.0,2.0,3.0,8.0 ticks=4
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  l.t)
;; === swap 3
(defrecord Lauf (t Float))
(let [a (prev l (Lauf :t 0.0))
      l (with a :t (+ a.t 1.0))]
  (* 2.0 l.t))
```

## Modell

Der Typ einer Zelle steht für jede Fassung so, wie [[54-types]] ihn schreibt. Nennt er einen Record oder ein Enum des Programms, vergleicht das Modell auch dessen Definition und die der Typen in ihren Feldern und Fällen, als Text.

```python
def fits(p, here, there):
    """A cell is taken over only where its type stays; where it changes, E17 decides (box shapes)."""
    ta, tb = p.a.types.get(here and here.path), p.b.types.get(there and there.path)
    if ta != tb:
        raise Unspecified('shapes', f'die Zelle in Zeile {here.line} hat in der neuen Fassung den Typ {tb}, nicht {ta}')
    da, db = definitions(p.a, ta), definitions(p.b, tb)
    if da != db:
        name = min(n for n in da.keys() | db.keys() if da.get(n) != db.get(n))
        raise Unspecified('shapes', f'die Zelle in Zeile {here.line} hat den Typ {ta}, und die neue Fassung ändert die Definition von {name}')


def definitions(side, typ):
    """The text of each definition of a record or an enum the type names, also of those their fields and cases name."""
    found, names = {}, words_in(typ or '')
    trees = {text_of(t.items[1]): t for t in side.facts.notes.get('type-definitions', [])}    # 56-records
    while names:
        name = names.pop()
        tree = trees.get(name)
        if tree is not None and name not in found:
            found[name] = text_of(tree)
            names += words_in(text_of(tree))
    return found


def words_in(text):
    return text.replace('(', ' ').replace(')', ' ').replace('[', ' ').replace(']', ' ').split()
```
