---
type: rule
id: TRACK-11
title: "Ohne Sensor ist niemand da"
status: decided
decisions:
  - "[[ADR-0169]]"
---
# TRACK-11 Ohne Sensor ist niemand da

> Verschwindet ein Tracker, liefert er als Letztes an `bodies` die leere Liste.

Satz N11 zu F2, Antwort A ([[ADR-0169]], Karte 2). Für `held`, `level` und `audio` sagt es [[DEVICE-43]] ebenso. Die Liste bleibt leer, bis der Sensor wieder etwas meldet:

```fuga clean value=[1|0],[1|0],[1|1],[1|1],[0|0],[0|0],[1|0]
(Tracker koerper :api :azure-kinect)
[(if (ok? koerper) 1 0) (count (port koerper bodies))]
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper :gone
;; @ 10 koerper :back
```

Verschwindet er, bevor er etwas gemeldet hat, gibt es nichts, was er als Letztes liefern könnte, und auch die leere Liste kommt nicht. Zu merken ist das nur an einem `:init` beim Leser ([[TRACK-10]]), denn das gilt dann weiter:

```fuga clean value=1,1,1,1
(Tracker koerper)
(count (port koerper bodies :init [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]))
;; @ 2 koerper :gone
```

Einen Wackler am Kabel überbrückt `retain`, so wie es eine Person überbrückt, die der Sensor kurz verliert. Hier sind es 0,05 s, also drei Ticks; danach ist die Glut aus:

```fuga clean value=[],[],[0.25],[0.5],[0.75],[1.0],[1.0],[],[]
(Tracker koerper :api :azure-kinect)
(let [leute (retain (port koerper bodies) :key (fn [b] b.id) :for 0.05)]
  (for-each [b leute :key b.value.id]
    (let [glut (min 1.0 (+ (prev glut 0.0) 0.25))] glut)))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper :gone
```

Ein Bild, das dem Kopf des Betrachters folgt, nimmt ohne Sensor seinen Ersatz. Der Sensor hängt bei (0, 2, −1.5) im Raum:

```fuga clean value=[0.0|1.600000023841858|1.0],[0.0|1.600000023841858|1.0],[0.5|1.625|0.5],[0.5|1.625|0.5],[0.0|1.600000023841858|1.0]
(Tracker kopf :api :azure-kinect)
(let [auge (or-else (first (for-each [b (port kopf bodies)] (+ b.head (vec3 0.0 2.0 -1.5)))) (vec3 0.0 1.6 1.0))]
  [auge.x auge.y auge.z])
;; @ 2 kopf bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.5 -0.375 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 kopf :gone
```

Kommen die Leute von einem Rechner, der sie über OSC schickt, ist es kein Tracker, und der letzte Wert bleibt ([[DEVICE-40]]):

```fuga clean value=0,1,1
(OscIn rechner :port 9000 :out [(bodies (List Body) :init (list Body))])
(count (port rechner bodies))
;; @ 1 rechner bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 3 rechner :gone
```

## Modell

```python
def nobody_is_there(islands, device):
    """(output, value) for a Tracker that disappears."""
    return [('bodies', Items())] if islands.heads.devices[device].items[0].text == 'Tracker' else []


LETTING_GO.append(nobody_is_there)
```
