#!/usr/bin/env python3
"""zeilenprobe.py: Gegenzaehlen gegen die Tabellen kern.md 9.1 und 9.2.

Je Zeile der Tabellen die naheliegenden Verstoesse, auch die, fuer die es keinen Fall im Fehlerkorpus gibt,
und daneben, was nach dem Wortlaut erlaubt ist. Erwartet ist je Probe ein Code (oder einer aus mehreren),
oder kein Fund ('frei'), oder nichts Bestimmtes ('offen': der Text entscheidet es nicht; 'ungebaut': die
Regel fehlt mit Grund). Ausgabe je Probe: gefunden, frei, FEHLT (Verstoss ohne Fund), ZUVIEL (Fund ohne
Verstoss), offen, ungebaut.

Aufruf: python3 zeilenprobe.py <korpus-ordner>
"""
import sys, tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import fuga_check as C
import gegenprobe as G

KOPF = '(module probe.z)\n(use core)\n'
P = []


FREI, OFFEN, UNGEBAUT = 'frei', 'offen', 'ungebaut'


def probe(zeile, name, erwartet, text):
    P.append((zeile, name, erwartet if isinstance(erwartet, (tuple, str)) and erwartet in (FREI, OFFEN, UNGEBAUT)
              else (erwartet if isinstance(erwartet, tuple) else (erwartet,)), KOPF + text))


# ---- 9.1 -------------------------------------------------------------------------------------------
probe('9.1/1', 'Zustand im fn von fold (Operator)', 'E-REIN-01', '''
(let [xs (list 1.0 2.0 3.0)
      s  (fold 0.0 xs (fn [acc x] (+ acc (smooth x 0.1))))]
  (output main (fill (rel 1.0) s)))''')
probe('9.1/2', 'Zustand im fn von filter', 'E-REIN-01', '''
(let [xs (list 1.0 2.0 3.0)
      ys (filter xs (fn [x] (> (smooth x 0.1) 0.5)))]
  (output main (fill (rel 1.0) (count ys))))''')
probe('9.1/2', 'send im fn von iterate', 'E-REIN-02', '''
(defisland welt :tick 60
  :out [(zahl (Events Float))]
  (let [a (iterate 0.0 3 (fn [t i] (do (send t -> zahl) (+ t 1.0))))]
    (send a -> zahl)))''')
probe('9.1/2', 'prev im Schritt von iterate-until', 'E-REIN-01', '''
(let [x 2.0
      g (iterate-until x (fn [g i] (* 0.5 (+ g (prev g 1.0)))) (fn [g] (< g 0.1)) :max 8)]
  (output main (fill (rel 1.0) g)))''')
probe('9.1/2', 'prev auf den eigenen Parameter in der Abbruchbedingung von iterate-until', 'E-REIN-01', '''
(let [x 2.0
      g (iterate-until x (fn [g i] (* 0.5 g)) (fn [g] (< g (prev g 0.0))) :max 8)]
  (output main (fill (rel 1.0) g)))''')
probe('9.1/1', 'prev auf einen aeusseren Namen im fn (erlaubt, 3 Nr. 4)', FREI, '''
(let [x 2.0
      g (iterate-until x (fn [g i] (* 0.5 g)) (fn [g] (< g (prev x 0.0))) :max 8)]
  (output main (fill (rel 1.0) g)))''')
probe('9.1/1', 'Operator, der (entered?) nur liest, im fn gerufen (erlaubt, 3 Nr. 8)', FREI, '''
(defop frisch [(x Float)] -> Float
  (if (entered?) 0.0 x))
(let [xs (list 1.0 2.0)
      s  (fold 0.0 xs (fn [acc x] (+ acc (frisch x))))]
  (output main (fill (rel 1.0) s)))''')
probe('9.1/3', 'Zustand im fn von generate', ('E-REIN-01', 'E-LIFT-02'), '''
(let [pic (generate (rel 1.0) (fn [p] (smooth p.uv.x 0.1)))]
  (output main pic))''')
