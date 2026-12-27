---
type: rule
id: STEP-56
title: "Was ein Loch im Ablauf füllt"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`partners` in [[STEP-34]]"
---
# STEP-56 Was ein Loch im Ablauf füllt

> Steht ein Ablauf vor einem Loch, paart ein Swap das Loch zuerst mit dem Schritt an seiner Stelle, gleich welcher Art er ist, wenn vor ihm in beiden Fassungen dasselbe steht; sonst gilt für das Loch, was [[STEP-34]] für einen Warteschritt sagt.

Aus dem Bau des Pakets Löcher und Fehler ([[ADR-0125]]). Dass der Ablauf vor dem Loch wartet, sagt [[STEP-31]]; so schreibt man die nächsten Schritte, während er läuft. Ohne diesen Satz fände das Loch keinen Partner, denn es ist weder ein Warteschritt noch eine Handlung. Hier füllt ein `wait` das Loch; es beginnt mit dem Swap:

```fuga clean effects=1->p,-,-,-,-,2->p,- unfinished=1
(sequence (send 1 -> p) _ (send 2 -> p))
;; === swap 2
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
```

Eine Handlung geschieht sofort, ebenso, was ein `if` wählt:

```fuga clean effects=1->p,-,7->p;2->p,- unfinished=1
(sequence (send 1 -> p) _ (send 2 -> p))
;; === swap 2
(sequence (send 1 -> p) (send 7 -> p) (send 2 -> p))
```

```fuga clean effects=1->p,-,7->p;2->p,- unfinished=1
(sequence (send 1 -> p) _ (send 2 -> p))
;; === swap 2
(sequence (send 1 -> p) (if (< 1 2) (send 7 -> p) (wait 1.0)) (send 2 -> p))
```

Die Stelle zählt vor dem Text: Wer vor dem Loch am Ende weiterschreibt, will, dass das Neue noch geschieht. Vor einem Warteschritt, in dem der Ablauf steht, wäre es schon vorbei ([[STEP-34]]). Hier kommt erst die 3, dann die 4:

```fuga clean effects=1->p,-,3->p,-,4->p,- unfinished=1,3
(sequence (send 1 -> p) _)
;; === swap 2
(sequence (send 1 -> p) (send 3 -> p) _)
;; === swap 4
(sequence (send 1 -> p) (send 3 -> p) (send 4 -> p))
```

„Ein Loch“ ist hier ein Schritt, der selbst `_` ist. Fehlt nur der Wert einer Handlung, wartet der Ablauf auch vor ihr ([[STEP-31]]), sie bleibt aber eine Handlung, und der Swap findet sie über ihren Text. Was davor neu ist, ist vorbei; die 3 geht hier nie hinaus:

```fuga clean effects=1->p,-,-,-,4->p unfinished=1,3
(sequence (send 1 -> p) (send _ -> p))
;; === swap 2
(sequence (send 1 -> p) (send 3 -> p) (send _ -> p))
;; === swap 4
(sequence (send 1 -> p) (send 3 -> p) (send 4 -> p))
```

Ändert der Swap etwas davor, findet er das Loch über seinen Text; die 9 ist dann schon vorbei:

```fuga clean effects=1->p,-,-,-,5->p;2->p,- unfinished=1,3
(sequence (send 1 -> p) _ (send 2 -> p))
;; === swap 2
(sequence (send 9 -> p) (send 1 -> p) _ (send 2 -> p))
;; === swap 4
(sequence (send 9 -> p) (send 1 -> p) (send 5 -> p) (send 2 -> p))
```

Steht das Loch in der neuen Fassung in einer Handlung, steht der Ablauf vor ihr, und sie wartet als Ganze ([[STEP-31]]); hat sie ihren Wert sofort, geschieht sie sofort, und was daneben in einem `together` läuft, läuft weiter:

```fuga clean effects=-,-,-,8->p;7->p;5->p,- unfinished=1,3
(sequence _ (send 5 -> p))
;; === swap 1
(sequence (do (send 8 -> p) _) (send 5 -> p))
;; === swap 3
(sequence (do (send 8 -> p) (send 7 -> p)) (send 5 -> p))
```

```fuga clean effects=-,8->p;9->p,-,5->p,- unfinished=2,5
(let [n (+ (prev n 0) 1)]
  (sequence (together (wait 0.05) _) (send 5 -> p)))
;; === swap 1
(let [n (+ (prev n 0) 1)]
  (sequence (together (do (send 8 -> p) (if (< n 1) _ (send 9 -> p))) (wait 0.05)) (send 5 -> p)))
```

Was hinter ihr steht, kommt wie hinter jeder anderen, auch wenn der Swap davor etwas ändert und das Loch über seinen Text findet:

```fuga clean effects=1->p,5->p,- unfinished=2,5
(let [n (+ (prev n 0) 1)]
  (sequence (send 1 -> p) _ (send 5 -> p)))
;; === swap 1
(let [n (+ (prev n 0) 1)]
  (sequence (send 3 -> p) (send 1 -> p) (when (< n 1) _) (send 5 -> p)))
```

Ändert er davor etwas und füllt zugleich das Loch, ist die Stelle verloren, und die alte Fassung läuft weiter ([[SWAP-14]]):

```fuga clean effects=1->p,-,-,- unfinished=1
(sequence (send 1 -> p) _ (send 2 -> p))
;; === swap 2
(sequence (send 9 -> p) (send 1 -> p) (send 5 -> p) (send 2 -> p))
```

Ebenso, wenn der Swap einen Schritt, in dem der Ablauf steht, durch ein Loch ersetzt:

```fuga clean effects=1->p,-,-,2->p,- unfinished=3
(sequence (send 1 -> p) (wait 0.05) (send 2 -> p))
;; === swap 2
(sequence (send 1 -> p) _ (send 3 -> p))
```
