---
type: rule
id: ISLAND-33
title: "Events an eine Island im Sample-Takt und :offset"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-33 Events an eine Island im Sample-Takt und `:offset`

> Events an eine Island im Sample-Takt gehen an das erste Sample nach ihrer Sendezeit plus `:offset` Samples, dessen Block noch nicht begonnen hat; ohne Angabe ist `:offset` eine Blocklänge.

Aus F8 ([[ADR-0056]]), Satz N19. E13 sagt: "Events an eine Klang-Island: mit `:offset` (Standard eine Blocklänge) stimmt ihr Abstand auf das Sample, sonst sind sie auf Blöcke gerastert." "Standard" heißt hier wie überall in E13 und E15: was gilt, wo nichts steht. Wo `:offset` stehen darf, sagt [[PORT-23]]; ohne Offset gilt [[ISLAND-32]].

`takt` (120 Hz) sendet in Tick 2 (16,667 ms, Sample 800) und Tick 4 (33,333 ms, Sample 1600) je eine Note an `klang` (`:tick 48000 :block 256`). Ohne Angabe gilt für die erste Note 800 plus 256 gleich 1056; das erste Sample danach ist 1057, in Block 4 (ab Sample 1024, 21,333 ms), der um 16,667 ms noch nicht begonnen hat. Die zweite kommt bei Sample 1857 an; der Abstand ist 800 wie beim Senden:

```pycon
>>> SAMPLE = tick_time(48000, 1)
>>> [deliver(48000, tick_time(120, k) + 256 * SAMPLE, begun_samples(48000, 256, tick_time(120, k))) for k in (2, 4)]
[1057, 1857]
```

Mit `:offset 0` sind sie auf Blöcke gerastert: Sample 801 liegt in Block 3, der um 16,0 ms begonnen hat, also kommt die erste Note mit dem ersten Sample von Block 4 an, 1024; der Abstand ist 768. Mit `:offset 100` ist es dasselbe, denn der Block von Sample 901 hat um 16,667 ms schon begonnen:

```pycon
>>> SAMPLE = tick_time(48000, 1)
>>> [deliver(48000, tick_time(120, k), begun_samples(48000, 256, tick_time(120, k))) for k in (2, 4)]
[1024, 1792]
>>> [deliver(48000, tick_time(120, k) + 100 * SAMPLE, begun_samples(48000, 256, tick_time(120, k))) for k in (2, 4)]
[1024, 1792]
```

SZ-02 erwartet für eine Taste bei Sample 1000 (20,833 ms): "Ton setzt im selben Block ein". Trüge die Taste ihre Zeit als Sendezeit, käme sie bei Sample 1257 an, in Block 4; Block 3, in dem Sample 1000 liegt, hat um 16,0 ms begonnen. Die Zeile in SZ-02 wird damit berichtigt: Die Note setzt im nächsten Block ein. Wie ein Gerät seine Events datiert, gehört zu NG.

```pycon
>>> SAMPLE = tick_time(48000, 1)
>>> deliver(48000, 1000 * SAMPLE + 256 * SAMPLE, begun_samples(48000, 256, 1000 * SAMPLE))
1257
```

Ein ganzes Programm: `takt` sendet in jedem Tick ein Event an `klang`, und `klang` sendet die Nummer des Samples, das eines liest. Ohne Angabe liest Sample 657 das Event aus Tick 1 (Sample 400), Sample 1457 das aus Tick 3 (1200) und Sample 2257 das aus Tick 5 (2000). `main` liest in Tick 1 (Sample 800), was Block 2 (ab Sample 512) gesendet hat, in Tick 2 (Sample 1600) Block 5 (ab 1280), in Tick 3 (Sample 2400) Block 8 (ab 2048):

```fuga clean value=-1,657,1457,2257
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init -1)]
  (let [s (+ (prev s -1) 1)]
    (if (< 0 (count (port takt e))) (send s -> m) (nothing))))
(port klang m)
```

Mit `:offset 0` an einem Eingang im Kopf ([[PORT-20]]) kommt jedes Event mit dem ersten Sample des ersten Blocks an, der bei seiner Sendezeit noch nicht begonnen hat, und `main` liest 512, 1280 und 2048:

```fuga clean value=-1,512,1280,2048
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :in [(e (Events Int) :from takt :offset 0)] :out [(m Int :init -1)]
  (let [s (+ (prev s -1) 1)]
    (if (< 0 (count e)) (send s -> m) (nothing))))
(port klang m)
```

Was eine Island vor einem Swap schon gelesen hat, sagt das `:offset`, das dort stand; den Rest liest sie nach dem neuen Text, frühestens im ersten Tick nach dem Swap ([[ISLAND-03]]). Mit `:offset 16` gehen die Events von 16,7 und 33,3 ms an Samples ab 50 ms. Die hat die alte Fassung nicht mehr gerechnet, und der erste Tick der neuen liest beide:

```fuga clean value=0,0,0,1,3,4,5
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :in [(e (Events Int) :from s :offset 16)] :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (count e))] (send c -> m)))
(port k m)
;; === swap 3
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 60 :in [(e (Events Int) :from s)] :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (count e))] (send c -> m)))
(port k m)
```

Mit `:offset 0` hat die alte Fassung sie schon gelesen, und die neue liest sie nicht noch einmal:

```fuga clean value=0,1,2,3,3,3,4,5
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :in [(e (Events Int) :from s :offset 0)] :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (count e))] (send c -> m)))
(port k m)
;; === swap 3
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :in [(e (Events Int) :from s :offset 16)] :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (count e))] (send c -> m)))
(port k m)
```

## Modell

```python
def offset_of(head, written):
    """How many samples later events go to the island with this head: on the sample clock what is written behind :offset,
    without it one block; elsewhere none."""
    if head is None or head.get(':block') is None:
        return 0
    return integer(written or head.get(':block').text)
```