probe('9.1/3', 'send im fn von generate', ('E-REIN-02', 'E-GPU-12'), '''
(defisland welt :tick 60
  :out [(zahl (Events Float)) (bild (Texture Float))]
  (let [pic (generate (rel 1.0) (fn [p] (do (send p.uv.x -> zahl) p.uv.x)))]
    (send pic -> bild)))''')
probe('9.1/4', 'Zustand im Slot von draw-points', 'E-REIN-01', '''
(defrecord Teilchen (pos Vec2))
(let [ps (prev ps (pool Teilchen :capacity 100))]
  (output main (draw-points ps :size (fn [p] (smooth p.pos.x 0.1)))))''')
probe('9.1/4', 'send im Slot von draw-points', ('E-REIN-02', 'E-GPU-12'), '''
(defrecord Teilchen (pos Vec2))
(defisland welt :tick :display
  :out [(zahl (Events Float))]
  (let [ps (prev ps (pool Teilchen :capacity 100))]
    (output main (draw-points ps :size (fn [p] (do (send p.pos.x -> zahl) 2.0))))))''')
probe('9.1/5', 'Operator mit Zustand im Startwert', 'E-REIN-05', '''
(let [x (prev x (smooth (control ziel) 0.2))]
  (output main (fill (rel 1.0) x)))''')
