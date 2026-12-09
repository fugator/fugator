---
status: draft
date: 2026-12-01
---
# Fuga: der Kern, zusammengeschrieben

Arbeitsdatei zu Schritt 3 des Vorgehens (`abgleich.md`, Abschnitt 0). Sie führt E1 bis E15 und die Wurzeln W1 bis W10 zu einem Text zusammen, in der Ordnung der künftigen Spezifikation v0.3 (Kapitel 2 und 4 bis 8). Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er. Hot-Swap (E16 bis E19) gehört zu ND und steht hier nur, wo eine Regel des Kerns darauf verweist. In Klammern steht die Quelle jeder Regel. Abschnitt 10 nennt, was beim Zusammenschreiben nicht zusammenpasste: Folgerungen, die hier schon eingearbeitet sind, und die kleinen Entscheidungen K1 bis K6 (entschieden am 01.12.2026).

## 1 Formen

### 1.1 Kernformen

| Gruppe | Formen |
| --- | --- |
| Definitionen | `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland` |
| Ausdrücke | `fn`, `let`, `if`, `match`, `for-each` |
| Zustand und Takt | `prev`, `reset-when`, `every-when` |

Das sind 16 Formen; `|>` ist nach K2 eine Umschreibung. Getrennt geführt wird `frame`, die Gruppierung im Graph ohne eigene Bedeutung (v0.2; im Korpus unbenutzt).

Was bestimmt, ob ein Teil des Programms läuft, ist immer eine Form und nie ein Operator, weil die Argumente eines Operators immer berechnet werden: `if`, `match`, `for-each`, `reset-when`, `every-when` (E7, E14).

Nachtrag vom 02.12.2026 (NE Schritt 1, `ne-abschluss.md` 5.2b): Dazu kommt `catch` als siebzehnte Kernform; `(try e :else y)` und `(try e :hold start)` sind Umschreibungen darauf. Ein Ausdruck, der scheitert, hat in diesem Tick keinen Wert, und was seinen Wert braucht, läuft in diesem Tick nicht; `catch` ist die Form, die das begrenzt. `catch` ist kein Segment der Stelle.

Nachtrag vom 03.12.2026 (NF Schritt 1, `nf-abschluss.md` Abschnitt 3): Der Satz bleibt. Einen Parameter für Stücke mit Zustand (`Op`, N24.1) gibt es nicht; Zustand je Element schreibt das Programm mit `for-each … :key`, und eine Bibliothek liefert dafür Daten. Der Satz meint Kontexte mit Zustand und Wirkungen: Ob und wie oft ein reiner Delegate aufgerufen wird, bestimmt der Operator, und für das Ergebnis ändert es nichts.

### 1.2 Umschreibungen

Eine Umschreibung hat keine eigene Bedeutung; sie steht für Kernformen und Operatoren. Stellen für die Zuordnung beim Hot-Swap werden am umgeschriebenen Baum gebildet (W2 Regel 6).

| Schreibweise | steht für | Quelle |
| --- | --- | --- |
| `(when c k)` | `(if c k (nothing))`, nur für Wirkungen | E7; K4 |
| `(hold-when c k)` mit Startwert | `(let [v (if c k (prev v start))] v)` | E7, E14, H6 |
| `(every n k)` | `(every-when (pulse-every n) k)` | E14 |
| `(prev x start :reset c)` | `(if c start (prev x start))`, wirkt nur auf diesen Leser | E5 |
| `:on-enter :reset`, `:inactive :reset` | `(reset-when (entered?) k)` | E7, W9 |
| `(xfade gewichte (Muster k) …)` | ein `if` pro Zweig (läuft bei Gewicht über 0) und das gewichtete Mittel über `lerp` | W9 |
| `(xfade wert :time t …)` | `xfade` über die Gewichte, die ein Operator der Bibliothek mit Zustand aus `wert` macht | W9 |
| Lifting `(f a b)` über Raster | `(generate größe (fn [p] (f (texel a p.px) (texel b p.px))))` | E9 Regel 7 |
| `(derive I T)` | `instance I T`, feldweise | W10, K18; K5 |
| `(\|> a (f b))`, `(\|> xs (for-each [x] k))` | `(f a b)`, `(for-each [x xs] k)` | W2 Regel 6, K14; K2 |

### 1.3 Eingebaute Operatoren und Werte

Keine Formen, aber Träger von Regeln des Kerns:

- Schleifen und Sammlungen: `fold`, `iterate`, `iterate-until`, `iterate-all`, `filter`, `merge`, `append`, `range`, `bounded`, `neighbours`, `pool`, `with` (E2, E10, E11, K13).
- Aggregate: `sum`, `mean`, `count`, `any`, `all`, `min-of`, `max-of` (E9 Regel 16).
- Raster: `generate`, `texel`, `sample`, `select`, `readback`, `draw`, `mips` (E9, E10, E12).
- Zustand: `(entered?)`, `stored`, `delay`, `history` (E6, E7, E1; `history` siehe K6).
- Im Tick feste Werte: `now`, `tick-dt`, `tick-rate`, Controls (E2, E13, E14).
- Identität und Zufall: `event-id`, `new-id`, `id-of`, `random`, `hash` (E8).
- Wirkungen: `send`, `output`, `Save` (E2, E6; die vollständige Liste gehört zu NG).

Nachtrag vom 03.12.2026 (NF Schritt 2, `nf-abschluss.md` Abschnitt 4): Im Tick fest ist alles, was Fuga-Code liest, also auch Ports von Islands und die Ausgänge von Deklarationen (Quellen und Geräte, Abläufe, `Stored`, Inhalte, die Venue; K22). `tick-dt`, `tick-rate`, `(entered?)`, `random` und `new-id` hängen dazu am Kontext des Aufrufs, `(rel k)` an der Bezugsgröße der Island. Lesen darf das jeder Operator (3 Nummer 8).

### 1.4 Deklarationen

Eine Deklaration ist ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf; der Kopf ist der Record-Typ (W6, D1). Kleingeschriebenes `def…` bleibt den Definitionen des Kerns vorbehalten. Geräte, Verbindungen, Dienste und Streams sind Deklarationen; sie gehören dem Host und sprechen mit Islands über Ports (W5, E18). Die Daten der Show-Deklarationen sind Werte, Ausdrücke und Delegates darin sind Programm (W8 Regel 3) und müssen rein sein (W3, W5 Regel 2). Nachtrag vom 02.12.2026 (NE Schritt 2, `ne-abschluss.md` 6.1b): Fehlt einer Geräte-Deklaration eine Angabe, die nur den Host betrifft (Adresse, Port, Pfad), ist das Gerät "nicht eingerichtet" und für das Programm ein Gerät, das nicht da ist; fehlt eine Angabe, die den Typ bestimmt, ist die Deklaration eine Baustelle. In `:develop` bleibt ein Gerät offen, solange es deklariert ist, auch wenn niemand es mehr benutzt; verschwindet die Deklaration, liegt es eine Schonfrist lang beiseite. Nachtrag vom 03.12.2026 (NF Schritt 1): Ein `fn` in einem Eintrag einer Deklaration steht an einem festen Ort; ein Eintrag mit `fn` ist Struktur. Ein Record-Typ mit einem Funktionsfeld lässt sich nur in einer Deklaration bauen. Wer eine solche Deklaration im Code benutzt, nennt sie beim Namen (`(run Modus …)`), und der Name steht dort fest wie ein Funktionswert. Ausnahme von "müssen rein sein": der Körper einer Deklaration, die ihn in einer eigenen Island laufen lässt (`Test … :run`; Schreibweise an NM). Nachtrag vom 03.12.2026 (NF Schritt 2): Wertet der Host Ausdrücke und Delegates einer Deklaration außerhalb eines Ticks aus (Routen, Filter), müssen sie umgebungsfrei sein. Wird eine Deklaration in einer Island ausgewertet (`run`; Bedingungen, die die Island `show` prüft), lesen ihre Delegates in deren Kontext; die Deklaration hat dann ein abgeleitetes "liest", und wer sie im Code nennt, bekommt es an diesem Ort als Eingänge dazu. Wer auswertet, sagt die jeweilige Deklaration (NK, NI).

### 1.5 Was es nicht gibt

| Form oder Name | Ersatz | Quelle |
| --- | --- | --- |
| `state` | `prev` | E1 |
| `:accumulate`, `:until` am `for-each` | `fold`, `iterate-until` | E2 |
| `reduce` als Operator, auch in Leitprinzip 4 von v0.2 | `fold`, benannte Aggregate | E2; X4 |
| `scan` | `iterate-all`; der Name bleibt frei | E10 |
| `lifecycle` | `(when (entered?) …)`, `falling`, `removed`, `retain` | E7, E3 |
| `defprocess` als Node mit State | `defop`; Zustand wird abgeleitet | W3 |
| stilles Lifting über Listen | `for-each`, im Kreis mit `:wrap true` | W4 |
| `defactor`, `defmessages`, `defbehaviour`, `defsupervisor`, `defstream`, `defgenerator`, Deklaration `Actor` mit `:handle` | Deklarationen und Islands | W5 |
| `:on :gpu \| :cpu`, `:compute`, Platzierung nach Kosten | Ort folgt aus Typ und Stelle | W7 |
| `defsignal` | `Signal`; der Auslöser in `21` ist ein `Trigger` | W6, N35.2; X9 |
| `switch`, `repeat`, `loop`, `yield` | `match` oder `xfade`; `iterate` oder `for-each` über `(range n)`; `iterate-until` mit `:max`; der Wert des Körpers | E2, W9; K3 |
| IDs in der Datei | Handles im Modell; Zuordnung nach E16 | W1 |

## 2 Schreibweise

