---
type: rule
id: STEP-23
title: "Zustand in einem Augenblick"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: W-HINWEIS-26
---
# STEP-23 Zustand in einem Augenblick

> Hat der Ausdruck einer solchen Bindung Zustand und ist er kein Warteschritt, oder hat eine Handlung Zustand, gibt `check` den Hinweis `W-HINWEIS-26`.

S23 des Pakets ([[ADR-0134]], Karte 3), mit der Nummer aus Nachtrag 1; „eine solche Bindung“ ist eine nach [[STEP-22]]. Der Ausklang wird einmal gerechnet und steht drei Bilder lang still:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-26@4 value=1.0,1.0,1.0,0.0
(defop ausklang [] -> Float
  (let [h (* 0.8 (prev h 1.25))] h))
(sequence
  (let [h (ausklang)] (stay h :for 0.05) (stay 0.0)))
```

Richtig steht das `let` im `stay`; was darin steht, ist lebendig ([[STEP-16]]):

```fuga finding=W-HINWEIS-39@2 value=1.0,0.800000011920929,0.64000004529953,0.0
(defop ausklang [] -> Float
  (let [h (* 0.8 (prev h 1.25))] h))
(sequence
  (stay (let [h (ausklang)] h) :for 0.05) (stay 0.0))
```

In einer Handlung ist es dasselbe:

```fuga finding=W-HINWEIS-26@1 effects=1->p,-,-
(sequence (send (let [h (+ (prev h 0) 1)] h) -> p) (wait 1.0))
```

Auch ein Name, der im Ausdruck seiner Bindung auf sich zurückblickt, zählt nicht mit ([[STEP-18]]); wer Runden zählen will, zählt außerhalb des Ablaufs:

```fuga finding=W-HINWEIS-26@3 effects=-,1->p,1->p,1->p
(sequence
  (repeat
    (let [runde (+ (prev runde 0) 1)] (wait 0.0) (send runde -> p))))
```

Ein `prev` auf einen Namen von außerhalb ist kein Zustand des Ablaufs, und eine Bedingung von `if` ist keine Bindung und keine Handlung:

```fuga clean effects=-,-,2->p,-
(let [k (+ (prev k 0) 1)]
  (sequence (wait 0.03) (send (prev k 0) -> p)))
```

```fuga clean effects=5->p,-,-
(sequence
  (if (= (let [h (+ (prev h 0) 1)] h) 1)
    (do (send 5 -> p) (wait 1.0))
    (nothing)))
```

Der Ausdruck eines Warteschritts rechnet weiter, solange er wartet, und bekommt keinen Hinweis ([[STEP-12]]).

Stehen mehrere Zustände in einer Handlung, bleibt es ein Hinweis:

```fuga finding=W-HINWEIS-26@1 effects=2->p,-
(sequence (send (+ (let [a (+ (prev a 0) 1)] a) (let [b (+ (prev b 0) 1)] b)) -> p))
```

Endet ein Schritt mit etwas, das der Prüfer nicht kennt, kann er ein Schritt sein, der dauert ([[STEP-27]]), und es gibt keinen Hinweis ([[FIND-03]]):

```fuga clean open=library
(sequence (let [h (+ (prev h 0) 1)] (punkte h)))
```

Einem `if` fehlt ein Teil, und der erste kann die Bedingung sein:

```fuga finding=E-FORM-02@1
(sequence (if (= (let [h (+ (prev h 0) 1)] h) 1) (wait 1.0)))
```

## Modell

```python
@rule('STEP-23')
def state_in_one_moment(facts):
    for s, steps in sequences(facts):
        bound = {e.path: [(node.path, n.text) for n in let_parts(node)[0][k:]]
                 for what, node in steps if what == 'let' for k, e in enumerate(let_parts(node)[1])}
        for what, node in steps:
            place = node.path
            if what is None and not holds_sequence(node, facts) or what == 'asked' and place in bound and not holds_sequence(node, facts):
                sites = sites_of_state(node, facts) + [
                    (p.line, f'{p.head} in Zeile {p.line}') for p in facts.notes.get('prevs', []) if lies_in(p.place, place)
                    and p.target and p.target.binding and (p.target.binding.place, p.target.binding.name) in bound.get(place, [])]
                for line, cell in sites[:1]:
                    yield Finding('W-HINWEIS-26', node.line, f'der Ablauf rechnet {text_of(node)} nur einmal; der Zustand darin läuft nicht weiter: {cell}')
```
