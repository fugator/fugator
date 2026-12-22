# Eigene Typen und Rechenzeichen: Fragen zum Entscheiden

Paket Eigene Typen und Rechenzeichen, [Issue #408](https://github.com/fugator/fugator/issues/408). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Programm kann heute eigene Typen bauen, etwa eine Matrix, einen Bruch oder einen Meter, aber nicht mit ihnen rechnen wie mit Zahlen: `(* m v)` ist ein Fehler, und das Programm darf nicht sagen, was `*` für seine Matrix heißt. Es schreibt `(mal m v)`.
2. **Karte 1:** Dürfen eigene Typen `+`, `-`, `*` und `/` selbst festlegen? Ich empfehle: ja, für jedes Paar von Typen, in dem ein eigener steht.
3. **Karte 2**, nur wenn Karte 1 kein Nein ist: Wie schreibt man es hin? Ich empfehle: wie einen eigenen Operator, `(defop * [(m Matrix) (v Vektor)] -> Vektor …)`.
4. **Karte 3**, unabhängig davon ([[NR-41]]): Darf ein eigenes Interface über zwei Typen gehen? Ich empfehle: nein, vorerst.
5. Alles so zu lassen, wie es ist, geht auch. Kein Programm scheitert daran; jede Formel lässt sich mit Namen schreiben. Was das kostet und was es spart, steht bei Karte 1.
6. Gebaut wird erst, wenn Johannes es sagt.

## Worum es geht

**Anlass.** Johannes hat am 22.12.2026 um 19:00:29 UTC auf einer Karte „Ja, vorbereiten“ gewählt. Die Frage steckt im Korpus schon lange. `korpus/22-pga` rechnet mit Motoren, also Drehung und Verschiebung in einem, und schreibt dazu: „BEFUND N22.1: * fuer eigene Typen. Ist * ein Interface (Mul)? Dann braucht es mehrere Typen und einen Ergebnistyp, der aus den Argumenten folgt: Motor*Motor -> Motor, Float*Bivector -> Bivector.“ [[NR-41]] fragt dasselbe von der anderen Seite.

**Umfang.** Die vier Zeichen `+`, `-`, `*`, `/` für Records und Enums eines Programms, und die offene Frage NR-41. Was nicht dazugehört, steht am Ende unter „Nicht in diesem Paket“.

**Wer es braucht.** Gesucht habe ich im Korpus, in den Szenarien und in den 56 Probeprogrammen, die am 22.12.2026 auf der Suche nach Lücken entstanden sind. Fünf Programme wollen ein eigenes Rechenzeichen:

| Programm | was es schreiben will | was es heute schreibt |
| --- | --- | --- |
| `korpus/22-pga` | Motor mal Motor, Zahl mal Rate | hält an [[NR-41]] an |
| `marionette-ga/41a`, die Marionette mit Motoren | Motor mal Motor, Zahl mal Rate, Zahl mal Linie, Rate plus Rate | gehört nicht zum geprüften Korpus |
| Probe 47, ein Kalman-Filter | `(+ (* F P (transpose F)) Q)` | `(plus (mal (mal f a.p) (gestuerzt f)) q)` |
| Probe 54, das Apfelmännchen | `(+ (* z z) c)` mit komplexen Zahlen | `(+ (kmal s.z s.z) c)` mit `Vec2` |
| Probe 56, Brüche | `(+ a b)`, `(sum brueche)` | `(plus a b)`, `(fold null xs plus)` |

Keines braucht Matrix mal Vektor mit zwei verschiedenen eigenen Typen: Der Kalman-Filter schreibt seinen Vektor als Matrix mit einer Spalte. Das spricht für die kleinere Antwort B auf Karte 1 und steht dort. In Probe 17 (Geld in Cent) und in der klassischen Marionette (`marionette-ga/41b`) hat niemand eigene Zeichen vermisst. In den Programmen der Szenarien (`korpus/neu/`) scheitert kein Rechenzeichen an einem eigenen Typ, und keines schreibt sich einen Operator wie `mal` oder `plus`.

**Wie gerechnet ist.** Was heute gilt, sagt `python model/spec.py run` an `main` bei bc2cdbd. Was unter den Empfehlungen herauskommt, habe ich an einer Wegwerf-Kopie des Modells rechnen lassen, in der ein `defop *` eine Zeile in der Tabelle der Rechenzeichen ist. Der Versuch liegt nicht im Repository und ist nicht geprüft wie das Modell. Wo ein Ergebnis von Hand kommt, steht es dabei.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Welches `defop` hinter einem Zeichen steht, liest der Prüfer am Text, und was es rechnet, hängt nur an den Argumenten (N8). Die Gesetze [[ZS-20]] bis [[ZS-24]] halten, denn ein Aufruf von `(* m v)` ist der Aufruf eines eigenen Operators, und den kennen sie schon. [[ZS-30]] (was reiner Text ist, darf stehen bleiben) hält aus demselben Grund. [[ZS-26]] (gleichbedeutende Fassung) hält: Welche Definition gilt, hängt an den Typen, nicht daran, wie der Text aussieht. Kein Programm, das heute ohne Fehler läuft, rechnet danach etwas anderes: Mindestens einer der beiden Typen muss dem Programm gehören (N1), und dort ist heute jedes Rechenzeichen `E-TYP-09`. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Was heute gilt

- „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ ([[DEFOP-28]], aus `kern.md` 10.1 K1 Regel 4.) Überladen heißt: Derselbe Name tut je nach Typ etwas anderes.
- Für ihre eigenen Typen überlädt die Bibliothek die vier Zeichen schon. „`+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.“ ([[LIB-33]]). Dazu kommen Farben ([[LIB-43]]) und Zeiten ([[TIME-05]]). Was in ihrer Tabelle nicht steht, ist `E-TYP-09` ([[73-library]]).
- „Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`; sonst meldet der Prüfer `E-NAME-04` an der Definition.“ ([[DEFOP-12]]). Eines ihrer Beispiele ist `(defop + [(a Int) (b Int)] -> Int a)`.
- „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“ ([[IFACE-10]]). Also darf auch keine Methode eines eigenen Interfaces `*` heißen. Und dürfte sie es, verdeckte sie das `*` der Bibliothek im ganzen Modul ([[MOD-30]]), und `(* 2 3)` ginge dort nicht mehr. Über ein eigenes Interface führt also kein Weg zu eigenen Rechenzeichen.
- „Ein eigenes Interface hat einen Typparameter.“ ([[IFACE-04]]). Ob es mehrere haben darf, ist [[NR-41]].
- „`defrecord` und `defenum` haben keine Typparameter, das ist ein Fehler.“ ([[TYPE-10]]). Ein eigener Typ ist also immer ein einfacher Name, `Matrix`, nie `(Matrix t)`. Das macht dieses Paket klein.

Das Modell an `main`, mit `M` als Record mit einem Feld `x`:

| Programm | heute |
| --- | --- |
| `(+ m m)`, `(* 2.0 m)`, `(- m)`, `(sum [m])` | `E-TYP-09` |
| `(defop + [(a M) (b M)] -> M …)` | `E-NAME-04` |
| `(definterface Mul [a] (* [(x a) (y a)] -> a))` | `E-NAME-04` |
| `(definterface Mul [a b -> c] …)` | hält an [[NR-41]] an |
| `(defop doppelt [(x t)] -> t (+ x x))` | `E-TYP-09`: Mit einem Typ, den die Signatur offen lässt, rechnet auch heute niemand |

## Einteilung: welche Punkte eine Karte bekommen

Karte 1 und Karte 3 hängen nicht aneinander und kommen zusammen. Karte 2 kommt erst nach der Antwort auf Karte 1.

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Dürfen eigene Typen `+ - * /` selbst festlegen? | `korpus/22-pga`, `(* (exp …) b.pose)` und `(* (- 1.0 w) a)` | A (nein): Fehler, es heißt `(compose …)` und `(scale …)`. B und C: wie geschrieben | unter A keiner; unter B und C, je nach Karte 2, [[DEFOP-28]] (`kern.md` K1 Regel 4), [[DEFOP-08]], [[DEFOP-11]], [[DEFOP-12]] |
| 2 | Wie schreibt man es hin? | `korpus/22-pga`, „instance Mul Motor Motor, Mul Float Bivector“ | A: `(defop * [(a Motor) (b Motor)] -> Motor …)`. B: `(instance Mul [Motor Motor -> Motor] …)` | A: die vier von Karte 1, dazu [[MOD-01]] und [[MOD-03]]. B: keiner, aber eine neue Form von `instance` |
| 3 | Darf ein eigenes Interface über zwei Typen gehen? | `korpus/22-pga` Zeile 18; Probe 55, `(definterface Trifft [a b] …)` | A (nein): `E-FORM-03`. B (ja): gültig | [[IFACE-04]], [[NR-41]] |

Ohne Karte bleiben P1 bis P10 und die Folgerungen Z1 bis Z6. Sie beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden Punkt einzeln (ADR-0047 Satz 4). An einem Punkt zweifle ich, ob man seine Antwort spürt: P6 (`sum` über eigene Typen). Willst du für ihn oder einen anderen eine Karte, bekommt er eine (ADR-0079 Satz 5).

## Die Fragen mit Karte

### Karte 1: Dürfen eigene Typen `+ - * /` selbst festlegen?

**Worum es geht.** Für Zahlen, Vektoren und Farben schreibst du `(* a b)`. Für deine eigene Matrix musst du heute einen Namen erfinden. Drei Antworten sind möglich.

**A: Nein.** Eigene Typen rechnen mit Namen: `(mal matrix vektor)`. Nichts wird gebaut, kein entschiedener Satz ändert sich. Wer `*` sieht, weiß weiter, dass dort Zahlen, Vektoren oder Farben stehen und dass es wenig kostet. So hält es auch das Paket Gemälde und Animation: Zwei Posen verbindet `compose` und nicht `*`.

**B: Nur mit demselben Typ und mit Zahlen.** `Bruch + Bruch`, `Matrix * Matrix`, `2 * Matrix`, und heraus kommt wieder derselbe Typ. Das reicht für alle fünf Programme oben. Nicht geht `Matrix * Vektor`, und `Meter * Meter` kann keine Quadratmeter ergeben.

**C (Empfehlung): Jedes Paar, in dem ein eigener Typ steht.** Dazu `Matrix * Vektor → Vektor`, `Meter * Meter → Quadratmeter` und `Drehung * Vec2 → Vec2`.

Die Beispiele, unter B und C gerechnet mit dem Versuch:

| Programm | A | B | C |
| --- | --- | --- | --- |
| 1/2 + 1/3 als `Bruch` | `(plus a b)` | `(+ a b)` = 5/6 | wie B |
| `(+ (* z z) c)`, dreimal von 0 an, c = −0.5 + 0.5i | `(plus (mal z z) c)` | −0.25 + 0.5i | wie B |
| `(+ (* F P (transpose F)) Q)` mit F = (1 0.5; 0 1), P = Einheit, Q = 0.25 · Einheit | `(plus (mal (mal F P) (transpose F)) Q)` | (1.5 0.5; 0.5 1.25) | wie B |
| `(* m v)` mit der Matrix (1 0.5; 0 1) und dem Vektor (2, 4) | `(mal m v)` | `E-NAME-04` an der Definition; der Vektor muss eine Matrix mit einer Spalte sein | (4, 4) |
| 3 Meter mal 4 Meter | `(flaeche a b)` | `E-NAME-04` an der Definition | 12 Quadratmeter |
| `(+ m (* m m))`, Meter plus Quadratmeter | hängt an den Signaturen der Namen: ebenso `E-TYP-09` | wie bei A | `E-TYP-09`: Der Prüfer findet den Rechenfehler |
| `(+ 1 2)`, `(* 2.0 (vec2 1.0 2.0))` | wie heute | wie heute | wie heute |

**Was für ein Ja spricht.** Formeln bleiben lesbar, wo sie es am nötigsten haben. Die Zeile des Kalman-Filters steht so in jedem Lehrbuch; mit Namen muss man sie von innen nach außen entziffern. Die Bibliothek nimmt sich dieselbe Freiheit für Vektoren, Farben und Zeiten schon. Und wer aus anderen Sprachen kommt, ob Mensch oder Sprachmodell, versucht es als Erstes: In drei der 56 Probeprogramme stand im ersten Entwurf ein Rechenzeichen für einen eigenen Typ.

**Was dagegen spricht.** `*` sagt dann nicht mehr, was es tut und was es kostet: Hinter `(* a b)` können 4 Multiplikationen stehen oder 48, wie bei zwei Motoren. Um es zu wissen, muss man die Typen kennen; der Editor kann sie zeigen, gedruckter Text nicht. Und ein kleiner Grundsatz der Sprache, ein Name hat eine Signatur, bekommt eine Ausnahme mehr.

**Warum C und nicht B.** B spart fast nichts: Der Prüfer sucht in beiden Fällen nach den Typen beider Argumente, und B braucht dafür einen Satz mehr, der verbietet. Gerade die zwei Beispiele, um die es auf der Karte ging, Matrix mal Vektor und Meter mal Meter, gehen nur mit C. **Was C nicht kann:** Einheiten rechnet es nicht von selbst aus. Jedes Paar schreibt jemand hin, `Meter * Sekunde` also auch.

**Sätze.** Unter C: N1 bis N10 und N12. Unter B dazu N1b. Unter A keiner; die bessere Meldung unten lohnt sich trotzdem.

### Karte 2: Wie schreibt man es hin?

**Worum es geht.** Nur wenn Karte 1 B oder C ergibt. Dieselbe Rechnung, zwei Schreibweisen:

```fuga
; A: wie ein eigener Operator
(defop * [(m Matrix) (v Vektor)] -> Vektor
  (Vektor :x (+ (* m.a v.x) (* m.b v.y))
          :y (+ (* m.c v.x) (* m.d v.y))))

; B: wie eine Instanz
(instance Mul [Matrix Vektor -> Vektor]
  (* [m v]
    (Vektor :x (+ (* m.a v.x) (* m.b v.y))
            :y (+ (* m.c v.x) (* m.d v.y)))))
```

Beide ergeben für die Beispiele dieses Dokuments dasselbe.

**A (Empfehlung): `defop` mit dem Zeichen als Namen.** Wer einen eigenen Operator schreiben kann, kann damit auch ein Rechenzeichen schreiben; es gibt nichts Neues zu lernen. Die Typen stehen an den Parametern. Im Graphen ist es ein eigener Graph mit zwei Eingängen und einem Ausgang wie jedes `defop`. In den Zeichnungen, die es vom Korpus gibt (`korpus/graphen.html`), ist ein `defop` ein Graph und eine `instance` nur eine Karte mit Text. Und eine Fehlermeldung kann die Zeile vorschlagen, die fehlt.

Der Preis: Vier entschiedene Sätze über Operatoren und zwei über Module bekommen eine Ausnahme (unten unter „Wurzeln und Konflikte“), denn ein `defop *` benimmt sich an drei Stellen anders als jedes andere. Es darf mehrere davon geben, mit verschiedenen Typen ([[DEFOP-11]]). Es verdeckt das eingebaute `*` nicht ([[DEFOP-08]]). Und es gilt im ganzen Programm, nicht nur in Modulen, die seines benutzen, wie es bei einer Instanz ist ([[MOD-01]] gegen [[MOD-49]]).

**B: `instance` für Interfaces der Bibliothek,** `Add`, `Sub`, `Mul`, `Div` und `Neg`. Was sich so verhält wie eine Instanz, sieht dann auch so aus, und „Überladung nach Typ geht nur über Interfaces“ bleibt Wort für Wort stehen; kein entschiedener Satz ändert sich. Ein allgemeiner Operator könnte später sagen, was er braucht: `:where [(Add t)]`. So ähnlich steht es in `korpus/22-pga`, und zwei der Probeprogramme schrieben im ersten Entwurf `(instance Num Bruch …)` und `(instance Num Complex …)`. Der Preis: fünf Namen, die man kennen muss, eine neue Schreibweise `[Matrix Vektor -> Vektor]`, die es sonst nirgends gibt, und die Typen stehen nicht an den Parametern ([[IFACE-09]]).

**Nicht zur Wahl** steht eine Mischung, `(instance * [(m Matrix) (v Vektor)] -> Vektor …)`. Sie wäre kurz und bräuchte keine Ausnahmen, gäbe `instance` aber eine zweite Gestalt nur für vier Zeichen. Wer sie besser findet als A und B, sagt es; an den übrigen Sätzen ändert sie nichts.

**Warum A.** Entscheidend ist, was man beim Schreiben und im Graphen sieht, und da ist A das Einfachere. Die Ausnahmen lernt niemand auswendig: Mehrere `defop *` für verschiedene Typen und ein `(+ 1 2)`, das weiter 3 ist, sind das, was jeder erwartet. Allgemeine Operatoren über Zahlen kann Fuga heute nicht, und keines der Programme vermisst sie; ein Interface dafür kann später dazukommen, ohne dass sich an A etwas ändert.

**Sätze.** Unter A: N1 bis N10 und N12. Unter B treten I1 bis I4 an die Stelle von N1 bis N5 und N7 bis N10; N6 und N12 gelten dann für Instanzen.

### Karte 3: Darf ein eigenes Interface über zwei Typen gehen?

**Worum es geht.** Ein Interface sagt, was ein Typ können muss, etwa sich mischen lassen (`Lerp`). Heute steht darin ein Typ. Mit zweien ließe sich sagen, was für ein Paar gilt:

```fuga
(definterface Trifft [a b] (trifft [(x a) (y b)] -> Bool))
(instance Trifft Kreis Rechteck (trifft [k r] …))
```

**A (Empfehlung): Nein, vorerst.** Ein eigenes Interface hat genau einen Typparameter; mehr sind `E-FORM-03`, und die Meldung nennt den Ausweg.

**B: Ja.** Dann braucht es Regeln, welche Instanz ein Aufruf findet, was `->` in `[a b -> c]` heißt und wie `:where` ein Paar nennt (J1 bis J4).

| Programm | A | B |
| --- | --- | --- |
| `(definterface Mischen [t] …)` | gültig wie heute | gültig wie heute |
| `(definterface Trifft [a b] …)` | `E-FORM-03` an der Definition | gültig |
| `(trifft kreis rechteck)` mit Instanz | – | nimmt die Instanz für Kreis und Rechteck |
| `(trifft rechteck kreis)` ohne Instanz | – | `E-TYP-12` |
| eine Liste aus Kreisen und Rechtecken, jeder gegen jeden | ein Enum `Form` und ein `match` über beide | dasselbe Enum und `match`: Eine Liste hat einen Typ, und das Interface hilft nicht |
| `korpus/22-pga` Zeile 18 | ein Befund; mit Karte 1 schreibt es `*` anders hin | die Zeile bliebe falsch, denn eine Methode darf nicht `*` heißen ([[IFACE-10]]) |

Die Ergebnisse in dieser Tabelle sind von Hand gerechnet.

**Warum A.** Das einzige Programm im Korpus, das zwei Typen will, will sie für `*`, und das beantwortet Karte 1. Probe 55 (Formen, die sich treffen) wollte im ersten Entwurf ein Interface über zwei Typen. Sie brauchte am Ende trotzdem das Enum, weil Kreise und Rechtecke in einer Liste liegen. Die Marionette mit Motoren (`marionette-ga/41a`) kommt mit einem Typparameter aus, denn der Motor steht fest: „`sandwich` über Punkt und Linie: `(definterface Move [t] (sandwich [(m Motor) (x t)] -> t))`“ (`korpus/41-befunde.md`, Abschnitt 4). Und ein Nein lässt sich später ohne Schaden aufheben: Was heute ein Fehler ist, darf morgen gültig werden, umgekehrt nicht. **Gegenposition.** Wer Umrechnungen von jedem Typ in jeden schreiben will, `(umrechnen a) -> b`, braucht B. Kein Programm tut das bisher.

**Sätze.** Unter A: N11. Unter B: J1 bis J4.

## Punkte ohne Karte

Sie gelten, wenn Karte 1 B oder C ergibt, außer P10. Keiner davon entscheidet in einem Programm des Korpus oder eines Szenarios, ob es einen Fehler bekommt oder wie es läuft (ADR-0079 Satz 1).

**P1 Jede Richtung einzeln.** `(* 2 matrix)` und `(* matrix 2)` sind zwei Definitionen (N1). Dass `a * b` dasselbe ist wie `b * a`, stimmt für Matrizen und Motoren nicht, also rät der Prüfer es nicht. Bei Vektoren steht die Zahl auf beiden Seiten ([[LIB-33]]); das bleibt. Fehlt eine Richtung, ist es `E-TYP-09`, und die Meldung nennt die andere.

**P2 Eine Zahl ohne Punkt.** Neben einem Vektor aus `Float` darf man `2` statt `2.0` schreiben ([[LIB-34]]). Neben einem eigenen Typ gilt dasselbe, wenn die Definition nur `Float` kennt (N6). Kennt sie `Int` und `Float`, ist `2` ein `Int`, wie [[NUM-08]] es sonst sagt.

| mit `(defop * [(k Float) (m Meter)] -> Meter …)` | Ergebnis |
| --- | --- |
| `(* 2 (Meter :wert 3.0))` | 6 Meter |
| `(* 2 3 (Meter :wert 3.0))` | 18 Meter |
| `(* (Meter :wert 3.0) 2)` | `E-TYP-09`: Die andere Richtung fehlt |

| mit `Int * Bruch → Bruch` und `Float * Bruch → Float`, 1/2 | Ergebnis |
| --- | --- |
| `(* 2 b)` | der Bruch 2/2 |
| `(* 2.0 b)` | 1.0 |

**P3 Mehr als zwei Argumente** rechnen von links wie überall: „`(op a b c …)` ist `(op (op a b) c …)`.“ ([[LIB-04]]). Jeder Schritt sucht sich seine Definition. Kein neuer Satz; das Beispiel ist die Zeile des Kalman-Filters.

**P4 Das Minus davor** braucht seine eigene Definition mit einem Parameter (N2). `(- m)` aus `0 - m` zu machen ginge nur, wenn der Typ eine Null hätte. Ohne sie ist `(- m)` `E-TYP-09` wie heute.

**P5 `derive` schreibt keine Rechenzeichen.** `korpus/22-pga` fragt: „(derive Add Scale Motor) feldweise?“ Feld für Feld stimmt `+` für Vektoren, Matrizen und komplexe Zahlen, aber nicht für Brüche: 1/2 + 1/3 wäre 2/5. `*` Feld für Feld stimmt für keinen der Typen in diesem Dokument. Die Menge der Interfaces für `derive` legt das Paket Text und Daten fest: `Eq`, `Ord`, `Hash` und `Lerp`. Es bleibt dabei; kein neuer Satz.

**P6 `sum` und `mean` bleiben bei den Typen der Bibliothek.** Über eine leere Liste ergibt `sum` 0 ([[COLL-50]]), und welcher Bruch oder welche Matrix 0 ist, weiß die Bibliothek nicht. Für eigene Typen heißt es `(fold null xs (fn [a b] (+ a b)))`: Mit der Null 0/1 ergeben 1/2 und 1/3 dort 5/6. `(sum brueche)` bleibt `E-TYP-09`. **Zweifel:** Probe 56 hat genau das vermisst. Eine andere Antwort wäre eine Null je Typ, etwa als weitere Definition; das ist mehr Sprache für eine Zeile, die `fold` schon kann. Kein neuer Satz.

**P7 Rechenzeichen lesen nichts und merken sich nichts** (N8). Wer `(+ a b)` liest, erwartet, dass nur `a` und `b` zählen. So verlangt es Fuga von Methoden schon ([[PURE-22]]), mit `E-FREI-01`. Ein `defop` mit Zustand heißt weiter mit einem Wort.

**P8 Im ganzen Programm, einmal je Paar** (N4, N9, N10). Käme es darauf an, welche Module man benutzt, wäre dieselbe Zeile hier eine Rechnung und dort ein Fehler. Instanzen halten es ebenso ([[MOD-49]], [[MOD-50]]).

**P9 Ein Name statt des Werts.** `(let [+ …] …)` verdeckt `+` weiter für sein ganzes `let`, auch das eigene ([[DEFOP-09]]). `+` ohne Klammern als Wert, `(fold null xs +)`, kennt das Modell heute für keinen Typ und hält an; dieses Paket ändert daran nichts. Kein neuer Satz.

**P10 `mod`, `min`, `max`, `abs`, `<` und `=` gehören nicht dazu.** `mod`, `min`, `max` und `abs` sind schon Wörter; `(betrag z)` ist für eine komplexe Zahl so gut wie `(abs z)`. `=` und `<` haben mit `Eq` und `Ord` ihren Weg. Das Paket Text und Daten lässt `Ord` nur von `derive` schreiben, Feld für Feld. Ein Bruch vergleicht sich so falsch: 1/2 läge vor 1/3, weil 2 vor 3 liegt. Wer Brüche sortiert, nimmt den Wert als Schlüssel. Kein neuer Satz.

## Graph, Meldungen, GPU, Engine

**Im Graphen.** Der Knoten heißt `*` und hat zwei Eingänge, für Zahlen, Vektoren und eigene Typen derselbe. Welche Rechnung dahintersteht, folgt aus den beiden Kabeln, wie heute bei Zahl und Vektor. Hängt erst eines daran, kann der Editor anbieten, was daneben passt, denn alle Definitionen stehen im Programm. Ein Klick auf den Knoten öffnet unter Karte 2 A den eigenen Graphen dahinter. Vorher weiß der Editor den Typ des Ausgangs nicht; auch das ist bei Vektoren heute so. In vvvv gamma heißt derselbe Gedanke „Adaptive Nodes“. Zum Editor gibt es noch keinen entschiedenen Text; das hier ist, was die Antwort ihm erlaubt, kein Satz.

**Meldungen.** Heute sagt `(+ m m)`: „+: erwartet ?, ist M“. Das hilft niemandem. Der Bau macht daraus: „`*` mit `Vektor` und `Matrix` gibt es nicht; dieses Programm hat `*` für `Matrix` und `Vektor`“, und wenn es keines hat, den Vorschlag `(defop * [(a Vektor) (b Matrix)] -> … …)`. Der Code bleibt `E-TYP-09`. Auch unter Karte 1 A lohnt sich die bessere Meldung, dann mit dem Rat, einen Operator mit Namen zu schreiben.

**Typen, die noch niemand kennt.** In `(fn [v] (* m v))` ist der Typ von `v` offen, bis jemand den `fn` aufruft. Der Prüfer wartet dann, wie heute neben einem Vektor ([[LIB-34]]). Mit einem `Vektor` (1, 4) und der Matrix (2 0; 0 1) ergibt der Aufruf (2, 4). In manchen Sprachen macht das Zusammenspiel von überladenen Zeichen und Zahlen ohne Typ das Prüfen sehr langsam, in Swift vor allem. Hier droht das nicht: Der Prüfer probiert nichts durch, er wartet, bis beide Typen bekannt sind, und schlägt einmal nach.

**GPU.** Ein eigenes Rechenzeichen läuft im Shader, wo jeder eigene Operator läuft, mit denselben Grenzen ([[GPU-25]]): keine Listen, keine Rekursion. `(+ (* c c) c)` mit komplexen Zahlen in einem `generate` von 2 × 2 Texeln ergibt im Versuch die Werte 0.25, 1.25, −0.25 und 0.75. WGSL kann eigene Rechenzeichen nicht: Dort sind nur die eingebauten überladen, und zwei Funktionen dürfen nicht gleich heißen. Die Engine schreibt deshalb je Definition eine Funktion mit eigenem Namen und setzt ihren Aufruf ein. Eine Matrix aus Listen, wie im Kalman-Filter, geht im Shader nicht, eine aus festen Feldern schon.

**Bilder aus eigenen Typen.** „Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld.“ ([[RASTER-08]]). Das Paket Rechnen mit Bildern (Pull Request 365) liest „jede Rechnung“ so, dass ein Raster aus Records rechnet, was der Record rechnet. Dabei bleibt es: `(* bild bild)` aus komplexen Zahlen rechnet an jedem Texel das eigene `*`. Feld für Feld wäre es falsch. Ohne eigenes `*` ist es `E-TYP-09`, wie dort beschrieben.

**Engine.** Welche Definition gilt, steht nach dem Prüfen fest. Beim Laufen wird nichts gesucht; ein eigenes Rechenzeichen kostet so viel wie derselbe Operator mit einem Namen. In `engine/` gibt es dafür heute nichts zu ändern: Sie liest Programme bisher nur.

**Was der Bau kostet.** Unter Karte 2 A eine weitere Quelle für die Tabelle, die es für Vektoren und Zeiten schon gibt (`TYPE_PAIRS` und `PAIRS` in [[73-library]]), die Ausnahmen in [[52-defop]] und die Regeln zu N1 bis N10. Unter Karte 2 B dasselbe und dazu eine neue Form von `instance` in [[59-interfaces]]. Karte 3 A ist ein Befund statt eines Halts; Karte 3 B ist mehr Arbeit als Karte 1 und 2 zusammen, weil die Suche nach der Instanz über mehrere Typen ginge.

## Wurzeln und Konflikte

Eine Wurzel ist Karte 1: Ohne sie entfallen Karte 2 und alle Punkte außer P10. Vier entschiedene Sätze über Operatoren ändern sich unter der Empfehlung:

| Satz heute | Satz danach |
| --- | --- |
| [[DEFOP-08]] „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“ | N5 |
| [[DEFOP-11]] „Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition.“ | N4 |
| [[DEFOP-12]] „Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`; sonst meldet der Prüfer `E-NAME-04` an der Definition.“ | N3; ihr Beispiel `(defop + [(a Int) (b Int)] -> Int a)` bleibt `E-NAME-04`, denn dort steht kein eigener Typ |
| [[DEFOP-28]] „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ | N7 |

Dazu verengen sich zwei Sätze über Module: [[MOD-01]] („Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in dem Modul, das ihn definiert, dort auch vor seiner Definition, und in jedem Modul, in das `use` ihn bringt.“), denn ein Rechenzeichen gilt im ganzen Programm (N9), und [[MOD-03]] („Was [[DEFOP-11]], [[REC-14]] und [[IFACE-13]] mit `E-NAME-02` melden, melden sie nur für zwei Definitionen in einem Modul.“), denn zwei gleiche Rechenzeichen sind auch in zwei Modulen ein Fehler (N10). [[IFACE-10]] bleibt, wie es ist.

Unter Karte 2 B ändert sich von alledem nichts, unter Karte 1 A auch nicht. Karte 3 A ersetzt [[IFACE-04]] durch einen Satz, der dasselbe sagt und den Code nennt (N11).

Nicht berührt ist das Paket Gemälde und Animation (Pull Request 348). Es nennt als Grund für `compose` statt `*`, dass Fuga nicht überlädt. Unter der Empfehlung stimmt dieser Grund für eigene Typen nicht mehr; `Pose` ist aber ein Typ der Bibliothek, und seinen Namen hat Johannes dort schon gesehen. Es bleibt bei `compose`.

## Folgerungen

- **Z1 `korpus/22-pga`** bekommt in jedem Fall einen Befund an Zeile 18. Unter der Empfehlung entfällt die Zeile, und die erzeugte Datei definiert `*` und `+` mit `defop`. Der Korpus bleibt, wie er ist; was der Prüfer dort meldet, steht in den Erwartungen des Treibers.
- **Z2 Rekursion.** `(defop + [(a Bruch) (b Bruch)] -> Bruch (+ a b))` ruft sich selbst auf und läuft bis zur Grenze der Tiefe ([[PURE-29]]), wie jeder Operator, der das tut.
- **Z3 Zustand außen.** `(+ (prev weg (Meter :wert 0.0)) (Meter :wert 0.5))` zählt 0.5, 1.0, 1.5 Meter in drei Ticks: `prev` steht beim Aufrufer, nicht im Zeichen.
- **Z4 Enums** gehen wie Records: Mit `(defenum Drehung (Keine) (Um Float))` und einem eigenen `+` ist `(+ (Um 0.25) (Um 0.5))` `(Um 0.75)`.
- **Z5 `|>`** setzt wie immer das erste Argument ein ([[DEFOP-29]]): `(|> meter (* 2))` ist `(* meter 2)`.
- **Z6 `:private`** kann ein Rechenzeichen nicht nennen, denn es gehört keinem Modul allein (N9); `(module m :private [*])` ist `E-MODUL-02` wie heute.

## Wortlaut der neuen Sätze

Unter den Empfehlungen, Karte 1 C, Karte 2 A, Karte 3 A. „Eigener Typ“ heißt hier: ein Record oder ein Enum, das das Programm definiert, in welchem Modul auch immer.

- **N1** Ein `defop` mit genau zwei positionellen Parametern und keinem benannten, von denen mindestens einer einen eigenen Typ hat, darf `+`, `-`, `*` oder `/` heißen und legt dieses Rechenzeichen für die Typen seiner Parameter in ihrer Reihenfolge fest.
- **N2** Ein `defop` mit genau einem Parameter, der einen eigenen Typ hat, darf `-` heißen und legt `(- x)` für diesen Typ fest.
- **N3** (statt [[DEFOP-12]]) Der Name eines `defop`, der kein eigenes Rechenzeichen ist, beginnt mit einem Kleinbuchstaben und nicht mit `def`; sonst meldet der Prüfer `E-NAME-04` an der Definition.
- **N4** (statt [[DEFOP-11]]) Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition, zwei eigene Rechenzeichen nur, wenn sie für dieselben Typen dasselbe Zeichen festlegen.
- **N5** (statt [[DEFOP-08]]) Heißt ein `defop`, der kein eigenes Rechenzeichen ist, wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.
- **N6** Eine Zahl ohne Punkt neben einem eigenen Typ ist ein `Float`, wenn das Rechenzeichen dort nur für `Float` festgelegt ist, und sonst ein `Int`.
- **N7** (statt [[DEFOP-28]]) Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces und über die Rechenzeichen `+`, `-`, `*` und `/`.
- **N8** Ein eigenes Rechenzeichen ist umgebungsfrei: Liest es etwas, auch über einen Aufruf, oder hat es Zustand oder eine Wirkung, ist das `E-FREI-01` an seiner Definition.
- **N9** Ein eigenes Rechenzeichen gilt im ganzen Programm, auch in Modulen, die sein Modul nicht benutzen.
- **N10** Legen zwei Module dasselbe Rechenzeichen für dieselben Typen fest, meldet der Prüfer `E-NAME-02` an beiden Definitionen.
- **N11** (statt [[IFACE-04]], beantwortet [[NR-41]]) Ein eigenes Interface hat genau einen Typparameter; mehrere sind `E-FORM-03` an der Definition.
- **N12** Steht an einem Rechenzeichen ein Argument von einem eigenen Typ, ist der Aufruf der Aufruf des `defop`, der das Zeichen für die Typen der Argumente festlegt; gibt es keinen, ist es `E-TYP-09`.

Unter Karte 1 B zusätzlich:

- **N1b** Haben die Parameter eines eigenen Rechenzeichens zwei verschiedene Typen, ist einer davon `Int` oder `Float`, und das Ergebnis hat den eigenen Typ; sonst ist sein Name `E-NAME-04`.

Unter Karte 2 B statt N1 bis N5 und N7 bis N10. In N6 und N12 steht dann „Instanz“ statt „`defop`“. Was N8 bis N10 sagen, gilt für Instanzen schon ([[PURE-22]], [[MOD-49]], [[MOD-50]]):

- **I1** Die Bibliothek hat die Interfaces `Add`, `Sub`, `Mul` und `Div` mit den Methoden `+`, `-`, `*` und `/` über zwei Typen und ein Ergebnis und `Neg` mit der Methode `-` über einen Typ.
- **I2** Eine Instanz von ihnen nennt ihre Typen als `[A B -> C]`, eine von `Neg` als `[A -> C]`.
- **I3** Mindestens einer der Typen vor dem Pfeil ist ein eigener Typ; sonst ist die Instanz `E-TYP-14`.
- **I4** Zwei Instanzen desselben dieser Interfaces mit denselben Typen vor dem Pfeil sind `E-TYP-14`.

Unter Karte 3 B statt N11:

- **J1** Ein eigenes Interface hat einen oder mehrere Typparameter; hinter einem Pfeil steht einer, der aus denen davor folgt.
- **J2** Jeder Typparameter vor dem Pfeil steht im Typ eines Parameters jeder Methode; sonst ist es `E-FORM-03`.
- **J3** Ein Aufruf nimmt die Instanz für die Typen an den Stellen der Typparameter vor dem Pfeil; gibt es keine, ist es `E-TYP-12`.
- **J4** `:where` nennt ein solches Interface mit allen Typen, `:where [(Trifft a b)]`.

## Die Sätze an Beispielen

Gerechnet mit dem Versuch, außer wo „von Hand“ steht. `Meter`, `Bruch`, `Matrix` und `Vektor` sind Records.

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N1 | `(defop * [(a Meter) (b Meter)] -> Quadratmeter …)`, 3 mal 4 | `(Quadratmeter :wert 12.0)` |
| N1 | `(defop * [(d Dreh) (v Vec2)] -> Vec2 …)`, eine Vierteldrehung mal (1, 0) | `(0.0 1.0)` |
| N1, N3 | `(defop * [(a Vec2) (b Vec2)] -> Float …)`: kein eigener Typ | `E-NAME-04`, von Hand |
| N1, N3 | `(defop + [(a Meter) (b Meter) (c Meter)] -> Meter …)` | `E-NAME-04`, von Hand |
| N2 | `(defop - [(a Meter)] -> Meter …)`, `(- (Meter :wert 2.0))` | `(Meter :wert -2.0)` |
| N2 | nur `(defop - [(a Meter) (b Meter)] …)`, `(- (Meter :wert 2.0))` | `E-TYP-09` |
| N4 | `+` für zwei `Meter` und `+` für zwei `Bruch` | beide gelten, von Hand |
| N4 | `+` für zwei `Meter`, zweimal | `E-NAME-02` an der zweiten, von Hand |
| N5 | `+` für zwei `Meter`, daneben `(+ 1 2)` | 3 |
| N6 | die beiden Tabellen in P2 | dort |
| N8 | `(defop + [(a Meter) (b Meter)] -> Meter (let [n (prev n 0)] a))` | `E-FREI-01`, von Hand |
| N9, N10 | `*` für zwei `Matrix` in zwei Modulen | `E-NAME-02` an beiden, von Hand |
| N11 | `(definterface Trifft [a b] …)` | `E-FORM-03`, von Hand |
| N12 | `(* v m)`, wo es nur `Matrix * Vektor` gibt | `E-TYP-09` |
| N12 | `(let [f (fn [x] (+ x x))] (f (Meter :wert 2.0)))` | `(Meter :wert 4.0)` |
| N12 | `(defop doppelt [(x t)] -> t (+ x x))` | `E-TYP-09` wie heute |

## Nicht in diesem Paket

- **`<`, `sort` und `Ord` für eigene Typen:** Paket Text und Daten, Pull Request 374 (P10).
- **`sum` über `Vec2`** ist heute `E-TYP-09`, obwohl `+` dort geht. Das meldet die Suche nach Lücken als Fehler des Modells.
- **Allgemeine Operatoren über Zahlen,** `(defop doppelt [(x t)] -> t (+ x x))`. Kein Programm braucht sie; der Weg dorthin wäre ein Interface der Bibliothek.
- **Instanzen für Listen,** `(instance Plus (List t) …)`: heute `E-TYP-03`. Wer mit Listen rechnen will, packt sie in einen Record.
- **Fertige Matrizen in der Bibliothek.** Sie lösten den Kalman-Filter, aber weder Brüche noch Motoren noch Meter; Matrix 4 × 4 hat das Paket Gemälde und Animation für Posen verworfen.
- **Einheiten, die sich selbst ausrechnen.** Aus Meter durch Sekunde von selbst eine Geschwindigkeit zu machen, wäre ein eigenes System von Typen.

## Belege

- Stand der Sprache: `python model/spec.py run` an `main` bei bc2cdbd, für jede Zeile der Tabelle unter „Was heute gilt“.
- Programme: `docs/brainstorming/korpus/22-pga.fuga`, `docs/brainstorming/korpus/41-befunde.md` Abschnitt 4, `docs/brainstorming/marionette-ga/41a-marionette-pga.fuga`. Die Probeprogramme 17, 47, 54, 55 und 56 liegen nicht im Repository; ihre Zeilen stehen oben. Ihre heutige Fassung lief mit einer Vorschau offener Pakete, nicht mit `main`.
- WGSL: [die Spezifikation des W3C](https://www.w3.org/TR/WGSL/): Überladen sind dort nur vordefinierte Operatoren und Funktionen, und zwei Deklarationen auf oberster Ebene dürfen nicht gleich heißen.
- Swift: [Exponential time complexity in the Swift type checker](https://www.cocoawithlove.com/blog/2016/07/12/type-checker-issues.html), 2016, über Swift 3; neuere Fassungen habe ich nicht gemessen.
- vvvv gamma: [Language, Adaptive Nodes](https://thegraybook.vvvv.org/reference/language/language.html).