1. `(let [name ausdruck …] körper)`. Jeder Name wird in einem `let` genau einmal gebunden; Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig (W10, E5).
2. `(defop name [(p Typ) …] -> Typ körper)`: ein Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record (W10). Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu` (W3, W7).
3. `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor. Angaben am Feld: `:else wert`, `:was [alt …]`; am Record `:version n` (W10, E17).
4. `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. `Ok`, `Err`, `Some`, `None` ebenso (W10).
5. `(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).
6. `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)` (W10).
7. `(module name)`, danach `(use a b c)` (W10; `:only`, `:as`, Sichtbarkeit: NH).
8. `(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`; `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `:tick (block 512 :of 48000)` (W10, E13, K20).
9. `(send wert -> port)` (W10).
10. Die Datei ist die Wahrheit. Ob `let`, verschachtelt oder `|>`, entscheidet, wer schreibt; Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer (W2).
11. Parameter und Argumente: siehe K1.
12. Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`. Wirkungen geschehen in Textreihenfolge (K4; frühe Festlegung "die Textreihenfolge bestimmt die Ausführung", v0.2 Kap. 6, G12; Einzelheiten NG).
13. `_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste: "fehlt noch". In einem Muster heißt `_` "egal" (Nummer 5). Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte (1.1, Nachtrag); es ist keine Kernform und kein Fehler. Ein offener Eingang im Graph ist ein Loch, ein Node ohne Verbraucher eine unbenutzte Bindung; so hat jeder Stand des Graphen einen Text (NE Schritt 2, 02.12.2026, `ne-abschluss.md` 6.1a; Zeichen und Wort vorläufig).

## 3 Definitionen und Typen

1. Es gibt eine Definitionsform für Operatoren, `defop`. Ob ein Operator Zustand hat, leitet der Compiler ab: Er hat Zustand, wenn in seinem Körper eine Zelle entsteht (`prev` auf eigene Namen, `every-when`, `(entered?)` in einem eigenen Zweig, `for-each` mit Zustand im Körper, nativer Zustand) oder wenn er einen Operator mit Zustand aufruft. Rein ist er ohne Zustand und ohne `send` (W3, E2). Nachtrag vom 03.12.2026 (NF Schritt 2, `nf-abschluss.md` Abschnitt 4): Lesen macht einen Operator nicht unrein (K9). Dazu kommt ein zweites Wort: Umgebungsfrei ist ein Operator, der rein ist und nichts liest; sein Ergebnis hängt nur an den Argumenten und am Programm. Beides leitet der Compiler ab.
2. `:pure` und `:gpu` am `defop` sind freiwillige, geprüfte Zusagen; verletzt der Körper sie, steht der Fehler an der Definition (W3, W7). Nachtrag vom 03.12.2026 (NF Schritt 2): Es bleibt bei diesen zwei Zusagen. Für "umgebungsfrei" gibt es keine; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen. An `defnative` heißt `:pure` dasselbe; ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente (Schreibweise und Prüfung: NJ).
3. Methoden von Interfaces sind immer rein (W3). Nachtrag vom 03.12.2026 (NF Schritt 2; ändert W3 Regel 5): Sie sind umgebungsfrei. Sonst hinge an der gewählten Instanz, was ein generischer Operator liest, und Methoden ruft auch die Bibliothek auf (`Lerp` in `xfade` und `:read :interpolated`; `Eq`, `Hash`, `Ord` an Schlüsseln).
4. `fn` ist ein Delegate. Er definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen (E2, E5). Nachtrag vom 03.12.2026 (NF Schritt 1, `nf-abschluss.md` Abschnitt 3; ersetzt den Satz "Ein zweiter Typ `Op` für übergebene Operatoren mit Zustand ist Sache von NF"): Einen zweiten Typ gibt es nicht. Funktionen sind Programm, keine Daten: Der Code eines Funktionswerts steht an jedem Aufruf beim Übersetzen fest. Ein Funktionswert (ein `fn`, der bloße Name eines reinen Operators, ein Funktionsparameter) steht nur an einem Namen, als Argument, als Vorgabe eines Parameters, als Ergebnis eines Operators oder eines `fn` und in einem Eintrag einer Deklaration. Eine Form liefert nie eine Funktion, außer `let` und `fn`. Funktionstypen stehen nur in Signaturen und in Feldern von Deklarationen; keine Typvariable steht für einen; Funktionen lassen sich nicht vergleichen und erfüllen kein Interface. Der Typ ist `(Fn [A] B)`. Ein `fn` fängt jeden Wert ein, der an seinem Ort sichtbar ist; eingefangene Werte zählen wie Argumente (fehlt einer, läuft der Operator nicht, der die Funktion bekommt). Was am Kontext hängt (`tick-dt`, `tick-rate`, `(entered?)`, `random`, `new-id`), liest eine Funktion dort, wo sie steht, nicht dort, wo sie aufgerufen wird. Im rekursiven Aufruf steht als Funktionsargument der Parameter selbst oder eine Funktion, die keinen Funktionsparameter einfängt.
5. Eine Typvariable steht für jeden Typ, auch für eine Liste (W4).
6. Rekursion ist nur reinen Operatoren auf der CPU erlaubt; die Tiefe ist zur Laufzeit begrenzt, eine erreichte Grenze ist ein Fehlerstatus (N31.2, F19). Nachtrag vom 02.12.2026 (NE): Das ist ein Fehler; der Ausdruck hat in diesem Tick keinen Wert. Dasselbe gilt für die Größe eines Werts (NE 6.6): Über der Größengrenze entsteht er nicht. An der Zeit scheitert dagegen nichts.
7. Der Startwert eines `prev` bestimmt den Typ der Zelle (E1).
8. Lesen (NF Schritt 2, 03.12.2026). Jeder Operator darf lesen: Zeit und Kontext (`now`; am Kontext des Aufrufs `tick-dt`, `tick-rate`, `(entered?)`, `random`, `new-id`; die Bezugsgröße der Island für `(rel k)`) und was in der Show einen Namen und einen Ausgang hat (Controls, Ports von Islands, die Ausgänge von Deklarationen; die Form dafür gehört NG, K22). An der Signatur steht davon nichts. Der Compiler leitet ab, was ein Operator liest, samt dem, was er aufruft; Registry, `explain` und Editor zeigen es bei der Signatur, der Graph als Drähte von außen (K10, P.10, G7). Lesen ist ein Eingang am Ort des Aufrufs, kein Zustand und keine Wirkung, und verbraucht nichts: Zwei Aufrufer lesen denselben Port und sehen dasselbe, jeder mit eigenem Zustand (P.9). Was Fuga-Code liest, steht im Tick fest und hat immer einen Wert. `:read :interpolated` zählt als Zustand. Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar. Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten; die Liste der abgeleiteten Eigenschaften steht in 9.4.
9. Ein Parameter ist strukturell, wenn ein Literal an ihm eine Strukturstelle ist (W8 Regel 4): wenn sein Wert im Körper oder in einem aufgerufenen Operator Menge, Zuordnung oder Gestalt von Zellen und Ressourcen bestimmt oder neuen Code verlangt. Funktionsparameter sind es immer. Der Compiler leitet es durch Aufrufe hindurch ab; die Werkzeuge zeigen es, bevor jemand den Wert ändert. Ob dort ein laufender Wert stehen darf, sagt der Ort, an den er fließt (eine Rastergröße ja, ein Typ oder ein Takt nein). Live faltet der Compiler nur über Strukturstellen (NF Schritt 2, 03.12.2026; `:const`: NF Schritt 3).

## 4 Zustand

### 4.1 `prev`

1. `prev` ist die einzige Zustandsform. `(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start` (E1, E5).
2. Der Kontext eines Namens ist der Ort seiner Definition: `let`, wo es steht; Parameter, die Aufruf-Instanz; Name im Körper eines `for-each`, die Element-Instanz; Name aus einem Muster, der Zweig. Für einen Ausdruck ohne Namen ist es der Ort des `prev` (E5).
3. Es gibt eine Zelle pro Name. Verschiedene Startwerte pro Leser sind erlaubt, `check` gibt einen Hinweis (E5, F13).
4. Vorwärtsverweise gibt es nur in `prev`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let` (E1, E5, F02).
5. Ein Kreis im Graph muss durch ein `prev` laufen. Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht (E1, F01, F12). `readback` zählt für die Kausalität wie `prev` (E10).
6. Existenz und Aktivierung: Zustand existiert, solange sein Kontext existiert (ein Zweig immer, ein Element-Körper, solange der Schlüssel vorkommt). Er läuft nur, wenn der Kontext aktiv ist, sonst friert er ein. Das gilt für alles, was in einem Zweig definiert ist, auch für dort aufgerufene Operatoren mit Zustand (E1, E5). Nachtrag vom 02.12.2026 (NE Schritt 3, `ne-abschluss.md` Abschnitt 7): Ob Zustand läuft, hängt nie daran, ob jemand seinen Wert braucht oder ansieht. Was keinen Zustand hat und von keiner Senke, Wirkung oder Zelle aus erreicht wird, wird nicht gerechnet, außer solange jemand es ansieht (nur in `:develop` und `:rehearsal`). Dazu die neunte Invariante: Hinsehen ändert nichts. Nachtrag vom 03.12.2026 (NF Schritt 3, erster Teil, `nf-abschluss.md` Abschnitt 5): Es zählt der Bedarf in diesem Tick (7 Nummer 13). Dazu die elfte Invariante: Gehalten gleich.
7. Identität aus Kontext und Name; `prev` über einem Ausdruck ohne Namen gibt eine Warnung (E1, W04). Wie Zustand eine Programmänderung überlebt, regelt ND.
8. In-place ist eine Optimierung; `explain` zeigt, ob kopiert wird (E1, E8; das Verhältnis zum Rückrollen bei Fehlern ist X3, NE). Nachtrag vom 02.12.2026 (NE Schritt 1, X3 erledigt): Eine Zelle behält ihren Wert, bis ihr neuer feststeht; auch `prev` mit nur einem Leser hält ihn bis zum Ende des Ticks. An Arbeitswerten im Tick bleibt in place erlaubt. Nachtrag vom 02.12.2026 (NE Schritt 2, `ne-abschluss.md` 6.5): Eine Zelle nimmt nichts an, was nicht endlich ist. Statt NaN oder Unendlich behält sie ihren alten Wert (je Zahl, Vektor, Farbe oder Texel; endlich im Format der Zelle), gezählt und gemeldet; abschaltbar an der Island (`:nan-guard false`).
9. Lange Verzögerungen über den nativen Operator `delay`. Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu). Nachtrag vom 02.12.2026 (NE Schritt 2, `ne-abschluss.md` 6.1b): In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter. Nachtrag vom 02.12.2026 (NE Schritt 2, `ne-abschluss.md` 6.4): Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt. Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.