probe('9.1/5', 'prev auf einen aeusseren Namen im Startwert', OFFEN, '''
(let [b 1.0
      a (prev a (prev b 0.0))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'prev ueber einem Ausdruck im Startwert', 'E-REIN-05', '''
(let [b 1.0
      a (prev a (prev (+ b 1.0) 0.0))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'prev auf einen eigenen Namen im Startwert', 'E-REIN-05', '''
(let [a (prev a (let [q 1.0] (prev q 0.0)))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'try … :hold im Startwert', 'E-REIN-05', '''
(let [a (prev a (try (control ziel) :hold 0.0))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'Lesen im Startwert (erlaubt)', FREI, '''
(let [a (prev a (control ziel))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'send im Startwert', 'E-REIN-05', '''
(defisland welt :tick 60
  :out [(zahl Float :init 0.0)]
  (let [a (prev a (do (send 1.0 -> zahl) 0.0))]
    (send a -> zahl)))''')
probe('9.1/5', 'every-when im Startwert', 'E-REIN-05', '''
(let [a (prev a (every-when (pulse-every 4) (control ziel)))]
  (output main (fill (rel 1.0) a)))''')
probe('9.1/5', 'Zustand im :init einer Sammlung', ('E-REIN-01', 'E-REIN-05'), '''
(defrecord Teilchen (pos Vec2))
(let [ps (prev ps (pool Teilchen :capacity 100 :init (fn [i] (Teilchen :pos (vec2 (smooth 1.0 0.1) 0.0)))))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.1/5', 'send im :init einer Sammlung', ('E-REIN-02', 'E-REIN-05'), '''
(defrecord Teilchen (pos Vec2))
(defisland welt :tick 60
  :out [(zahl (Events Float))]
  (let [ps (prev ps (pool Teilchen :capacity 100 :init (fn [i] (do (send 1.0 -> zahl) (Teilchen :pos (vec2 0.0 0.0))))))]
    (send (count ps) -> zahl)))''')
probe('9.1/6', 'Methode liest', 'E-FREI-01', '''
(definterface Lerp [t]
  (lerp [(a t) (b t) (w Float)] -> t))
(instance Lerp Float
  (lerp [a b w] (+ a (* (- b a) (* w (control traegheit))))))
(output main (fill (rel 1.0) (lerp 0.0 1.0 0.5)))''')
probe('9.1/6', 'Methode mit Zustand', ('E-FREI-01', 'E-REIN-01'), '''
(definterface Lerp [t]
  (lerp [(a t) (b t) (w Float)] -> t))
(instance Lerp Float
  (lerp [a b w] (+ a (* (- b a) (smooth w 0.1)))))
(output main (fill (rel 1.0) (lerp 0.0 1.0 0.5)))''')
probe('9.1/6', 'Methode sendet', ('E-FREI-01', 'E-REIN-02'), '''
(definterface Lerp [t]
  (lerp [(a t) (b t) (w Float)] -> t))
(instance Lerp Float
  (lerp [a b w] (do (send (Warn "x") -> pult) (+ a (* (- b a) w)))))
(output main (fill (rel 1.0) (lerp 0.0 1.0 0.5)))''')
probe('9.1/7', 'rekursiver Operator mit Zustand', 'E-REKURSION-01', '''
(defop echo [(x Float) (n Int)] -> Float
  (if (= n 0) x (+ x (* 0.5 (echo (prev x 0.0) (- n 1))))))
(output main (fill (rel 1.0) (echo 1.0 3)))''')
probe('9.1/7', 'rekursiver Operator sendet', 'E-REKURSION-01', '''
(defop zaehle [(n Int)] -> Int
  (if (= n 0) 0 (do (send (Warn "x") -> pult) (zaehle (- n 1)))))
(output main (fill (rel 1.0) (zaehle 3)))''')
probe('9.1/7', 'rekursiver Operator ruft Operator mit Zustand', 'E-REKURSION-01', '''
(defop zaehle [(n Int) (x Float)] -> Float
  (if (= n 0) x (zaehle (- n 1) (smooth x 0.1))))
(output main (fill (rel 1.0) (zaehle 3 1.0)))''')
probe('9.1/8', 'Migrate liest', 'E-FREI-01', '''
(defrecord Stroke (id Int) (born Float))
(Migrate Stroke :from 1 (fn [alt] (Stroke :id alt.id :born now)))
(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/8', 'Migrate mit Zustand', ('E-FREI-01', 'E-REIN-01'), '''
(defrecord Stroke (id Int) (born Float))
(Migrate Stroke :from 1 (fn [alt] (Stroke :id alt.id :born (smooth 1.0 0.1))))
(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/8', 'Migrate sendet', ('E-FREI-01', 'E-REIN-02'), '''
(defrecord Stroke (id Int) (born Float))
(Migrate Stroke :from 1 (fn [alt] (do (send (Warn "x") -> pult) (Stroke :id alt.id :born 0.0))))
(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/9', 'Zustand in einer Deklaration (Operator)', 'E-REIN-03', '''
(Venue Studio
  (Output wand :display 1 :gain (smooth (control helligkeit) 0.2)))
(output wand (fill (rel 1.0) 0.5))''')
probe('9.1/9', 'prev in einer Deklaration', 'E-REIN-03', '''
(Venue Studio
  (Output wand :display 1 :gain (prev g 0.5)))
(output wand (fill (rel 1.0) 0.5))''')
probe('9.1/9', 'send in einer Deklaration', 'E-REIN-03', '''
(Venue Studio
  (Output wand :display 1 :gain (do (send (Warn "x") -> pult) 1.0)))
(output wand (fill (rel 1.0) 0.5))''')
probe('9.1/9', 'Zustand im fn einer Deklaration', ('E-REIN-01', 'E-REIN-03'), '''
(StateMachine Modus :initial aus
  (Transition :from aus :to an :when (fn [l] (> (smooth l.x 0.1) 0.5))))
(output main (fill (rel 1.0) 0.5))''')
probe('9.1/10', ':pure mit Zustand', 'E-REIN-06', '''
(defop traege [(x Float)] -> Float
  :pure
  (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))] y))
(output main (fill (rel 1.0) (traege 1.0)))''')
probe('9.1/10', ':pure ruft Operator mit Zustand', 'E-REIN-06', '''
(defop traege [(x Float)] -> Float
  :pure
  (smooth x 0.1))
(output main (fill (rel 1.0) (traege 1.0)))''')
probe('9.1/10', ':pure sendet ueber einen Operator', 'E-REIN-06', '''
(defop melde [(x Float)] -> Float
  (do (send (Warn "x") -> pult) x))
(defop pruefe [(x Float)] -> Float
  :pure
  (melde x))
(output main (fill (rel 1.0) (pruefe 1.0)))''')
probe('9.1/11', '(entered?) im eigenen Zweig eines fn', 'E-REIN-04', '''
(let [xs (list 1.0 2.0)
      s  (fold 0.0 xs (fn [acc x] (if (> x 1.5) (if (entered?) (+ acc 10.0) (+ acc x)) acc)))]
  (output main (fill (rel 1.0) s)))''')
probe('9.1/11', '(entered?) im eigenen Zweig eines Texel-Operators, geliftet', ('E-REIN-04', 'E-LIFT-02'), '''
(defop blink [(x Float)] -> Float
  (if (> x 0.5) (if (entered?) 1.0 0.0) x))
(output main (blink (noise2 :scale 3.0)))''')
probe('9.1/11', '(entered?) im eigenen Zweig eines Operators, im fn von generate gerufen', ('E-REIN-04', 'E-REIN-01'), '''
(defop blink [(x Float)] -> Float
  (if (> x 0.5) (if (entered?) 1.0 0.0) x))
(output main (generate (rel 1.0) (fn [p] (blink p.uv.x))))''')
probe('9.1/12', ':else am Feld liest', 'E-FREI-01', '''
(defrecord Stroke (id Int) (width Float :else (control breite)))
(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/12', ':else an Stored liest', 'E-FREI-01', '''
(Stored wert :file "a.txt" :type Float :else (control breite))
(output main (fill (rel 1.0) (stored wert)))''')
probe('9.1/12', ':else am Feld mit Zustand', ('E-FREI-01', 'E-REIN-03'), '''
(defrecord Stroke (id Int) (width Float :else (smooth 1.0 0.1)))
(let [s (prev s (list Stroke))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/12', ':else am Payload eines Enum-Falls liest', 'E-FREI-01', '''
(defenum Form (Kreis (r Float :else (control radius))) (Punkt))
(let [f (prev f (Punkt))]
  (output main (fill (rel 1.0) 0.0)))''')
probe('9.1/13', ':expect liest', 'E-FREI-01', '''
(defop doppelt [(x Float)] -> Float (* x 2.0))
(Test t :ticks 1 :run (doppelt 2.0) :expect (fn [trace] (> (last trace) (control schwelle))))''')
probe('9.1/13', ':expect mit Zustand', ('E-FREI-01', 'E-REIN-01'), '''
(defop doppelt [(x Float)] -> Float (* x 2.0))
(Test t :ticks 1 :run (doppelt 2.0) :expect (fn [trace] (> (smooth (last trace) 0.1) 0.5)))''')

# ---- 9.2 -------------------------------------------------------------------------------------------
probe('9.2/1', ':key am for-each ueber GPU-Pool', 'E-GPU-01', '''
(defrecord Teilchen (pos Vec2) (nr Int))
(let [ps (for-each [p (prev ps (pool Teilchen :capacity 100)) :key p.nr]
           (with p :pos (+ p.pos (vec2 (smooth 1.0 0.1) 0.0))))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.2/2', 'Schrittzahl nach GPU-Wert', 'E-GPU-02', '''
(let [a (noise2 :scale 4.0)
      n (round (* 8.0 (mean a)))
      b (iterate a n (fn [t i] (blur t 1.0)))]
  (output main b))''')
probe('9.2/2', 'Abbruch nach GPU-Wert', 'E-GPU-02', '''
(let [a (noise2 :scale 4.0)
      b (iterate-until a (fn [t i] (blur t 1.0)) (fn [t] (< (mean t :else 0.0) 0.1)) :max 8)]
  (output main b))''')
probe('9.2/2', 'iterate-until im fn von generate (Schleife im Shader, erlaubt)', FREI, '''
(output main (generate (rel 1.0)
  (fn [p] (iterate-until p.uv.x (fn [g i] (* 0.5 g)) (fn [g] (< g 0.1)) :max 8))))''')
probe('9.2/2', 'iterate-until auf der CPU (erlaubt)', FREI, '''
(let [x 2.0
      g (iterate-until x (fn [g i] (* 0.5 g)) (fn [g] (< g 0.1)) :max 8)]
  (output main (fill (rel 1.0) g)))''')
probe('9.2/3', 'Feld wechselnder Groesse im Slot (Record bekannt)', 'E-GPU-03', '''
(defrecord Strich (pos Vec2) (kurve (List Vec2)))
(let [ss (prev ss (list Strich))]
  (output main (draw-strokes ss :color (fn [s] (if (> (count s.kurve) 3) (rgb 1 0 0) (rgb 0 1 0))))))''')
probe('9.2/16', 'Record mit String-Feld in einem Pool', ('E-SAMMLUNG-02', 'E-GPU-03', 'E-GPU-04'), '''
(defrecord Teilchen (pos Vec2) (name String))
(let [ps (for-each [p (prev ps (pool Teilchen :capacity 100))]
           (with p :pos (if (= p.name "a") p.pos (vec2 0.0 0.0))))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.2/4', 'Folge in ein Feld im GPU-Koerper', 'E-GPU-04', '''
(defrecord Boid  (pos Vec2))
(defrecord Boid2 (pos Vec2) (freunde (List Vec2)))
(let [old (prev bs (pool Boid :capacity 1000 :domain :gpu))
      bs  (for-each [b old] (Boid2 :pos b.pos :freunde (list b.pos b.pos)))]
  (output main (draw-points bs :size 2.0)))''')
probe('9.2/5', 'if ueber ein Raster', 'E-LIFT-01', '''
(let [a (noise2 :scale 4.0)]
  (output main (if (> a 0.5) (fill (rel 1.0) 1.0) (fill (rel 1.0) 0.0))))''')
probe('9.2/5', 'match ueber ein Raster', 'E-LIFT-01', '''
(let [a (noise2 :scale 4.0)]
  (output main (match (> a 0.5) (true (fill (rel 1.0) 1.0)) (false (fill (rel 1.0) 0.0)))))''')
probe('9.2/5', 'when ueber ein Raster', 'E-LIFT-01', '''
(let [a (noise2 :scale 4.0)]
  (when (> a 0.5) (output main a)))''')
probe('9.2/6', 'Operator mit Zustand geliftet', 'E-LIFT-02', '''
(defop hysterese [(x Float) (lo Float) (hi Float)] -> Bool
  (let [on (if (> x hi) true (if (< x lo) false (prev on false)))] on))
(output main (select (hysterese (noise2 :scale 3.0) 0.4 0.6) (fill (rel 1.0) 1.0) (fill (rel 1.0) 0.0)))''')
probe('9.2/6', 'smooth ueber ein Raster (generisch oder geliftet: haengt an der Signatur, NM)', OFFEN, '''
(output main (smooth (noise2 :scale 3.0) 0.1))''')
probe('9.2/6', 'Operator mit (entered?) im eigenen Zweig, geliftet ueber (texture …)', 'E-LIFT-02', '''
(Stream live :from cam :latency :low)
(defop blink [(x Float)] -> Float
  (if (> x 0.5) (if (entered?) 1.0 0.0) x))
(output main (blink (texture live)))''')
probe('9.2/5', 'if ueber (texture …)', 'E-LIFT-01', '''
(Stream live :from cam :latency :low)
(let [a (texture live)]
  (output main (if (> a 0.5) (fill (rel 1.0) 1.0) (fill (rel 1.0) 0.0))))''')
probe('9.2/7', 'GPU-Zustand in :exact', 'E-EXAKT-01', '''
(defisland welt :tick 60 :replicate :exact
  :out [(bild (Texture Color))]
  (let [fb (|> (prev fb (fill (rel 1.0) (rgb 0 0 0))) (blur 2.0))]
    (send fb -> bild)))''')
probe('9.2/7', 'GPU-Pool in :exact', 'E-EXAKT-01', '''
(defrecord Teilchen (pos Vec2))
(defisland welt :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (prev ps (pool Teilchen :capacity 100))]
    (send 1 -> n)))''')
probe('9.2/7', 'readback in :exact', 'E-EXAKT-01', '''
(defisland welt :tick 60 :replicate :exact
  :out [(h Float :init 0.0)]
  (let [a (noise2 :scale 4.0)
        m (readback (mean a) :init 0.0)]
    (send m -> h)))''')
probe('9.2/8', 'Feld Id im GPU-Pool', 'E-GPU-08', '''
(defrecord Teilchen (id Id) (pos Vec2))
(let [ps (prev ps (pool Teilchen :capacity 1000))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.2/9', 'fold ueber GPU-Pool', 'E-GPU-09', '''
(defrecord Teilchen (pos Vec2))
(let [ps (prev ps (pool Teilchen :capacity 1000))
      s  (fold 0.0 ps (fn [acc p] (+ acc p.pos.x)))]
  (output main (fill (rel 1.0) s)))''')
probe('9.2/10', 'nativer Operator je Element (for-each ueber GPU-Pool)', 'E-GPU-07', '''
(defrecord Teilchen (pos Vec2))
(defnative schubse [(p Vec2)] -> Vec2
  :crate "fugator-test" :symbol "schubse"
  :pure true :deterministic true)
(let [ps (for-each [t (prev ps (pool Teilchen :capacity 1000))]
           (Teilchen :pos (schubse t.pos)))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.2/10', 'nativer Operator im fn von generate', 'E-GPU-07', '''
(defnative schubse [(p Vec2)] -> Vec2
  :crate "fugator-test" :symbol "schubse"
  :pure true :deterministic true)
(output main (generate (rel 1.0) (fn [p] (schubse p.uv))))''')
probe('9.2/11', 'send je Element im GPU-Koerper', 'E-GPU-12', '''
(defrecord Teilchen (pos Vec2))
(defisland welt :tick 60
  :out [(treffer (Events Float))]
  (let [ps (prev ps (pool Teilchen :capacity 100))]
    (for-each [p ps] (send p.pos.x -> treffer))))''')
probe('9.2/12', 'Rekursion im fn von generate', 'E-GPU-06', '''
(defop potenz [(x Float) (n Float)] -> Float
  (if (< n 1.0) 1.0 (* x (potenz x (- n 1.0)))))
(output main (generate (rel 1.0) (fn [p] (potenz p.uv.x 3.0))))''')
probe('9.2/12', 'Rekursion im Koerper eines for-each ueber GPU-Pool', 'E-GPU-06', '''
(defrecord Teilchen (pos Vec2))
(defop potenz [(x Float) (n Float)] -> Float
  (if (< n 1.0) 1.0 (* x (potenz x (- n 1.0)))))
(let [ps (for-each [t (prev ps (pool Teilchen :capacity 1000))]
           (Teilchen :pos (vec2 (potenz t.pos.x 3.0) 0.0)))]
  (output main (draw-points ps :size 2.0)))''')
probe('9.2/13', 'for-each ueber zwei Pools', 'E-GPU-10', '''
(defrecord Teilchen (pos Vec2))
(let [a (prev a (pool Teilchen :capacity 100))
      b (prev b (pool Teilchen :capacity 100))
      c (for-each [p a q b] (Teilchen :pos (+ p.pos q.pos)))]
  (output main (draw-points c :size 2.0)))''')
probe('9.2/14', 'Geometrie im Slot lesen', 'E-GPU-03', '''
(defrecord Ding (pos Vec3) (form Geometry))
(let [ds (prev ds (list Ding))]
  (output main (draw ds :color (fn [d] (if (> (count d.form) 3) (rgb 1 0 0) (rgb 0 1 0))))))''')
probe('9.2/15', 'sample mit Filter auf Int (braucht Typen)', UNGEBAUT, '''
(let [a (generate (rel 1.0) (fn [p] (round (* 8.0 p.uv.x))))]
  (output main (generate (rel 1.0) (fn [p] (sample a p.uv)))))''')
probe('9.2/16', 'String bauen im fn von generate', ('E-GPU-04', 'E-GPU-03'), '''
(output main (generate (rel 1.0) (fn [p] (count (format "{}" p.uv.x)))))''')
probe('9.2/4', 'Liste anlegen im fn von generate', 'E-GPU-04', '''
(output main (generate (rel 1.0) (fn [p] (count (list p.uv.x p.uv.y)))))''')
probe('9.2/16', 'String-Literal im fn von generate', 'E-GPU-04', '''
(output main (generate (rel 1.0) (fn [p] (if (= "a" "b") 1.0 0.0))))''')
probe('9.2/16', 'String-Feld im Slot lesen (Record bekannt)', 'E-GPU-03', '''
(defrecord Karte (pos Vec2) (titel String))
(let [ks (prev ks (list Karte))]
  (output main (draw ks :color (fn [k] (if (= k.titel "a") (rgb 1 0 0) (rgb 0 1 0))))))''')

probe('9.2/16', 'String von aussen im fn von generate gelesen', ('E-GPU-04', 'E-GPU-03'), '''
(let [titel (format "{}" (control nummer))]
  (output main (generate (rel 1.0) (fn [p] (if (= titel titel) p.uv.x 0.0)))))''')
probe('9.2/16', 'Events von aussen im fn von generate gelesen', ('E-GPU-04', 'E-GPU-03'), '''
(defisland ohr :tick 120
  :out [(beat (Events Float))]
  (send 1.0 -> beat))
(let [bs (port ohr beat)]
  (output main (generate (rel 1.0) (fn [p] (* p.uv.x (count bs))))))''')
probe('9.2/16', 'Liste von aussen im fn von generate gelesen', 'E-GPU-04', '''
(let [xs (list 1.0 2.0 3.0)]
  (output main (generate (rel 1.0) (fn [p] (* p.uv.x (count xs))))))''')

probe('9.2/16', 'Liste von aussen ueber bounded im fn von generate (erlaubt, E11)', FREI, '''
(let [xs (list 1.0 2.0 3.0)]
  (output main (generate (rel 1.0) (fn [p] (* p.uv.x (sum (bounded xs 8)))))))''')
probe('9.2/4', 'Seq aus neighbours im Koerper eines for-each ueber GPU-Pool (erlaubt, E11)', FREI, '''
(defrecord Boid (pos Vec2))
(let [old  (prev bs (pool Boid :capacity 1000))
      grid (spatial-grid old (fn [b] b.pos) :cell 0.1)
      bs   (for-each [b old]
             (let [nb (neighbours grid b.pos 0.1 :max 16)]
               (Boid :pos (+ b.pos (* 0.01 (fold (vec2 0.0 0.0) nb (fn [a o] (+ a o.pos))))))))]
  (output main (draw-points bs :size 2.0)))''')


def lauf(root):
    glob = G.library(Path(root))
    tmp = Path(tempfile.mkdtemp(prefix='zeilenprobe_'))
    rows, offen_ = [], 0
    for k, (zeile, name, erw, text) in enumerate(P):
        p = tmp / f'z{k:02}.fuga'
        p.write_text(text, encoding='utf-8')
        try:
            _, found = C.analyse(p, glob)
            codes = sorted({f['code'] for f in found})
        except Exception as e:
            codes = ['ABSTURZ ' + type(e).__name__]
        if erw == FREI:
            urteil = 'frei' if not codes else 'ZUVIEL'
        elif erw in (OFFEN, UNGEBAUT):
            urteil = erw
        else:
            urteil = 'gefunden' if any(c in erw for c in codes) else 'FEHLT'
        offen_ += urteil in ('FEHLT', 'ZUVIEL')
        rows.append((zeile, name, erw, codes, urteil))
    return rows, offen_


if __name__ == '__main__':
    rows, fehlt = lauf(sys.argv[1])
    from collections import Counter
    for zeile, name, erw, codes, urteil in sorted(rows, key=lambda r: (r[0].split('/')[0], int(r[0].split('/')[1]))):
        e = erw if isinstance(erw, str) else '/'.join(erw)
        print(f"{urteil:9} {zeile:7} {name:78} erwartet {e:34} ist {codes}")
    print(f'{len(rows)} Proben:', dict(Counter(r[4] for r in rows)))
    sys.exit(1 if fehlt else 0)
