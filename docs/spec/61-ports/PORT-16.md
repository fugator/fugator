---
type: rule
id: PORT-16
title: "Den eigenen Ausgang lesen"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`own_output`, das `read_port` in [[PORT-04]] zuerst aufruft, hält im Sample-Takt mit Blöcken an [[NR-76]] an; sonst geht jede Nachricht an jede Island, auch an ihren Sender, und [[ISLAND-03]] stellt sie an einen späteren Tick zu"
---
# PORT-16 Den eigenen Ausgang lesen

> Eine Island darf ihren eigenen Ausgang lesen; sie liest ihn wie jeder Leser, frühestens einen Tick später.

Aus Z5 ([[ADR-0056]]), eine Lesart: kern 10.3 führt es als offen („Was eine Island liest, wenn sie ihren eigenen Port nennt“), kein Satz nimmt es aus, und mit [[ISLAND-03]] und [[ZS-19]] ist es die einzige Lesung ohne neue Regel.

Das Beispiel des Dokuments: `a` sendet 1, 2, 3; `main` liest es jeweils einen Tick später:

```fuga clean value=0,1,2,3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (+ (port a n) 1) -> n))
(port a n)
```

## Modell

Rechnet die Island im Sample-Takt mit Blöcken von mehr als einem Sample ([[ISLAND-22]]), ginge ihre Nachricht nach [[ISLAND-32]] erst an das erste Sample des nächsten Blocks; nach E13 ändert die Blockgröße innerhalb der Island nichts am Ergebnis. Was ein Sample dann von ihrem eigenen Ausgang liest, fragt [[NR-76]], und das Modell hält an, sobald es ihn liest:

```python
def own_output(turn, sender, port, reader):
    """NR-76: an island on the sample clock with blocks of more than one sample reads its own output."""
    if sender == turn.name and turn.clock.block > 1:
        open_question('NR-76', f'die Island {sender} liest in Zeile {reader.line} ihren eigenen Ausgang {port}, '
                               f'in Blöcken von {turn.clock.block} Samples')
```