### 4.2 Startwerte, `Stored`, `:resume`

1. Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet. Quellen sind erlaubt, Operatoren mit Zustand nicht (E6).
2. Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung (E6, E11).
3. `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen wird mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`. In `:exact`-Islands steht jede Änderung im Journal (E6).
4. `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored` (E6).
5. Ein geänderter Startwert wirkt im Betrieb nicht von selbst; der Plan nennt ihn, und es gibt die Aktion "Zustand neu starten" (E6).

### 4.3 `reset-when`

`(reset-when c körper)`: In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in den Instanzen eines `for-each` und in nativen Operatoren (E4).

### 4.4 Eintritt

1. `(entered?)` ist ein im Tick fester Wert: wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war. Kontext ist der nächste umgebende Zweig von `if` oder `match` oder der Element-Körper; für einen Operator die Aufrufstelle; für einen Delegate der Ort, an dem er steht (E7).
2. Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt. Im `for-each` ist ein neuer Schlüssel oder Index ein Eintritt, auf der GPU eine neue Generation des Platzes (E7).
3. Ein `reset-when` um einen Kontext löscht dessen Vorgeschichte; innerhalb ist es durchsichtig. In einem langsameren Kontext gilt der Eintritt bis zur nächsten Aktivierung des Lesers (E7, E14).
4. Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume` (E7; was ein Swap als Eintritt zählt, regelt E16 Regel 6).
5. Das Bit ist Zustand des umgebenden Kontexts. In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt (E7).
6. Es gibt keinen Austritt im Kern. Bibliothek auf `prev`: `first?`, `age`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed` (E7). Kanten-Operatoren feuern nie bei ihrer Entstehung (B1 Regel 4).

### 4.5 Zustand pro Element

1. Zwei Formen: die Liste im `prev`, und Zustand im Element-Körper (`prev` oder ein Operator mit Zustand im `for-each`) (E3).
2. Zustand im Element-Körper lebt, solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt; danach gilt wieder der Startwert. Ausblenden über `retain` (E3).
3. Schlüssel sind Ganzzahl, String, `Id` oder Enum. Bei doppelten Schlüsseln bekommt das erste Element den Zustand, dazu ein Fehlerstatus (Nachtrag vom 02.12.2026, NE: eine Warnung zur Laufzeit; das Programm rechnet weiter). Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge (E3, F15, W02). `:key` ohne Zustand im Körper gibt einen Hinweis (W05).
4. Zustand im Körper eines `for-each` über Events ist ein Fehler (E3, F08).
5. Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt (S5, W01).

### 4.6 Identität und Zufall

1. `Id` ist ein CPU-Typ: vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig. Quellen: `(event-id e)`, `(new-id salz…)`, `(id-of teil…)`. In GPU-Sammlungen ist die Identität Platz plus Generation (E8).
2. `(random salz)` kommt aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Session. `(hash …)` hängt nur an den Argumenten. Im Pixel-Delegate ist die Position als Salz nötig (E8, E9). Nachtrag vom 03.12.2026 (NF Schritt 2): `random` und `new-id` lesen Tick und Kontext und sind nicht umgebungsfrei; `hash`, `id-of` und `event-id` sind es. Wer einen Wert nur aus einem Seed will, nimmt `hash`; der Name für eine Zahl zwischen 0 und 1 daraus gehört NM und soll sich von `random` deutlich unterscheiden (`31` hat beides verwechselt).

## 5 Sammlungen und Schleifen

### 5.1 Arten

| Art | Eigenschaft | Quelle |
| --- | --- | --- |
| Liste, Map | persistente Strukturen auf der CPU; kein Operator kopiert eine ganze Liste | E8 |
| `Seq` | begrenzte, nicht gespeicherte Folge (`range`, `neighbours`, `bounded`); wird zur Liste, wo gespeichert wird (auf der CPU von selbst, auf der GPU ein Fehler) | E11 |
| Pool | feste Zahl Plätze, belegt oder leer, Records fester Größe, Identität Platz plus Generation; liegt auf der GPU, außer er trägt `:domain :cpu` | E11, W7 |
| `(Events T)` | leben einen Tick, mit Position in der Tick-Ordnung; `merge` führt Ports in dieser Ordnung zusammen | E2 |

Ein Raster ist keine Sammlung (E9). Grundsatz: Raster werden geliftet und nie durchlaufen; Sammlungen werden durchlaufen und nie geliftet (W4).

### 5.2 `for-each`

1. `for-each` ist die einzige Form pro Element. Das Ergebnis ist der Wert des Körpers pro Element (E2).
2. Angaben: `:index i`, `:key ausdruck`, `:wrap true`. Mehrere Sammlungen laufen bis zur kürzesten Länge. Mit `:wrap true` bestimmt die erste die Länge, alle weiteren werden im Kreis gelesen; ist eine leer, ist das Ergebnis leer; `:index` und `:key` beziehen sich auf die erste (E2, W4).
3. Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each` (W4).
4. Über einen Pool: über belegte Plätze, Ergebnis mit gleicher Belegung, `:index` ist die Platznummer, kein `:key`, nie über zwei Pools (E11, F14).
5. Über eine `Seq` entsteht wieder eine `Seq`; Zustand im Körper hängt am Index und geht nur auf der CPU (E11).

### 5.3 Eingebaute Operatoren mit Delegate

1. `filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, `:max` ist Pflicht), `iterate-all` (alle Stufen samt Startwert). Der Delegate ist rein (E2, E10, F10).
2. Grundoperatoren der Bedeutung sind `fold` und `iterate-until`; `filter` und `iterate` sind darüber definiert (E2).
3. Aggregate nehmen genau eine Sammlung und keinen Delegate, mit fester Reihenfolge im Baum. `:else` ist Pflicht bei `mean`, `min-of`, `max-of` (E2, E9 Regel 16, E11; Name nach N11).
4. `filter` über einen Pool leert Plätze und schiebt nicht zusammen. `append` füllt den niedrigsten freien Platz zuerst und erhöht die Generation; ist der Pool voll, verfallen neue Elemente oder es gilt `:overflow :ring`. `fold` über einen Pool geht nur auf der CPU (E11).

## 6 Raster und GPU

### 6.1 Ort

1. Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle, an der sie steht. GPU-Werte sind Raster und Pools ohne `:domain :cpu`. GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit `:gpu` (W7).
2. Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie einen `readback` ein. Stattdessen steht ein Fehler an der Stelle, die es verlangt, mit dem Ausweg (W7). Die Liste steht in Abschnitt 9.2.
3. Übergänge sind sichtbar: zur GPU durch Benutzung eines CPU-Werts in einem GPU-Körper (Uniform oder Upload), zurück nur über `readback` (W7, E10).
4. Optimierungen verschieben nur, was keinen Zustand trägt (W7).

### 6.2 Raster

1. Ein Raster ist ein Wert in null (`GpuValue`), zwei (`Texture`) oder drei (`Volume`) Dimensionen; die Dimension folgt aus dem Typ der Größe. Es gibt kein `for-each` über Pixel (E9 Regel 1).
2. `generate` ist die Grundform: `(generate größe (fn [p] …))`, der Delegate ist rein, `p` trägt `.px`, `.uv` oder `.uvw` und `.size` (E9 Regel 6).
3. Lifting ist Kurzschreibweise über `texel` und gilt nur für Texel-Operatoren: rein, nur Texel-Typen, keine Raster-Parameter, keine Delegates. `if` und `match` werden nicht geliftet; pro Pixel wählt `select`. Größen und Dimension müssen gleich sein; null Dimensionen passen zu allem (E9 Regeln 7 bis 9 und 13; F06, F09, F11).
4. Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind; sonst prüft die Laufzeit. Jede Island hat eine Bezugsgröße für `(rel k)`; umgerechnet wird nur am Ausgang (E9 Regeln 5 und 12).
5. Jeder Ausdruck bedeutet ein fertiges Raster. "Pass" ist kein Begriff der Sprache; Verschmelzen ist Optimierung (E9 Regel 10).
6. Zustand pro Pixel ist `prev` auf dem ganzen Raster (E9 Regel 11).
7. Records als Texel bedeuten einen Record aus Rastern. Randregel pro Lesezugriff `:edge :clamp | :zero | :wrap | :mirror`. Formate folgen dem Texel-Typ, `:format` überschreibt. `sample` filtert nur mischbare Typen (E9 Regeln 2, 3, 14, 15).

### 6.3 Schleifen, Bedingungen, Readback

1. Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU. Die Zahl der Elemente und alles pro Pixel oder Element darf auf der GPU liegen (E10).
2. `iterate`, `iterate-until` und `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes. Ist die Schrittzahl kein Literal, ist `:max` Pflicht. Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (E10, F16).
3. Die Bedingung einer Form liegt auf der Ebene, auf der die Form steht: auf oberster Ebene ein CPU-Wert, im Körper eines `for-each` über einen GPU-Pool der Wert des Elements (E8). Ein `if` auf oberster Ebene spart den Pass, `select` rechnet beide Seiten (E10).
4. `(readback g start)` steht nur auf oberster Ebene: `:latest` oder `:delay k`. In einer `:exact`-Island ist es ein Fehler (E10). Nachtrag vom 02.12.2026 (NE Schritt 3): `readback` ist Zustand und läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht. So wird ein GPU-Wert ausgeleitet, der in jedem Modus zu sehen sein soll.

### 6.4 Zeichnen

1. Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe und in Delegates nie lesbar (E12, F17). Sie wird nur bei anderem Wert neu hochgeladen (E12); seit NF Schritt 3 gilt das für jede Sammlung und jedes Bild, die von der CPU auf die GPU gehen (7 Nummer 14).
2. `draw` ist ein eingebauter Operator: Instanzen aus Liste, Pool, `Seq` oder den Texeln eines Rasters; Slots sind Delegates mit Ebene; `:into` zeichnet auf ein vorhandenes Ziel; Mischen `:over`, `:add`, `:max`, `:replace`. `generate` holt, `draw` schreibt (E12).
3. `Color` ist linear und vormultipliziert (E12).
4. Offen: der Koordinatenraum für 2D (E12).

### 6.5 `explain`

`explain` liefert Daten (Passes, Raster mit Größe, Format und Speicher, Doppel-Buffer mit Grund, Readbacks, Ort), auch über MCP und in Tests prüfbar. Die Zahlen gehören nicht zur Bedeutung des Programms (E10). Nachtrag vom 03.12.2026 (NF Schritt 3, erster Teil): Dazu zeigt `explain` je Ausdruck, der nicht klein ist, wie oft er läuft und warum ("läuft nicht", "einmal", "bei Änderung von …", "in jedem Tick, wegen …", "mit seinem Verbraucher"), und was steht, seit wann und mit wie viel Speicher; stehende Raster zählen ins Budget.

## 7 Takte und Islands

1. Zustand, den ein Programm führt, liegt immer in einer Island, die eingebaute Island `show` eingeschlossen (W5, E15).
2. Zwei Arten Takt, eine Quelle pro Island: das Raster der Show-Zeit (`:tick 120`, Klang mit `:tick 48000 :block 256`) und der Bildtakt (`:tick :display`). Die Island im Block-Takt bleibt als eigene Art (E13).
3. Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt (E13; K11, K12, P.3: NH).
4. `tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island und hängt nie an der Zeit einer Timeline. Außerhalb von `:exact` gilt `:max-dt` (E13).
5. Eine Island im Bildtakt ist nie `:exact`. Rückstand: `:exact` rechnet alle Ticks nach, sonst `:on-overrun :catch-up` oder `:skip` (E13). Nachtrag vom 02.12.2026 (NE Schritt 2, `ne-abschluss.md` 6.6; ändert E13): Aufholen ist für jede Island begrenzt (`:max-catchup`). Darüber lässt auch eine `:exact`-Island Ticks aus; welche, steht im Journal, `tick-dt` wächst entsprechend, und `:max-dt` gilt dann auch dort. An der Island steht außerdem die harte Grenze für die Rechenzeit eines Ticks (Hänger) und die Größengrenze für einen Wert; Wörter offen.
6. Zustellung: erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist; in `:exact`-Islands steht er im Journal. Zwischen Islands wird nie im selben Tick gelesen (E13, E15). Nachtrag vom 03.12.2026 (NE Schritt 4, `ne-abschluss.md` 8.2): Für eine nicht exakte Island steht die Zustellung ebenfalls im Journal, als Nummer des sendenden Ticks, zusammen mit allem, was sie sonst von außerhalb liest, soweit es leicht ist (die Zeiten ihrer Ticks, Werte und Events von Geräten, Status, `ready`, `Stored`, angekommene `readback`, Grenzwerte von schwer nach leicht). Die Zusage von `:exact` ändert sich nicht.
7. Wert-Ports lesen `:latest` (Standard) oder `:all`; vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler. Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele (E15, F20).
8. Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz). Es wird nicht von selbst geglättet (E15).
9. `(every-when c körper)`: Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen hält der Wert. `tick-dt` im Körper ist die Summe seit dem letzten Lauf. Events direkt im Körper zu lesen ist ein Fehler; Wirkungen im Körper geschehen nur, wenn er läuft (E14). Nachtrag vom 03.12.2026 (NF Schritt 2): Der Fehler gilt durch Operatoren hindurch (ein aufgerufener Operator, der Events liest) und für eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird.
10. Drei Arten Lücke: `if`, `match` und `hold-when` sind Pause (die Zeit steht); `every-when` sind gröbere Schritte (die Zeit läuft als Summe weiter); ein fehlender Schlüssel im `for-each` ist das Ende der Instanz (E14). Nachtrag vom 02.12.2026: Ein fehlender Wert nach einem Fehler ist eine vierte Art und verhält sich wie Pause; eine fehlende Sammlung beendet keine Instanz (`ne-abschluss.md` 5.2b Regeln 2 bis 5).
11. Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (W5 Regeln 4 und 5).
12. Was eine Island liest, sind die "Eingänge des Ticks" aus N1: was in ihrem Kopf steht und was die Operatoren lesen, die sie aufruft (NF Schritt 2, 03.12.2026). `check` und der Preflight nennen es je Island; daraus folgt, was das Journal für sie trägt (Nummer 6), und der Plan eines Swap nennt, was sie neu liest und was nicht mehr. Der Hinweis auf ein ungeglättetes Zahlen-Control im Sample-Takt (E15) gilt auch, wenn ein aufgerufener Operator es liest. Ob der Kopf vollständig sein muss, entscheidet NG (K12).
13. Gebraucht in diesem Tick (NF Schritt 3, erster Teil, 03.12.2026; beantwortet P15 aus NE). Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht. Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft; ein Operator braucht alle seine Argumente (NE 5.2b Regel 2). Ein Fehler in etwas, das in diesem Tick niemand braucht, existiert in diesem Tick nicht. Wer einen Teil in einen Operator herauszieht, macht aus einem Namen, den nur ein Zweig braucht, ein Argument, das immer gebraucht wird.
14. Rechnen nur bei Änderung (NF Schritt 3, erster Teil). Ein reiner Ausdruck wird nicht neu gerechnet, solange sich seit seiner letzten Auswertung keiner seiner Eingänge geändert hat; sein Wert bleibt stehen. Das ist zugesagt für alles, was nicht klein ist (was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert), und für das Hochladen einer Sammlung oder eines Bildes auf die GPU. Ging ein Eingang hin und zurück, darf die Runtime neu rechnen. Eingänge sind Argumente, Eingefangenes, Gelesenes und die Literale im Ausdruck. Ein Wert ändert sich, wenn er neu gerechnet oder neu geliefert wird und danach bitweise ein anderer ist als davor. Ein Wert auf der GPU und ein undurchsichtiger Wert aus nativem Code gelten als geändert, sobald sie neu gerechnet oder geliefert wurden. Eine Funktion hat sich geändert, wenn sich etwas geändert hat, das sie einfängt oder liest; ebenso eine Deklaration, die ein Aufruf nennt. `now`, `random` und `new-id` ändern sich in jedem Tick.
15. Klein. Für kleine Rechnungen ist nichts zugesagt. Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element. Verschmelzen darf die Runtime überall, wo alle Teile an denselben Eingängen hängen; Kleines auch mit einem Verbraucher, der öfter läuft. Auf der CPU ist nichts klein, was über eine Sammlung läuft. "Klein" ist eine abgeleitete Eigenschaft (9.4).
16. Je Kontext. Was steht, gehört zum Ausdruck in dem Kontext, in dem er gerechnet wird, und lebt so lange wie dieser Kontext, wie eine Zelle: je Aufruf eines Operators, je Zweig, je Element eines `for-each`. Eine Funktion wird dort gerechnet, wo sie aufgerufen wird. In den Durchläufen von `fold` und `iterate`, in rekursiven Aufrufen, in GPU-Körpern und wenn nativer Code eine Funktion aufruft, bleibt nichts stehen. Ein inaktiver Zweig behält, was in ihm steht; ein Zweig mit Reset beim Eintritt darf es nach dem Verlassen freigeben (E3).
17. Zustand und Wirkungen bleiben, wie sie sind. Zustand läuft mit seinem Kontext (4.1 Nummer 6); die Rechnung, die einer Zelle ihren neuen Wert gibt, bleibt stehen wie jede andere, wenn sich an ihren Eingängen nichts geändert hat. Nativer Zustand läuft in jedem Tick seines Kontexts. Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft; Raten beim Senden gehören NG.
18. Fehler bleiben nicht stehen: Worin beim letzten Mal etwas ohne Wert blieb, auch gefangen, das wird beim nächsten Bedarf neu gerechnet.
19. Swap. Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge. Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit. `:const` gibt es nicht; gebacken wird beim Export (W8 Regel 7).
20. Von Hand. `(every-when c körper)` hält genau, auch Kleines. Abschalten und Überbrücken sind Gesten, die Programmtext schreiben (`when` für eine Wirkung oder Ebene; der erste Eingang anstelle eines Ausdrucks gleichen Typs); mit einem Literal als Bedingung ist das Umschalten eine Wertänderung (W8 Regel 2). Der Name der Umschreibung gehört NM.

## 8 Übergänge im Programm

1. Ein Übergang gehört dem, der ihn auslöst. Still blendet nichts, außer dem Ton über einen Block (W9).
2. `xfade` blendet nach Gewichten, die es bekommt. Ein Zweig rechnet, solange sein Gewicht über 0 liegt; das Ergebnis ist das gewichtete Mittel und braucht `Lerp`; der Payload eines ausblendenden Zweigs wird gehalten. `:inactive :freeze` ist Standard, `:reset` die Alternative (W9).
3. Gewichte kommen von der Show-Engine (ein Enum-Control im Übergang; Vorgabe an NK) oder aus dem Programm (`:time t`) (W9).
4. Elemente einer Menge blenden über `retain` (E3).
5. Der Compiler ersetzt eine Überblendung nie durch Interpolation der Argumente (W9).

## 9 Querlisten

### 9.1 Wo Reinheit verlangt ist

Rein heißt ohne Zustand und ohne `send`; umgebungsfrei heißt rein und liest nichts (3 Nummer 1). Die Spalte "Verlangt" und die letzten beiden Zeilen stehen hier seit NF Schritt 2 (03.12.2026).

