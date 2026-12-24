---
type: rule
id: ISLAND-36
title: "Den eigenen Ausgang im Sample-Takt"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`own_clock` und `own_offset` in [[ISLAND-36]]: `arrival` in `Islands` ([[61-ports]]) nimmt für eine Nachricht an den eigenen Ausgang die Uhr mit Blöcken von einem Sample, und `eval_port` und `read_entry` nehmen dafür den Offset von einem Sample"
---
# ISLAND-36 Den eigenen Ausgang im Sample-Takt

> Ihren eigenen Ausgang liest eine Island im Sample-Takt so, wie sie ihn mit Blöcken von einem Sample läse.

Aus F6, Antwort 1 ([[ADR-0099]], ohne Karte; beantwortet [[NR-76]]): E13 sagt, dass die Blockgröße innerhalb der Island nichts am Ergebnis ändert, und `kern.md` 10.3 nennt als Wert des eigenen Ports den „vor dem eigenen Tick“; im Sample-Takt ist das Sample der Tick ([[ISLAND-22]]). Für die Nachricht an den eigenen Ausgang gelten damit „die n Ticks eines Blocks beginnen zusammen“ aus [[ISLAND-22]], [[ISLAND-32]] und die Blocklänge in [[ISLAND-33]] nicht; für sie ist ein Block ein Sample. [[PORT-16]] bleibt: Gelesen wird frühestens im nächsten Sample. Wer `:block 256` in `:block 64` ändert, ändert nicht, was die Island rechnet.

Die Island `a` zählt über ihren eigenen Ausgang, mit 480 Hz, also acht Samples je Tick von `main`. Mit Blöcken von vier, zwei und einem Sample liest `main` dasselbe:

```fuga clean value=0,8,16,24
(defisland a :tick 480 :block 4 :out [(n Int :init 0)]
  (send (+ (port a n) 1) -> n))
(port a n)
```

```fuga clean value=0,8,16,24
(defisland a :tick 480 :block 2 :out [(n Int :init 0)]
  (send (+ (port a n) 1) -> n))
(port a n)
```

```fuga clean value=0,8,16,24
(defisland a :tick 480 :block 1 :out [(n Int :init 0)]
  (send (+ (port a n) 1) -> n))
(port a n)
```

Ebenso über einen Eingang, der den eigenen Ausgang liest:

```fuga clean value=0,8,16,24
(defisland a :tick 480 :block 4 :in [(m Int :from a)] :out [(m Int :init 0)]
  (send (+ m 1) -> m))
(port a m)
```

Events an den eigenen Ausgang gehen ohne `:offset` ein Sample später, wie mit Blöcken von einem Sample ([[ISLAND-33]]):

```fuga clean value=0,6,14,22
(defisland a :tick 480 :block 4 :out [(e (Events Int)) (n Int :init 0)]
  (let [c (+ (prev c 0) (count (port a e)))]
    (do (send 1 -> e) (send c -> n))))
(port a n)
```

```fuga clean value=0,6,14,22
(defisland a :tick 480 :block 2 :out [(e (Events Int)) (n Int :init 0)]
  (let [c (+ (prev c 0) (count (port a e)))]
    (do (send 1 -> e) (send c -> n))))
(port a n)
```

```fuga clean value=0,6,14,22
(defisland a :tick 480 :block 1 :out [(e (Events Int)) (n Int :init 0)]
  (let [c (+ (prev c 0) (count (port a e)))]
    (do (send 1 -> e) (send c -> n))))
(port a n)
```

Was eine andere Island von `a` liest, sagen weiter [[ISLAND-22]], [[ISLAND-03]] und [[ISLAND-05]]: `main` liest oben, was bis zum Beginn seines Ticks gesendet war.

## Modell

```python
def own_clock(turn, sender):
    """The clock by which a tick reads what `sender` sent: its own; its own output as with blocks of one sample."""
    return Clock(turn.clock.rate, turn.clock.step, 1) if sender == turn.name else turn.clock


def own_offset(sender, written):
    """How many samples later events of this sender go to the island of a turn (offset_of); those to its own output go
    one block of one sample later, unless :offset says otherwise (ISLAND-33)."""
    return lambda turn: 1 if sender == turn.name and written is None and turn.clock.block > 1 else offset_of(turn.head, written)


def at_once(turn):
    """Every message that is no event goes to an island without an offset (ISLAND-32)."""
    return 0
```
