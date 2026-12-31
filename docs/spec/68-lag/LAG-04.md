---
type: rule
id: LAG-04
title: "Was am Kopf steht"
status: decided
decisions:
  - "[[ADR-0181]]"
diagnostic: E-FORM-03
---
# LAG-04 Was am Kopf steht

> Hinter `:max-catchup` steht eine Zahl von Sekunden im Text, mindestens 0; hinter `:on-overrun` steht `:catch-up`, das auch ohne Angabe gilt, oder `:skip`, das jeden fälligen Tick außer dem letzten auslässt. Etwas anderes ist `E-FORM-03`, ebenso `:max-catchup` neben `:skip` und beide Wörter an einer Island mit `:tick :display`.

Satz R4 ([[ADR-0181]]). So schreibt es entschiedener Text: „`:on-overrun :catch-up` oder `:skip`“ (E13), und zu `:max-catchup` steht im Korpus eine Zahl von Sekunden.

```fuga clean
(defisland a :tick 120 :max-catchup 0.5 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 120 :max-catchup 4 :out [(n Int :init 0)] (send 1 -> n))
(defisland c :tick 120 :max-catchup 0 :out [(n Int :init 0)] (send 1 -> n))
(defisland d :tick 120 :on-overrun :skip :out [(n Int :init 0)] (send 1 -> n))
(defisland e :tick 120 :on-overrun :catch-up :max-catchup 0.5 :out [(n Int :init 0)] (send 1 -> n))
(defisland f :tick 120 :replicate :exact :on-overrun :skip :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1,E-FORM-03@2,E-FORM-03@3,E-FORM-03@4,E-FORM-03@5,E-FORM-03@6,E-FORM-03@7
(defisland a :tick 120 :max-catchup -1.0 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 120 :max-catchup :alles :out [(n Int :init 0)] (send 1 -> n))
(defisland c :tick 120 :on-overrun :later :out [(n Int :init 0)] (send 1 -> n))
(defisland d :tick 120 :on-overrun 1 :out [(n Int :init 0)] (send 1 -> n))
(defisland e :tick 120 :on-overrun :skip :max-catchup 0.5 :out [(n Int :init 0)] (send 1 -> n))
(defisland f :tick :display :on-overrun :catch-up :out [(n Int :init 0)] (send 1 -> n))
(defisland g :tick :display :max-catchup 0.5 :out [(n Int :init 0)] (send 1 -> n))
```

E13 nennt `:on-overrun` nur für Islands ohne `:exact`. Seit 6.6 Punkt 3 lässt auch eine exakte Ticks aus ([[LAG-09]]), und damit gilt das Wort auch dort. Mit `:skip` rechnet eine Island nach einem Hänger nur ihren letzten fälligen Tick:

```pycon
>>> text = """(defisland welt :tick 120 {} :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n) (round-int (* 120.0 (seconds now)))))
... ;; @ 12 :stands 0.2"""
>>> island_values(text.format(':on-overrun :skip'), 'welt', 14)[-3:]
[11, 36, 37]
>>> island_values(text.format(':on-overrun :catch-up'), 'welt', 14)[-3:]
[11, 24, 25]
```

## Modell

```python
def catches_up_wrongly(head, heads):
    seconds, how, clock = head.get(':max-catchup'), head.get(':on-overrun'), clock_written(head.get(':tick'))
    if seconds is None and how is None or any(is_blank(x) for x in (seconds, how)):
        return False
    return (clock == ('display',) or seconds is not None and not (is_number(seconds) and number_of(seconds) >= 0)
            or how is not None and text_of(how) not in (':catch-up', ':skip') or seconds is not None and how is not None and text_of(how) == ':skip')


HEAD_FAULTS.append(catches_up_wrongly)


@rule('LAG-04')
def catching_up_written(facts):
    for node, head in facts.notes.get('faulty-heads', []):
        if catches_up_wrongly(head, None):
            yield Finding('E-FORM-03', node.line, f'die Island {head.name.text} sagt nicht so, wie weit sie aufholt')
```