| Stelle | Verlangt | Quelle | Meldung |
| --- | --- | --- | --- |
| jeder Delegate (`fn`): kein eigener Zustand, kein `send` | rein | E2, E5 | E-REIN-01 (F03), E-REIN-02 (F04) |
| Delegates von `filter`, `fold`, `iterate`, `iterate-until`, `iterate-all` | rein | E2, E10 | wie oben |
| Delegate von `generate`; Texel-Operatoren beim Lifting | rein | E9 | E-LIFT-02 (F11) |
| Slots von `draw` | rein | E12 | wie Delegates |
| Startwert eines `prev`; `:init` einer Sammlung | rein; Lesen ist erlaubt (E6) | E6 | fehlt |
| Methoden von Interfaces | umgebungsfrei | W3, NF Schritt 2 | fehlt |
| rekursive Operatoren | rein | N31.2 | E-REKURSION-01 (F19) |
| `Migrate` | umgebungsfrei | E17 Regel 8, NF Schritt 2 | fehlt (ND) |
| Ausdrücke und Delegates in Deklarationen; ausgenommen der Körper einer Deklaration mit eigener Island (`Test … :run`, NF Schritt 1) | rein; umgebungsfrei, wo der Host außerhalb eines Ticks auswertet | W3, W5, W8, NF Schritt 2 | fehlt |
| Körper eines `defop` mit `:pure` | rein | W3 | fehlt |
| eigener Zweig mit `(entered?)` in Delegate oder Texel-Operator | rein | E7 | fehlt |
| `:else` an einem Feld (`defrecord`, `defenum`) und an `Stored` | umgebungsfrei | N11, NF Schritt 2 | fehlt |
| Delegates in `Test … :expect` | umgebungsfrei | NF Schritt 2 | fehlt |

### 9.2 Was auf der GPU nicht geht

Jede Zeile ist ein Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung (W7).

| Was | Ausweg | Quelle | Fall |
| --- | --- | --- | --- |
| `:key` am `for-each` über einen GPU-Pool | Platz und Generation, oder `:domain :cpu` | E3, E11 | E-GPU-01 (F14) |
| Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert | `readback` oder feste Zahl | E10 | E-GPU-02 (F16) |
| Feld wechselnder Größe im GPU-Delegate lesen | nur Felder fester Größe | E12 | E-GPU-03 (F17) |
| etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld) | `fold` oder Aggregat | E11 | E-GPU-04 (F18) |
| `if` oder `match` über ein Raster | `select` oder `generate` | E9 | E-LIFT-01 (F09) |
| Operator mit Zustand geliftet | `prev` auf dem Raster | E9 | E-LIFT-02 (F11) |
| GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island | `:visual`, `:domain :cpu` | E10, E11, W7 | E-EXAKT-01 (F07) |
| Feld vom Typ `Id` im Element eines GPU-Pools | `:domain :cpu` | E11, W7 | fehlt |
| `fold` über einen GPU-Pool | Aggregat, oder `:domain :cpu` | E11 | fehlt |
| nativer Operator pro Element | Operator über die ganze Sammlung | E3 | fehlt |
| `send` pro Element im GPU-Körper | Zahl über `readback` | E11 | fehlt |
| Rekursion im GPU-Körper | `iterate` | N31.2 | fehlt |
| `for-each` über zwei Pools | `(prev p.feld start)` | E11 | fehlt |
| Geometrie im Delegate lesen | Slots von `draw` | E12 | wie F17 |
| `sample` mit Filter auf `Int`, `Bool`, Enum | `texel` oder `:filter :nearest` | E9 Regel 14 | fehlt |
| Strings, Maps, Listen wechselnder Länge im GPU-Körper | CPU | K26, E11 | wie F18 |

### 9.3 Warnungen und Hinweise des Fehlerkorpus

W-ZUSTAND-01 (W01, derselbe Operator mit Zustand in mehreren Zweigen), W-ZUSTAND-02 (W02, Index bei wechselnder Länge), W-KOSTEN-01 (W03, Textur pro Element), W-ZUSTAND-03 (W04, `prev` ohne Namen), W-HINWEIS-01 (W05, `:key` ohne Zustand), W-ZUSTAND-04 (W06, vergessener Zustand), W-HINWEIS-02 (F13, zwei Startwerte). Neu aus den Wurzeln: Längen bei `for-each` ohne `:wrap` (W4), Logik für Geräte im Zweig oder im Bildtakt (W5), Cue mit `:fade` setzt ein Enum, das mit eigener Zeit blendet (W9). Nachtrag vom 03.12.2026 (NF Schritt 3, erster Teil): W05 gilt nicht, wenn im Körper etwas je Element stehen bleibt. Neue Hinweise: Etwas, das nicht klein ist, läuft in jedem Tick wegen eines einzelnen Eingangs; etwas, das nicht klein ist, steht in einer Funktion, die nativer Code je Element aufruft.

### 9.4 Abgeleitete Eigenschaften

Der Compiler leitet sie ab; Registry, `explain` und Graph zeigen sie. Sie ersetzen die "Capabilities am Node" aus v0.2 (NF Schritt 2, 03.12.2026). Am `defop` gibt es zwei Zusagen (`:pure`, `:gpu`); Angaben macht nur nativer Code (Namen: NJ).

| Eigenschaft | Abgeleitet aus | Je Definition oder je Ausprägung | Zusage am `defop` | Angabe an `defnative` |
| --- | --- | --- | --- | --- |
| hat Zustand | Zellen im Körper oder im Aufgerufenen (W3) | Definition | `:pure` schließt es aus | `:state` |
| sendet | `send` und die anderen Wirkungen (Liste: NG) | Definition | `:pure` schließt es aus | Angabe |
| liest | Leseformen im Körper oder im Aufgerufenen (3 Nummer 8) | Definition | keine | was er außerhalb seiner Argumente liest; ohne Angabe nichts |
| kann scheitern | `!` und `raise` (NE 5.2b) | Ausprägung | keine | Angabe |
| GPU-fähig | Körper in der Teilmenge für WGSL (W7) | Ausprägung | `:gpu` | `:domain :gpu` |
| darf in `:exact` laufen | kein GPU-Zustand, kein GPU-Pool, kein `readback`; nativer Code nur deterministisch, mit Zustand nur mit Snapshot | Ausprägung | keine; geprüft an der Island | `:deterministic`, `:snapshot` |
| braucht Fähigkeiten der Venue | aus dem Aufgerufenen (nativer Code) | Ausprägung | keine; geprüft gegen die Venue | Angabe |
| je Parameter: strukturell | 3 Nummer 9 | Definition | keine | `#[pin(structural)]` |
| klein (seit NF Schritt 3) | Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus ohne Schleife, Rekursion und nativen Code; auf der GPU feste Arbeit je Texel oder Element (7 Nummer 15) | Ausprägung | keine | Angabe |

Wo Lesen eingeschränkt ist (der Fehler steht am Aufruf und nennt den Weg): Events in einem `every-when`-Körper (7 Nummer 9); Lesen mit Zustand (`:read :interpolated`) in einem Delegate; Listen, Strings und Events in einem GPU-Körper (9.2); in einer `:exact`-Island gilt 9.2 durch Operatoren hindurch, und nativer Code läuft dort nur, wenn er sich als deterministisch ausweist, mit Zustand nur mit Snapshot (N23.5, N23.6; der Rest von X12: NL).

## 10 Was nicht zusammenpasste

### 10.1 Folgerungen (hier eingearbeitet; in `befunde.md` beim Schreiben der Spezifikation nachzuziehen)

| Nr | Unstimmigkeit | Es gilt | Folgt aus |
| --- | --- | --- | --- |
| F1 | E2 nennt als Aggregate `min` und `max`, E9 Regel 16 `min-of` und `max-of` | `min-of`, `max-of`; `min` und `max` sind zweistellig | E9 |
| F2 | E14 nennt `every-when` "die sechzehnte" Kernform | nach K2 stimmt die Zahl wieder: 16 Formen, `\|>` zählt nicht mehr | K2 |
| F3 | E3 und E11: geänderte Platzzahl setzt zurück; E17 Regel 10: wächst die Kapazität, bleiben die Plätze | E17 | ND |
| F4 | E3: Neubelegung eines Platzes auf der GPU "offen" | beantwortet: Generation, Neubeginn und Eintritt | E11 |
| F5 | E10 verweist auf "Entscheidung 4" | gemeint ist E12 (`draw`) | E12 |
| F6 | `defsignal` in `21` ist ein Auslöser, kein Signal im Sinn von v0.2 | `Trigger`; `Signal` ist die reduzierte Eingangsgröße | W6, N35.2 |
| F7 | `reduce` in Leitprinzip 4 von v0.2 | entfällt als Name; das Prinzip bleibt mit `FitCurve`, `Signal`, Presets | E2 |
| F8 | E18 Regel 8 nennt "Actor" als Besitzer | gemeint ist der Baustein der Laufzeit | W5 |
| F9 | `fuga2graph.py` führt `state` als Region und `state-of` als Quelle | `prev`; `state-of` entfällt | E1, W5 |

### 10.2 Kleine Entscheidungen (entschieden am 01.12.2026)

Kennungen: K1 bis K6 in diesem Abschnitt sind Entscheidungen. In `korpus/befunde.md` tragen auch Befunde die Kennungen K1 bis K26; welche gemeint ist, zeigt bisher nur der Zusammenhang (in den Tabellen oben steht die Entscheidung hinter dem Strichpunkt). In Spezifikation v0.3 stehen keine Arbeitskennungen mehr.

Vorgelegt als K1 bis K6, von Johannes mit "durchdenke das nochmal, aber denke ja" angenommen. Die erneute Prüfung hat nichts umgestoßen und drei Ergänzungen gebracht; sie sind mit "Ergänzung" markiert und Johannes ausdrücklich genannt.

