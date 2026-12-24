---
type: rule
id: RASTER-93
title: "main sendet einen Wert auf der GPU, wie er ist"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`send` in [[62-effects]] gibt jeden Wert hinaus, wie er ist; den Typ des Ausgangs gibt [[PORT-34]]."
---
# RASTER-93 `main` sendet einen Wert auf der GPU, wie er ist

> Sendet `main` einen Wert auf der GPU an einen Ausgang, bleibt er dort, und der Ausgang hat seinen Typ.

Satz N6 ([[ADR-0150]]), Karte zu [[NR-204]]. Ein `send` ist kein Weg zurück auf die CPU; der bleibt allein `readback` ([[GPU-11]]). Die mittlere Helligkeit geht hinaus, und niemand muss auf die Grafikkarte warten:

```fuga clean value=() effects=gpu[1.0]->p
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send (mean r :else 0.0) -> p))
```

Ebenso ein Pool, und ein solcher Wert in einem anderen:

```fuga clean value=() effects=gpu<1.5>->p
(send (pool Float :capacity 1 :init (fn [i] 1.5)) -> p)
```

```fuga clean value=() effects=[gpu[1.0]]->p
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send [(mean r :else 0.0)] -> p))
```

Der Ausgang hat dann den Typ `(GpuValue Float)` ([[PORT-34]]), und eine Zahl der CPU passt nicht mehr hinein:

```fuga finding=E-TYP-09@4
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (do
    (send (mean r :else 0.0) -> p)
    (send 1.0 -> p)))
```

Den Fehler bekommt, wer den Wert auf der CPU braucht ([[GPU-82]]), etwa eine Island, deren Eingang eine `Float` nennt ([[PORT-42]]):

```fuga finding=E-TYP-09@1
(defisland i :tick 60 :in [(x Float :from main :init 0.0)] :out [(n Float :init 0.0)]
  (send x -> n))
(send (mean (generate (vox 2 1 1) (fn [p] 1.0)) :else 0.0) -> x)
```

Oder ein Gerät, das eine `Float` nimmt. Mit `readback` ist es eine, einen Tick später:

```fuga finding=E-TYP-09@3
(MidiOut synth :device "Synth")
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send (NoteOn 60 (mean r :else 0.0)) -> synth))
```

```pycon
>>> [show_effect(x) for value, effects in run_ticks(read('''(MidiOut synth :device "Synth")
... (let [r (generate (vox 2 1 1) (fn [p] 1.0))]
...   (send (NoteOn 60 (readback (mean r :else 0.0) 0.0)) -> synth))'''), 2) for x in effects]
['(NoteOn 60 0.0)->synth', '(NoteOn 60 1.0)->synth']
```
