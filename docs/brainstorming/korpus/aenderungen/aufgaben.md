# Änderungsaufgaben

Aufgaben, wie sie ein LLM oder ein Mensch an einem laufenden Programm bekommt. Geprüft wird die kleinste richtige Änderung: wie viele Stellen, bleiben IDs und Zustand erhalten, ist die Änderung als Diff lesbar.

## A1. Ein Control hinzufügen und benutzen (Korpus 01)

Aufgabe: "Mach die Körnung des Papiers regelbar."

Erwartete Änderung, zwei Stellen:

```diff
 (Control dissolve    :default 0.0 :range [0 1])
+(Control grain       :default 0.15 :range [0 1])
 ...
-                  (paper-grain 0.15))]
+                  (paper-grain (control grain)))]
```

Befunde:
- **A1.1** Die Presets `Looks` setzen `grain` nicht. Ist das ein Hinweis von `check` ("Control in keinem Preset") oder still in Ordnung?
- **A1.2** Kein Zustand betroffen. Der Swap muss ohne sichtbaren Sprung laufen, weil der Standardwert gleich der alten Konstante ist.

## A2. Ein Programm auf Ton reagieren lassen (Korpus 02 mit 04)

Aufgabe: "Die Partikel sollen bei jedem Schlag einen Stoß bekommen."

Erwartete Änderung: `(use korpus.audio)`, Port lesen, einen Wert einrechnen.

```diff
+(use korpus.audio)
 ...
+      kick (fold (* (prev kick 0.0) (exp (* -6.0 dt))) (port ohr beat)
+             (fn [v b] (max v b.strength)))
 ...
-                  (with p :pos (+ p.pos (* p.vel dt))
+                  (with p :pos (+ p.pos (* p.vel dt (+ 1.0 (* 3.0 kick))))
```

Befunde:
- **A2.1** `kick` steht wörtlich schon in Korpus 04. Dort ist es ein Name in einem `let` und nicht benutzbar. Was ein anderes Modul braucht, muss ein Operator oder ein Port sein. Das LLM muss entscheiden: kopieren oder 04 umbauen.
- **A2.2** `(use korpus.audio)` bringt die Island `ohr` und das Gerät `line-in` mit. Ein `use` hat also Wirkung nach außen (K11).
- **A2.3** `kick` ist ein CPU-Wert und wird im GPU-Körper gelesen. Das geht als Uniform, ohne dass der Autor etwas tut.

## A3. Ein Control umbenennen (Korpus 01)

Aufgabe: "Nenne `wobble` in `zittern` um."

Erwartete Änderung: fünf Stellen im Text (Deklaration, Verwendung im Bild, drei Presets, eine Bindung).

Befunde:
- **A3.1** Als Text sind das fünf Ersetzungen, und nichts sagt dem Compiler, dass es dasselbe Control ist. Journale, gespeicherte Presets und laufende Arbitration hängen an der ID. Umbenennen muss ein eigener Vorgang über MCP sein (`rename`), der die ID behält.
- **A3.2** Schreibt ein LLM den Text direkt um, entsteht ein neues Control mit Standardwert, und das alte verschwindet: sichtbarer Sprung auf der Bühne.
- **A3.3** Andere Module, die `wobble` benutzen, brechen. `rename` muss projektweit wirken.

## A4. Einen Teil in einen Operator herausziehen (Korpus 04)

Aufgabe: "Mach aus der Schlag-Erkennung einen wiederverwendbaren Operator."

```diff
+(defop kick-level [(beats (Events Beat)) (dt Float)] -> Float
+  (let [k (fold (* (prev k 0.0) (exp (* -6.0 dt))) beats
+            (fn [v b] (max v b.strength)))]
+    k))
 ...
-      kick  (fold (* (prev kick 0.0) (exp (* -6.0 dt))) beats
-              (fn [v b] (max v b.strength)))]
+      kick  (kick-level beats dt)]
```

Befunde:
- **A4.1** Der Zustand zieht von "main / kick" nach "main / Aufruf kick-level / k". Nach der Identitätsregel ist er weg. Hier harmlos (klingt in 200 ms ab), bei einer Leinwand nicht.
- **A4.2** Ein Refactoring über MCP (`extract`) könnte die Zuordnung alt → neu mitgeben. Aus dem Text allein ist sie nicht zu erkennen.

## A5. Eine Szene einfügen (Korpus 07)

Aufgabe: "Füge zwischen Partikel und Shader eine Szene Rauch ein."

Erwartete Änderung: Enum-Fall, Zweig im `xfade`, Cue, `use`.

Befunde:
- **A5.1** Vier Stellen in einer Datei, und die Cue-Nummern verschieben sich (3 wird 4). Cues brauchen stabile IDs neben der Nummer, sonst zeigen Bindungen und Marker auf den falschen Cue.
- **A5.2** Der neue Enum-Fall macht jedes `match` über `Scene` unvollständig. `check` muss alle Stellen nennen.
- **A5.3** Läuft die Show gerade in `Shader`: Der Zustand der Zweige hängt am Fall und nicht an der Position, also bleibt er. Das muss so festgelegt sein.

## A6. Eine Änderung rückgängig machen

Aufgabe: "Mach die letzte Änderung rückgängig", nachdem ein Swap Zustand zurückgesetzt hat.

Befunde:
- **A6.1** Der Text ist wieder der alte, der Zustand nicht. Soll ein Rückgängig auch den Zustand von vor dem Swap wiederherstellen? Dafür müsste jeder Swap einen Snapshot ablegen.