**K1 Parameter und Argumente.**
1. Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge. Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`.
2. Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge. Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).
3. Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten.
4. Ergänzung: Es gibt keine Überladung nach der Anzahl der Argumente. Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces. (Ohne diese Regel wäre Regel 2 nicht eindeutig.)
5. `|>` setzt in den ersten positionellen Parameter ein.
6. Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).
7. `fn` hat nur positionelle Parameter, ohne Typ. Records werden nach Feldnamen gebaut, vollständig (E17). Der Payload eines Enum-Falls ist positionell, im Muster ebenso (W10). Ergänzung: `31` baut einen Fall nach Namen (`(Branch :len … :turn … :kids …)`); nach N10 wird es positionell geschrieben. Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun (`(Cue 1 "Titel" …)`), entscheidet NK (X5).
8. Stilregel für Bibliothek, Formatierer und LLM, kein Fehler: positionell ist, was durchfließt und was den Operator ausmacht, höchstens drei; was einstellt, ist benannt.

Beleg: Im Korpus haben rund 83 % der Aufrufe ein oder zwei positionelle Argumente vor dem ersten Keyword, rund 1 % mehr als drei. Von 51 `defop` hat einer benannte Parameter (`zeichne-striche`); alle 93 `fn` stehen ohne Typ. Geprüft an allen Aufrufen: Von 447 Köpfen haben 19 eine wechselnde Zahl positioneller Argumente; das sind Rechenzeichen und Konstruktoren (Regel 3), Namen in Signaturen, und die Stellen in 10.4. Die Graph-Ansicht nimmt die Namen der Pins aus der Signatur (G10, G11).

Geprüft und verworfen: "Ein Keyword in einer Argumentliste ist immer ein Parametername" (macht das Lesen von der Signatur unabhängig, aber Keyword-Werte ließen sich nicht mehr vergleichen, und in Vektoren blieben sie doch Werte). Vorgabe an NM: Ein Parameter, der ein Keyword erwartet, nennt die erlaubte Menge, damit ein vergessenes Argument auffällt.

**K2 `|>` ist eine Umschreibung.** `(|> a (f b))` ist `(f a b)`; `(|> xs (for-each [x] k))` ist `(for-each [x xs] k)`, der eingesetzte Wert wird die Sammlung des ersten Binders, der keine hat. Andere Formen stehen nicht in der Kette. Der Kern hat damit 16 Formen. Beleg: 78 Schritte im Korpus, davon 6 `for-each`, sonst Aufrufe.

**K3 `switch`, `repeat`, `loop`, `yield` (X1) sind keine Formen.** Auswahl ohne Blende ist `match`, mit Blende `xfade`. Wiederholung mit Wert ist `iterate`, n Dinge sind `for-each` über `(range n)`, mit Abbruch `iterate-until` mit `:max`. `yield` entfällt, weil der Körper des `for-each` den Wert liefert. Welche Schritte ein Ablauf kennt (`repeat` in `21`), entscheidet NI.

**K4 `if`, `when` und Körper.** `if` hat zwei Zweige gleichen Typs. `(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen. Ergänzung: Ein Körper ist eine Folge von Ausdrücken; sein Wert ist der des letzten, alle davor sind Wirkungen, und sie geschehen in Textreihenfolge (Abschnitt 2 Nummer 12). Beleg: alle 22 `if` haben zwei Zweige, alle 4 `when` ein `send`; die Körper von Islands und `let` im Korpus sind solche Folgen (`01`, `03`, `34`).

**K5 `derive` ist eine Umschreibung auf `instance`,** feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …). Die Menge und die Regel für diskrete Felder gehören zu NM.

**K6 `history`.** `(history x :depth n)` ist ein nativer Operator der Bibliothek mit Zustand und liefert die letzten n Werte von `x`; `n` ist eine Strukturstelle (W8). Womit die Plätze gefüllt sind, bevor n Werte da waren, gehört zu NM.

### 10.4 Für das Nachziehen des Korpus (Schritt 5)

- `(range 0 6)`, `(range 6 12)` in `09` und `projekt/licht`: zwei Bedeutungen nach Anzahl (K1 Regel 4).
- `(gradient-map :fire x)` in `02` und `20b` gegen `(gradient-map x :ocean)` in `23`, `24` und in den Ketten von `06`, `09`, `27`: zwei Reihenfolgen (K1 Regel 5).
- `(mean nb (fn …))` in `26`: Aggregat mit Delegate (E11).
- `(readback n)` in `02`: ohne Startwert (E10).
- `(history mix 256)` in `18`: Tiefe positionell (K6).
- `(Branch :len …)` in `31`: Payload nach Namen (K1 Regel 7, B10).
- `switch` und `lifecycle` in `21`, `scan`, `defsignal` in `21` (K3, E7, E10, F6).
- Gleiche Namen mit zwei Bedeutungen: `fade` (Farbe in `15`, Schritt in `21`), `step`, `bloom` (Bibliothek in `02`, eigener Operator in `27`): NH, NI, NM.
- Für NE Schritt 2 fehlt im Korpus ein halber Patch: ein Programm mit Löchern (`_`), einem unbekannten Namen und einer Geräte-Deklaration ohne Adresse, als Fassungspaare für die Zuordnung (eingefroren, beiseitegelegt) und als Fälle für `check`.
- 13 fehlende Fälle im Fehlerkorpus nach 9.1 und 9.2; dazu "Sammlung statt Element" (W4), "`xfade` ohne `Lerp`" (W9), verletzte Zusagen `:pure` und `:gpu` (W3, W7).
- `19` nach NE: der Film mit `:else` am Lesen statt `try` um die Quelle; die Kamera ohne `freeze-last`; die Schleife, die jeden Fehler ans Pult schickt, entfällt (`ne-abschluss.md` 5.2b Folge 6; Abschnitt 9). `21`: das Zeitlimit als `Option` statt `try` (5.2b Folge 4).
- Für NE fehlen im Korpus: eine `defhealth`-Regel über eine offene Meldung (`03`); ein `try`, das fängt, woran das Programm selbst scheitert (`raise` oder `!`); ein Drehbuch für einen Trockenlauf (Form an NM und NI).
- Nach NF Schritt 1: `24` (3) ohne `per-voice` (das Programm schreibt `for-each … :key`); `08` und `projekt/tests` mit `:run` als Körper statt `fn`; `25`: Material mit eigenem Code bekommt einen Namen (Form nach NJ). Fehlerkorpus: eine Funktion aus einem Zweig; eine Funktion in einer Liste; eine Funktion in einer Zelle; eine Typvariable, die für eine Funktion stünde.
- Nach NF Schritt 2: `31` (`grow` rechnet mit einem Wert nur aus dem Seed statt mit `random`, das nach E8 am Tick hängt). Fehlerkorpus: eine Methode liest ein Control; `Migrate` liest `now`; ein Operator, der Events liest, in einem `every-when`-Körper; eine Funktion von außen, die Events einfängt, ebendort; nativer Code ohne `:deterministic` in `:exact`.
- Nach NF Schritt 3, erster Teil: `36` (der Satz der Kartentitel in einem `for-each … :key` vor `draw-cards`). Fehlerkorpus, als Hinweise: etwas, das nicht klein ist, läuft in jedem Tick wegen eines einzelnen Eingangs; etwas, das nicht klein ist, in einer Funktion, die nativer Code je Element aufruft. Testkorpus: ein Lauf ohne Stehenlassen gegen einen mit (elfte Invariante).

### 10.3 Offen, in den Gruppen

