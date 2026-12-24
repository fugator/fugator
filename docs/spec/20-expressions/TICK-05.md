---
type: rule
id: TICK-05
title: "Deklarationen gehören nicht zu main"
status: decided
decisions:
  - "[[ADR-0041]]"
---
# TICK-05 Deklarationen gehören nicht zu `main`

> Eine Deklaration auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.

Aus F3, Antwort A ([[ADR-0041]]), als Satz N3. [[TICK-01]] lässt die Ausdrücke auf oberster Ebene die Island `main` bilden, und nach kern 1.4 ist eine Deklaration "ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf". Zu `main` gehört sie trotzdem nicht, gleich wo sie steht: Code rechnet eine Deklaration nicht, er nennt sie beim Namen. Für Definitionen sagt [[ADR-0023]] dasselbe, die Antwort auf [[NR-23]]. Wo außer Definitionen nur Deklarationen stehen, ist `main` leer.

`main` ist hier nur das `output`. Der `Control` davor ist kein Ausdruck von `main` und muss deshalb nicht den Typ `Unit` haben ([[LET-12]]). Von einer Deklaration `Control` liest das Modell den Namen, `:default` ([[PORT-29]]) und `:range` ([[72-sources]]); an `rgb` hält es an (Kasten `library` in [[20-expressions]]), ebenso an `output` (Kasten `outputs` in [[62-effects]]):

```fuga clean open=outputs size=2x1
(Control helligkeit :default 0.5 :range [0 1])
(output main (fill (rel 1.0) (rgb (control helligkeit) 0.0 0.0)))
```

Auch als letzter Ausdruck gehört die Deklaration nicht zu `main`; `main` ist wieder nur das `output`, und sein Wert ist der des `output`, nicht der `Control`:

```fuga clean open=outputs size=2x1
(output main (fill (rel 1.0) (rgb (control helligkeit) 0.0 0.0)))
(Control helligkeit :default 0.5 :range [0 1])
```

Steht außer der Deklaration nichts da, ist `main` leer:

```fuga clean
(Control helligkeit :default 0.5 :range [0 1])
```

## Modell

Eine Deklaration erkennt der Prüfer an ihrem Kopf, wie kern 1.4 sie beschreibt: "ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf". `expressions` in [[TICK-03]] lässt sie weg. Was eine Deklaration bedeutet, kennt das Modell nicht; an ihrem Kopf hält es an (Kasten `library`).

```python
def is_declaration(tree):
    """An expression on the top level whose head is a name with a capital letter first (kern 1.4)."""
    return is_call(tree) and is_name(tree.items[0]) and tree.items[0].text[:1].isupper()
```

Neben einer Deklaration ist `main` nur der Ausdruck; ohne ihn ist `main` leer, und ein Tick rechnet nichts ([[TICK-04]]):

```pycon
>>> [text_of(e) for e in expressions(read('(Control helligkeit :default 0.5)\n(+ 1 2)'))]
['(+ 1 2)']
>>> tick(read('(Control helligkeit :default 0.5)'), {})
(None, {}, [])
```
