---
type: rule
id: INCR-31
title: "Hinweis in einer Funktion, die nativer Code je Element aufruft"
status: decided
decisions:
  - "[[ADR-0085]]"
diagnostic: W-KOSTEN-03
---
# INCR-31 Hinweis in einer Funktion, die nativer Code je Element aufruft

> Steht etwas, das nicht klein ist, in einer Funktion, die nativer Code je Element aufruft, gibt `check` den Hinweis `W-KOSTEN-03`.

Neuer Wortlaut N4 nach `kern.md` 9.3 und `nf-abschluss.md` Abschnitt 5, Punkt 11, ohne neue Bedeutung ([[ADR-0085]]). Wenn nativer Code eine Funktion aufruft, bleibt in ihr nichts stehen ([[INCR-21]]); was darin nicht klein ist, läuft deshalb bei jedem Aufruf. Ob ein `defnative` eine Funktion je Element aufruft, sagt keine Angabe; das Modell hält an ihm an (Kasten `native-code` in [[89-native]]):

```fuga clean open=native-code
(defnative sortiere-nach [(xs (List Int)) (rang (Fn [Int] Int))] -> (List Int)
  :crate "fugator-test" :symbol "sortiere_nach")
(sortiere-nach [3 1 2] (fn [x] (fold 0 (range x) (fn [a i] (+ a i)))))
```

Welche Formen der Bibliothek nativer Code rechnet, sagt ihr Kapitel. `draw-text` ruft hinter `:text`, `:at`, `:color`, `:pose` und `:order` ein `fn` je Element auf ([[LETTER-33]], [[LETTER-30]]), `text` hinter denen davon, die es hat ([[LETTER-41]]). An den anderen Formen, die nativer Code rechnet, etwa `draw-strokes`, meldet das Modell den Hinweis noch nicht:

```fuga finding=W-KOSTEN-03@3 size=4x2
(let [a (draw-text (layout "a") :at (fn [e] (extent e.text)))
      b (draw-text ["a" "b"]
          :text (fn [s] (layout s)))]
  1)
```

```fuga finding=W-KOSTEN-03@2 size=4x2
(let [a (draw-text [2 1] :text (layout "a")
          :order (fn [n] (fold 0 (range n) (fn [a i] (+ a i)))))
      b (text "a" :color (rgb 1.0 0.0 0.0) :at (vec2 0.0 0.0))]
  1)
```

Ist der Aufruf selbst falsch, fragt der Prüfer nicht, was hinter seinen Keywords steht:

```fuga finding=E-AUFRUF-01@1,E-AUFRUF-01@2 size=4x2
(let [a (draw-text "a" "b" :text :left)
      b (text "a" "b" :at :left)]
  1)
```

Welche Funktion ein Parameter ist, weiß das Modell nicht:

```fuga open=small-instances size=4x2
(defop zeile [(xs (List String)) (f (Fn [String] Layout))] -> (Texture Color) (draw-text xs :text f))
(zeile ["a"] (fn [s] (layout s)))
```

Auch nicht, welche Instanz ein Name dort nimmt, wenn eine klein ist und eine andere nicht:

```fuga open=small-instances size=4x2
(definterface Rang [t] (rang [(x t)] -> Int))
(instance Rang Int (rang [x] (fold x (range 3) (fn [a i] (+ a i)))))
(instance Rang Float (rang [x] 1))
(defop zeile [(xs (List s))] -> (Texture Color) :where [(Rang s)]
  (draw-text xs :text (layout "a") :order rang))
(let [a (zeile [1 2])
      b (zeile [1.0])]
  1)
```

## Modell

```python
NATIVE_CALLS = {}         # head of a form of the library that native code computes -> the keywords behind which stands a fn it calls for each element (chapter 96)


@rule('INCR-31')
def costly_for_each(facts):
    for node in calls_of(facts, lambda head: head in NATIVE_CALLS):
        for word, value in call_parts(node)[1].items() if call_parts(node) is not None else ():
            if word not in NATIVE_CALLS[node.items[0].text] or value.path not in typing(facts).types or seen(typing(facts).types[value.path], typing(facts)).name != 'Fn':
                continue
            try:
                costly = any(computes_not_small(computing(body), facts, False) for body in delegate_body(value, facts, False))      # native code computes on the CPU
            except Unspecified as stop:
                facts.undetermined.append(str(stop))
                continue
            if costly:
                yield Finding('W-KOSTEN-03', value.line, f'was hinter {word} nicht klein ist, läuft je Element, sooft {node.items[0].text} läuft')
```