- NE: Schritt 1 ist am 02.12.2026 entschieden (`ne-abschluss.md` 5.2b): was aussetzt, wenn ein Ausdruck scheitert (N19.7), `catch` und `try`, die vier Arten, X3 (In-place), nichts scheitert in einem GPU-Körper. Schritt 2, erster Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.1, 6.1a, 6.1b): wann ein Fehler einen Swap zurücknimmt; Gesten im Graph als Zwischenstand mit Löchern (`_`) und Baustellen, bewusst Eingereichtes wie bisher; in `:develop` nie vorher fragen; Schonfrist für Geräte und native Instanzen; Frist für das Vorbereiten; Schutz für Wirkungen nach außen (an NK, NJ). Schritt 2, zweiter Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.2): Ein Wert von außen lässt nichts scheitern, außer wo der Autor `!` oder `raise` schreibt; hält ein Fehler an, beginnt eine Einheit (Element, Island, Host) neu, in `:installation` von selbst, in `:rehearsal` und `:show` nur, was nur in Bild oder Klang wirkt, abschaltbar, in `:develop` nichts; nie `Stored`, `:resume`, `:exact`, `:keep`. Schritt 2, dritter Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.3): `:fallback` als Kette am Ausgang für jede Ursache, dasselbe Wort an Geräten; ohne Angabe hält ein Ausgang (in `:installation` 30 Sekunden, dann Schwarz); Klang hält nie; `over` fängt nichts. Schritt 2, vierter Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.4 mit L1 bis L13): Ein Defekt (nativer Code, GPU, Runtime) ist für das Programm ein Fehler nach 5.2b und wird immer gemeldet; unbrauchbar wird nur undurchsichtiger nativer Zustand in place, die Instanz ist dann gesperrt und beginnt als neue Instanz sofort neu (nach den Regeln von 6.2); ein GPU-Wert gilt erst, wenn sein Pass ohne Fehler durchlief; `:keep` an GPU-Zustand schließt Snapshots in Abständen ein; nach dem Verlust des Geräts wird nur auf Verdacht gesperrt und das Gerät höchstens wenige Male neu angelegt; ein Fehler nimmt einen Swap nur zurück, wenn der Swap die Island des Ursprungs berührt hat. Schritt 2, fünfter Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.5): NaN und Unendlich gibt es nur innerhalb eines Ticks; eine Quelle liefert sie nicht, eine Zelle nimmt sie nicht an (der alte Wert bleibt, je Zahl, Vektor oder Texel; gezählt und gemeldet in jedem Modus; abschaltbar an der Island), eine Senke sendet sie nicht; hält es an, gilt 6.2. Schritt 2, sechster Teil, ist am 02.12.2026 entschieden (`ne-abschluss.md` 6.6, zweite Fassung): Zeit ändert nie, was ein Tick rechnet; Überlast ist kein Fehler; bei einem Hänger (ein Ausdruck allein über der harten Grenze und weit über seiner üblichen Zeit) streicht der Host den Tick und sperrt den Ausdruck, als Eintrag im Journal, und entsperrt nach einem Versuch im Fork; ein bereiter Swap wartet nicht auf einen überfälligen Tick; auch `:exact` holt nur begrenzt auf (ändert E13); Größengrenze für einen Wert und Speicherbudget des Hosts; eine Island hält keine andere auf. Schritt 2 ist damit abgeschlossen. Schritt 3 ist am 02.12.2026 entschieden (`ne-abschluss.md` Abschnitt 7): neunte Invariante "Hinsehen ändert nichts"; Zustand läuft mit seinem Kontext, Unbenutztes ohne Zustand wird nur für einen Blick gerechnet; Debug-Ausgang im laufenden Kernel erst bei Bedarf, nur in `:develop` und `:rehearsal`, kein Swap; in `:show` und `:installation` liest Hinsehen nur, zu sehen ist dort, was vorliegt und was das Programm ausleitet (`readback`, oder eine Senke, die zeigt); ein Blick meint die Instanz, durch die man hineingegangen ist, sonst keine stille Wahl. Schritt 4, erster Teil, ist am 03.12.2026 entschieden (`ne-abschluss.md` 8.1): zehnte Invariante "Noch einmal gleich"; festgehalten und gelesen wird in jedem Modus, gerechnet im Fork oder in einer Sitzung ohne Echtzeit, in `:show` und `:installation` nicht auf dem Rechner der Show; von selbst festgehalten wird bei Fehler, Defekt, Hänger, nicht endlichem Wert und Rückfall, der CPU-Teil vollständig und ohne Kosten; Mitschrift der letzten Sekunden in `:develop` und `:rehearsal`; `:develop` kann die laufende Sitzung anhalten. Schritt 4, zweiter Teil, ist am 03.12.2026 entschieden (`ne-abschluss.md` 8.2): Das Journal schreibt in jedem Modus mit, was nicht exakte Islands von außerhalb lesen, soweit es leicht ist (mit Zustellung und Grenzwerten), schwere Eingänge nur mit `record`; Trockenlauf ohne Echtzeit nach Drehbuch oder mit Aufzeichnung, als CPU-Trockenlauf oder voll; Abdeckung je Zweig im Programmtext; Kosten je Abschnitt im Preflight; der Probelauf eines Swap rechnet auf der CPU, lehnt bei neuem Fehler oder Hänger ab und kommt in Phase 3 (N24 Punkt 7). Schritt 4 ist damit abgeschlossen. Schritt 5 ist am 03.12.2026 entschieden (`ne-abschluss.md` Abschnitt 9): Eine Meldung ist ein Zustand je Ursache (Ausdruck oder Ding außerhalb), mit dem darin, was ihretwegen ohne Wert bleibt, offen, ruhend oder geschlossen; drei Stufen (Fehler, Warnung, Hinweis), ein gefangener Fehler ist eine Warnung; am Pult steht in `:rehearsal` und `:show`, was offen ist, nach außen meldet nur eine `defhealth`-Regel; `(port system errors)` liefert Öffnen, Ruhen und Schließen frühestens einen Tick später; `emit` ist `send` an `system`; Zähler und Messungen ohne Zutun; nichts verschwindet still, bei vollem Datenträger läuft die Show weiter, und für Journal und Snapshot ist Platz vorab angelegt. **NE ist damit abgeschlossen** (`ne-abschluss.md` Abschnitt 10, mit den Antworten auf die Befunde, der Übersicht nach Modus und den Punkten für die Schlussprüfung).
- NF: Schritt 1 ist am 03.12.2026 entschieden (`nf-abschluss.md` Abschnitt 3): Funktionen sind Programm, der Code steht an jedem Aufruf fest; ein Funktionswert steht nur an einem Namen, als Argument, als Ergebnis und in Deklarationen; ein Typ `Fn`, rein; kein `Op` (N24.1), also keine eigenen Regionen; eine Funktion liest an ihrem Ort; `Test … :run` ist ein Körper (K7, K8, N24.2, N24.5, D4, P.21). Schritt 2 ist am 03.12.2026 entschieden (`nf-abschluss.md` Abschnitt 4): Lesen ist in jedem Operator erlaubt und wird abgeleitet; neben "rein" gibt es "umgebungsfrei" (verlangt für Methoden von Interfaces, `Migrate`, `:else` an Feld und `Stored` und was der Host außerhalb eines Ticks auswertet); die Liste der abgeleiteten Eigenschaften ersetzt die Capabilities von v0.2; "strukturell" ist abgeleitet (K9, K10, G7, P.9, P.10). Schritt 3, erster Teil, ist am 03.12.2026 entschieden (`nf-abschluss.md` Abschnitt 5): Was sich nicht geändert hat, wird nicht neu gerechnet (zugesagt für alles, was nicht klein ist; elfte Invariante "Gehalten gleich"); gerechnet wird nur, was in diesem Tick gebraucht wird (P15); Fehler bleiben nicht stehen; `:const` entfällt; Abschalten und Überbrücken sind Programmtext (N25.1, N31.9, N36.5). Offen: Schritt 3, zweiter Teil, Rechnen neben dem Tick (lange Rechnungen, vorab rechnen, `ready`; X14). Von den Vorgaben aus NE, die folgen, sind der bitweise Vergleich, die inaktiven Leser und `bypass` damit beantwortet. Aus NE (02.12.): Für "hat sich geändert" wird bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung. Aus NE 6.6: eine Form für Rechnungen neben dem Tick, deren Ergebnis mit einem Eintrag `ready` kommt (v0.2: `task`). Aus NE Schritt 3: ob etwas ohne Zustand gerechnet wird, dessen Leser in diesem Tick alle inaktiv sind (daran hängt, ob ein Fehler darin gemeldet wird); Abschalten und Überbrücken (`bypass`) als Gesten, die das Programm ändern.
- NG: eine Form für das Lesen (K22); die Liste der Wirkungen und ihre Reihenfolge; was eine Deklaration an ihren Ports liefert. Aus NE (02.12.): Eine Quelle liefert einen gültigen Wert (kein NaN, kein Inf) in ihrer deklarierten Größe und sagt Abweichungen im Status; was mit Events und Nachrichten geschieht, die auf etwas Wartendes treffen; ob das Lesen von Events pro Event fängt; eine Senke sendet nichts, was nicht endlich ist (Bild Schwarz, Klang Stille, sonst "ohne Wert"). Aus NE Schritt 3: Blick auf Klang als Abgriff an einer Blockgrenze, nie im Klang-Thread übersetzt. Aus NE 8.1: Events, die eintreffen, während die Sitzung angehalten ist; aufgezeichnete Eingänge als Quelle; bei Klang hält die Island den Zustand vom Blockanfang bis zum Blockende. Aus NE 8.2: welche Typen leicht und welche schwer sind; `record` am Gerät oder Stream; Geräte und Platzhalter in einer Sitzung ohne Echtzeit; Antworten auf Wirkungen in einem Trockenlauf. Aus NE Schritt 5: die Ports von `system` (Events für Öffnen, Ruhen und Schließen einer Meldung, offene Meldungen als Wert, Zähler), ihre Typen und welche Stufen `(port system errors)` trägt; `emit` als `send` an `system`; welche Angaben der Status einer Quelle trägt (`ok?`, `ready?`, Alter; N19.3, N37.3, N40.4). Aus NF Schritt 1: der Name einer Deklaration als Wert (mit K22); für Operatoren in Fuga steht ein Verweis auf eine Deklaration, die Funktionen trägt, fest wie ein Funktionswert; ob ein nativer Verbraucher zur Laufzeit unter Deklarationen wählen darf. Aus NF Schritt 2: Die Leseform nennt immer einen Namen, der im Text steht; sollen Namen von Deklarationen Werte werden, muss die Menge der Kandidaten feststehen. Die Frage K10 für `send` in einem Operator (im Korpus sendet keiner). Wie der Kopf einer Island (`:in`) und das Abgeleitete zusammenstehen und ob der Kopf vollständig sein muss (K12; v0.2 "Schema des Logs"). Was eine Island liest, wenn sie ihren eigenen Port nennt (nach E15 der Wert vor dem eigenen Tick). Mit NI: Ausgänge von Deklarationen, die reine Funktionen der Zeit sind (v0.2: "zum eigenen Frame ausgewertet"). Aus NF Schritt 3, erster Teil: Raten beim Senden (v0.2 `:on-change`, `:max-hz`); ob für einen Port gerechnet wird, den niemand liest; eine Quelle sagt, wann sie neu geliefert hat.
- NH: Module, Sichtbarkeit (`defop-`), `main` und implizite Ports (K11, K12, P.3). Aus NF Schritt 2: der Vorschlag, dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2); A2.2 (ein `use` bringt eine Island und ein Gerät mit).
- NI: Form und Schritte von Abläufen (`defprocess` im Korpus), `on-seek`. Aus NE (02.12.): was ein Ablauf tut, dessen Schritt scheitert oder auf eine Baustelle trifft. Aus NE 8.1 (03.12.): die Sitzung ohne Echtzeit mit einer Uhr von Hand (Tick weiter, bis eine Bedingung gilt); was `tick-dt` nach dem Anhalten ist; was eine Uhr von außen nach dem Anhalten bedeutet. Aus NE 8.2: Medien ohne Echtzeit; Schritte mit Bedingung; Cue-to-Cue und Springen. Aus NF Schritt 2: je Deklaration, wer ihre Ausdrücke und Delegates auswertet (mit NK); `(in Abend show)` aus der Wunschform in `16` ist das Lesen eines Ausgangs (K22).
- NJ: `defnative`. Aus NE (02.12.): Native sagen, ob sie scheitern können; was ein Gerät ohne Wert tut (weiter senden, ausblenden, nach einer Zeit ein sicherer Zustand); die beiden Formen nativen Zustands (als Wert in einer Zelle; undurchsichtig und in place) und die Zusage "übersteht Abbrüche"; nativer Zustand in einer `:exact`-Island braucht einen Snapshot; welche Felder ein Gerät ausmachen; gültiger Bereich an Quellen. Aus NE 6.6: ein Zeichen, das ein nativer Operator abfragen kann, um vorzeitig zurückzukehren; die Angabe, dass ein Aufruf lange dauern darf. Aus NE 8.1: Ein Snapshot vor dem Tick ist die Bedingung dafür, dass eine native Instanz in einem festgehaltenen Tick steht; ein eingesperrter Operator (WASM) lässt sich überall frisch rechnen. Aus NF Schritt 1: Material mit eigenem Code für `render` (Vorschlag: eine Deklaration mit Namen, die Items tragen den Namen; `25` ist, wie es dasteht, nicht mehr erlaubt); native Operatoren haben nur reine Funktionen als Slots; der Typ eines Slots, dessen Parameter vom Typ der Instanzen abhängt (N25.3). Aus NF Schritt 2: die Angaben an `defnative` als eine Liste (Zustand, Wirkungen, was er außerhalb seiner Argumente liest, `:deterministic`, `:snapshot`, Ort, strukturelle Parameter, Fähigkeiten der Venue, Thread und Kosten nach N23.5) und welche davon sich prüfen lassen; ohne Angabe liest nativer Code nichts außerhalb seiner Argumente; ob ein nativer Operator in einer Island dort überhaupt etwas lesen darf (Uhr, Datei, Gerät) oder ob das immer eine Deklaration des Hosts ist (W5 Regel 3). Aus NF Schritt 3, erster Teil: Ein nativer Operator erfährt je Eingang, ob er sich seit dem letzten Aufruf geändert hat (für eigene Puffer, etwa Instanzen in `render`); die Angabe "klein"; nativer Zustand läuft in jedem Tick seines Kontexts; ein undurchsichtiger Wert gilt als geändert, sobald er neu geliefert wird.
- NK: Gewichte von Enum-Controls (W9); G10 im Rest (Keywords als Werte in Deklarationen); X5. Aus NE (02.12.): `:guard` mit `:arm` auch für Wirkungen aus dem Programm; "Zurücksetzen" als Aktion wie GO, bindbar und aus `defhealth` auslösbar; der Zustand "hält an" pro Island von außen lesbar. Eine Form für unabhängige Ebenen (mit `compose`); ob ein Film als Schritt von `:fallback` geht. Aus NE 6.6: `Budget` als Form (`37`); "Tick streichen" und "entsperren" als Aktionen am Pult; `defhealth`-Regeln auf Last und Speicher. Aus NE Schritt 3: die Senken, die einen ausgeleiteten Wert zeigen (Pult, `hud`, Presence, `defhealth`), auch für CPU-Werte, und ob es dafür eine eigene kleine Form braucht; Vorschau und Multiviewer als Teil der Show. Aus NE 8.1: "Festhalten" als Aktion am Pult und aus `defhealth`. Aus NE 8.2: Marken und Notizen der Probe am Journal; die Vorschau des nächsten Cue (`:ahead`); der Preflight als Liste (Abdeckung, Kosten je Abschnitt, was sich nachrechnen lässt). Aus NE Schritt 5: was das Pult über die Liste des Offenen hinaus zeigt und wie man quittiert; ob ein gefangener Fehler und die Meldung aus seinem Ersatz als eine Zeile erscheinen; `defhealth`-Regeln über Meldungen, ihre Dauer und Zähler; der Preflight nennt, was offen ist, und warnt für `:installation`, wenn keine Regel einen offenen Fehler nach außen meldet. Aus NF Schritt 1: welche Deklarationen einen Körper haben und in welcher Island er läuft (mit NI). Aus NF Schritt 2: je Deklaration, wer ihre Ausdrücke und Delegates auswertet: der Host außerhalb eines Ticks (dann umgebungsfrei) oder eine Island (die Island `show`; `run`). Aus NF Schritt 3, erster Teil: Was steht und was neu entsteht, gehört in die Kosten je Abschnitt des Preflight.
- NL, aus NE (02.12.): Heilung einer Kopie, wenn der Server selbst scheitert; ob eine `:exact`-Island wartet, während eine native Instanz aus Snapshot und Replay zurückkommt; Abstand der Snapshots für `:keep` an GPU-Zustand; Neustart des Hosts in der Show nach Venue. Aus NE 6.6: Kopien, die selbst zu langsam sind (`:on-overload :follow-anchors`); wer im Cluster streicht und sperrt (der Server); Budgets und Grenzen der Venue (Speicher, harte Grenze, Abstände). Aus NE Schritt 3: der Rechner als Teil des Wegs zu einem Wert; Ansehen aus der Ferne. Aus NE 8.1: Reserve, Mitschrift, die Zahl festgehaltener Ticks und die Größe, bis zu der GPU-Zustand von selbst festgehalten wird, als Angaben der Venue; im Cluster hält bei einer `:exact`-Island ein Rechner fest, bei einer `:visual`-Island der, auf dem es geschah. Aus NE 8.2: Aufzeichnen im Cluster (je Rechner für seine Islands); wo der Probelauf läuft; wie lange Journale bleiben. Aus NE Schritt 5: Zahlen der Venue (Haltezeit, Aufbewahren, Raten, vorab angelegter Platz); Meldungen im Cluster und wer sie aus der Ferne sieht; wer das Journal hält, wenn auf einem Rechner der Platz ausgeht. Aus NF Schritt 2: der Rest von X12, darunter, was eine replizierte Island von der eigenen Maschine sieht (ihr Ausgang, Messwerte, der sofort lokal sichtbare eigene Wert eines Controls aus v0.2).
- NM, aus NE 6.5 (02.12.): Formen mit Ersatzwert für die üblichen Ursachen von NaN (Division, `normalize`, `sqrt`, `log`, `pow`, `acos`, Teilen durch `tick-dt`); was `min`, `max`, `clamp` und Sortieren mit NaN ergeben; der Name der Angabe `:nan-guard` (sie prüft auch Unendlich) und ob sie an einer einzelnen Zelle stehen kann; Operatoren, die verteilen (Blur, Bloom, Verkleinern), verlangen endliche Eingänge; der Zähler einer Zelle als lesbarer Status.
- NM, aus NE (02.12.): Ganzzahl-Division und `mod` durch null sowie Fließkomma nach Ganzzahl mit festgelegtem Ergebnis und Warnung, dazu Formen mit `!`; `at` mit Randregel (`:edge :wrap`, `:clamp`); Kurzform für die Region, die bei anhaltendem Fehler neu beginnt; Kurzform, um ein gescheitertes Element zu überspringen; Vorschlagswert an Parametern; `Test` mit Anfangszustand und mit ausgelöster Störung; ob `raise` einen Fehlerwert weiterreichen darf. Aus NE 8.1: `Test` nimmt einen festgehaltenen Tick als Anfang. Aus NE 8.2: das Drehbuch eines Trockenlaufs (Schritte mit Zeit oder Bedingung, Anfang frisch oder aus einem Stand, der Modus, Erwartungen an Fehler, Wirkungen, Bilder und Kosten, Störungen) und sein Verhältnis zu `Test`. Aus NE Schritt 5: `Test` kann Meldungen erwarten; ob ein `try` seine Warnung unterdrücken kann. Aus dem Abschluss von NE: die Operatoren zu `Result` und `Option` über `match`, `or-else` und `and-then` hinaus; ob die Runtime je Ausdruck zählt, wie oft er `Err` lieferte, und ob `check` einen Hinweis gibt, wenn ein Muster den Fehlerwert fallen lässt (N19.5). Aus NF Schritt 1: die Schreibweise des Körpers in `Test … :run`; `partial`; ob `derive` die Instanz eines Interface für ein Enum fallweise schreiben kann. Aus NF Schritt 2: ein Name für Zufall nur aus einem Seed, der sich von `random` deutlich unterscheidet; `Test` gegen das, was sein Körper liest (`:with`, `:set`, `:ticks`, `:size`); ein `:key`, das etwas aus der Umgebung liest (Vorschlag: Hinweis von `check`). Aus NF Schritt 3, erster Teil: `changed?` und seine Verwandten vergleichen bitweise; ein Zähler "wie oft gerechnet" je Ausdruck für Tests; der Name der Umschreibung für das Überbrücken (`bypass`).
- Einzeln: Koordinatenraum für 2D; Schedule zu E10; fehlende Fälle im Fehlerkorpus nach 9.1 und 9.2. Aus NE 6.6 als Nachtrag zu NC und E13: feste Obergrenze für Schleifen in GPU-Körpern; die Wörter für harte Grenze, Größengrenze und `:max-catchup` an der Island. Aus NE Schritt 3 zum Schedule: Wurzeln sind Senken, Wirkungen und Zellen; `^materialize` leitet nichts aus. Aus NF Schritt 1 als Nachtrag zu NC: ob ein Operator mit Funktionsparameter geliftet werden kann, wenn der Code feststeht (E9 schließt Delegates aus). Nebenbefund zum Kern (E2): Es gibt keine Form, die einen Wert von Element zu Element reicht und im Körper Zustand erlaubt; eine Kette variabler Länge mit Zustand je Stufe lässt sich deshalb nicht schreiben (v0.2 hatte `:acc` am `for-each`). Vorgemerkt, nicht entschieden. Aus NF Schritt 2 für die Werkzeuge: die Anzeige des Gelesenen bei der Signatur, im Graph (Drähte von außen, einklappbar) und je Island; die Geste "Gelesenes wird Parameter" und zurück; `check` kann Controls und Ports nennen, die niemand liest. Für die Schlussprüfung: "Capability" hat in den alten Dokumenten drei Bedeutungen (Eigenschaft eines Nodes, Fähigkeit der Venue, Recht einer Person) und steht im Korpus an `defnative` für die Rechte eines WASM-Moduls; die erste heißt jetzt "abgeleitete Eigenschaft". `:pure` heißt in Fuga nicht "hängt nur an den Argumenten"; das muss in der Spezifikation ausdrücklich stehen. Aus NF Schritt 3, erster Teil, für die Werkzeuge: die Anzeige "wie oft und warum" in `explain` und im Graph; die Gesten Abschalten und Überbrücken; ein Lauf ohne Stehenlassen zum Vergleich (Test der elften Invariante). Für den Blueprint: Auswertung nach Bedarf mit Change Stamps; Vergleich beim Schreiben, wo in place geschrieben wird; Stehendes folgt bei einem Swap der Zuordnung. Für die Schlussprüfung: "klein" und "leicht" (NE 8.2) liegen nah beieinander; "gehalten", "steht", `:hold` und "festhalten" auseinanderhalten.
