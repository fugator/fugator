# Eigene Typen und Rechenzeichen: Fragen zum Entscheiden

Paket Eigene Typen und Rechenzeichen, [Issue #408](https://github.com/fugator/fugator/issues/408). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Programm kann heute eigene Typen bauen, etwa eine Matrix, einen Bruch oder einen Meter, aber nicht mit ihnen rechnen wie mit Zahlen: `(* m v)` ist ein Fehler, und das Programm darf nicht sagen, was `*` für seine Matrix heißt. Es schreibt `(mal m v)`.
2. **Karte 1:** Dürfen eigene Typen `+`, `-`, `*` und `/` selbst festlegen? Ich empfehle: ja, für jedes Paar von Typen, in dem ein eigener steht.
3. **Karte 2**, nur wenn Karte 1 kein Nein ist: Wie schreibt man es hin? Ich empfehle: wie einen eigenen Operator, `(defop * [(m Matrix) (v Vektor)] -> Vektor …)`.
4. Ohne Karte, unter P11: Ein eigenes Interface bleibt vorerst bei einem Typ ([[NR-41]]).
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

Keines braucht Matrix mal Vektor mit zwei verschiedenen eigenen Typen: Der Kalman-Filter schreibt seinen Vektor als Matrix mit einer Spalte. Allen fünf reicht die kleinere Antwort B auf Karte 1. In Probe 17 (Geld in Cent) und in der klassischen Marionette (`marionette-ga/41b`) hat niemand eigene Zeichen vermisst. In den Programmen der Szenarien (`korpus/neu/`) scheitert kein Rechenzeichen an einem eigenen Typ, und keines schreibt sich einen Operator wie `mal` oder `plus`.

**Wie gerechnet ist.** Was heute gilt, sagt `python model/spec.py run` an `main` bei bc2cdbd. Was unter den Empfehlungen herauskommt, habe ich an einer Wegwerf-Kopie des Modells rechnen lassen, in der ein `defop *` eine Zeile in der Tabelle der Rechenzeichen ist. Der Versuch liegt nicht im Repository und ist nicht geprüft wie das Modell. Wo ein Ergebnis von Hand kommt, steht es dabei.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Welches `defop` hinter einem Zeichen steht, liest der Prüfer am Text, und was es rechnet, hängt nur an den Argumenten (N7). Die Gesetze [[ZS-20]] bis [[ZS-24]] halten, denn ein Aufruf von `(* m v)` ist der Aufruf eines eigenen Operators, und den kennen sie schon. [[ZS-30]] (was reiner Text ist, darf stehen bleiben) hält aus demselben Grund. [[ZS-26]] (gleichbedeutende Fassung) hält: Welche Definition gilt, hängt an den Typen, nicht daran, wie der Text aussieht. Kein Programm, das heute ohne Fehler läuft, rechnet danach etwas anderes: Mindestens einer der beiden Typen muss dem Programm gehören (N1), und dort ist heute jedes Rechenzeichen `E-TYP-09`. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Was heute gilt

- „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ ([[DEFOP-28]], aus `kern.md` 10.1 K1 Regel 4.) Überladen heißt: Derselbe Name tut je nach Typ etwas anderes.
- Für ihre eigenen Typen überlädt die Bibliothek die vier Zeichen schon. „`+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.“ ([[LIB-33]]). Dazu kommen Farben ([[LIB-43]]) und Zeiten ([[TIME-05]]). Was in ihrer Tabelle nicht steht, ist `E-TYP-09` ([[73-library]]).
- „Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`; sonst meldet der Prüfer `E-NAME-04` an der Definition.“ ([[DEFOP-12]]). Eines ihrer Beispiele ist `(defop + [(a Int) (b Int)] -> Int a)`.
- „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“ ([[IFACE-10]]). Also darf auch keine Methode eines eigenen Interfaces `*` heißen. Und dürfte sie es, meinte `*` im ganzen Modul diese Methode ([[DEFOP-08]] mit [[IFACE-10]]), und `(* 2 3)` ginge dort nicht mehr. Über ein eigenes Interface führt also kein Weg zu eigenen Rechenzeichen.
- „Es gibt keine Überladung nach der Anzahl der Argumente.“ ([[DEFOP-27]]). Für das `-` der Bibliothek gilt das schon nicht: `(- x)` negiert ([[LIB-08]]).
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

Karte 2 kommt erst nach der Antwort auf Karte 1, und nur, wenn sie kein Nein ist.

| Karte | Frage | Programm | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Dürfen eigene Typen `+ - * /` selbst festlegen? | `korpus/22-pga`, `(* (exp …) b.pose)` und `(* (- 1.0 w) a)` | A (nein): Fehler, es heißt etwa `(compose …)` und `(scale …)`. B und C: wie geschrieben | unter A keiner; unter B und C [[DEFOP-28]] (`kern.md` K1 Regel 4) und, je nach Karte 2, die unter „Wurzeln und Konflikte“ |
| 2 | Wie schreibt man es hin? | `korpus/22-pga`, „instance Mul Motor Motor, Mul Float Bivector“ | A: `(defop * [(a Motor) (b Motor)] -> Motor …)`. B: `(instance Mul [Motor Motor -> Motor] …)` | A: die Regeln über Namen von Operatoren und über Module. B: [[IFACE-06]] und [[IFACE-11]] |

Ohne Karte bleiben P1 bis P11 und die Folgerungen Z1 bis Z6. Sie beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden Punkt einzeln (ADR-0047 Satz 4). An zwei Punkten zweifle ich, ob man ihre Antwort spürt: P6 (`sum` über eigene Typen) und P11 (Interfaces über zwei Typen, [[NR-41]]). Willst du für einen davon oder einen anderen eine Karte, bekommt er eine (ADR-0079 Satz 5).

## Die Fragen mit Karte

### Karte 1: Dürfen eigene Typen `+ - * /` selbst festlegen?

**Worum es geht.** Für Zahlen, Vektoren und Farben schreibst du `(* a b)`. Für deine eigene Matrix musst du heute einen Namen erfinden. Drei Antworten sind möglich.

**A: Nein.** Eigene Typen rechnen mit Namen: `(mal matrix vektor)`. Nichts wird gebaut, kein entschiedener Satz ändert sich, und niemand muss neue Regeln lernen. Wer `*` sieht, weiß weiter, dass dort Zahlen, Vektoren, Farben oder Zeiten stehen und dass es wenig kostet. Das offene Paket Gemälde und Animation (Pull Request 348) hält es ebenso: Zwei Posen verbindet dort `compose` und nicht `*`.

**B: Nur mit demselben Typ und mit Zahlen.** `Bruch + Bruch`, `Matrix * Matrix`, `2 * Matrix`, und heraus kommt wieder derselbe Typ. Das reicht für alle fünf Programme oben. Nicht gehen `Matrix * Vektor` und `Meter * Meter → Quadratmeter`.

**C (Empfehlung): Jedes Paar, in dem ein eigener Typ steht.** Dazu `Matrix * Vektor → Vektor`, `Meter * Meter → Quadratmeter` und `Drehung * Vec2 → Vec2`.

Die Beispiele, unter B und C gerechnet mit dem Versuch:

| Programm | A | B | C |
| --- | --- | --- | --- |
| 1/2 + 1/3 als `Bruch` | `(plus a b)` | `(+ a b)` = 5/6 | wie B |
| `(+ (* z z) c)`, dreimal von 0 an, c = −0.5 + 0.5i | `(plus (mal z z) c)` | −0.25 + 0.5i | wie B |
| `(+ (* F P (transpose F)) Q)` mit F = (1 0.5; 0 1), P = Einheit, Q = 0.25 · Einheit | `(plus (mal (mal F P) (transpose F)) Q)` | (1.5 0.5; 0.5 1.25) | wie B |
| `(* m v)` mit der Matrix (1 0.5; 0 1) und dem Vektor (2, 4) | `(mal m v)` | `E-NAME-04` an der Definition; der Vektor muss eine Matrix mit einer Spalte sein | (4, 4) |
| 3 Meter mal 4 Meter | `(flaeche a b)` | `E-NAME-04` an der Definition | 12 Quadratmeter |
| `(+ m (* m m))`, Meter plus Quadratmeter | hängt an den Signaturen der Namen: ebenso `E-TYP-09` | geht nicht, `m * m` ergibt nie Quadratmeter | `E-TYP-09`: Der Prüfer findet den Rechenfehler |
| `(+ 1 2)`, `(* 2.0 (vec2 1.0 2.0))` | wie heute | wie heute | wie heute |

**Was für ein Ja spricht.** Formeln bleiben lesbar, wo sie es am nötigsten haben. Die Zeile des Kalman-Filters steht so in jedem Lehrbuch; mit Namen muss man sie von innen nach außen entziffern. Die Bibliothek nimmt sich dieselbe Freiheit für Vektoren, Farben und Zeiten schon. Und wer aus anderen Sprachen kommt, ob Mensch oder Sprachmodell, versucht es als Erstes: In drei der 56 Probeprogramme stand im ersten Entwurf ein Rechenzeichen für einen eigenen Typ.

**Was dagegen spricht.** Es geht nur um die Schreibweise. Das sagte schon der Befund zur Marionette mit Motoren über die Frage, ob `*` beides heißen darf: „Das ist Schreibweise, nicht Machbarkeit.“ (`korpus/41-befunde.md`, Abschnitt 4). `*` sagt dann nicht mehr, was es tut und was es kostet: Hinter `(* a b)` können 4 Multiplikationen stehen oder 48, wie bei zwei Motoren. Um es zu wissen, muss man die Typen kennen; der Editor kann sie zeigen, gedruckter Text nicht. Ein Rechenzeichen wirkt außerdem im ganzen Programm, ohne dass ein `use` darauf hinweist. Und die Sprache wächst um zehn Sätze, darunter eine Ausnahme von ihrem Grundsatz, dass ein Name eine Signatur hat.

**Warum C und nicht B.** Kein Programm, das ich gefunden habe, braucht C. Ich empfehle es trotzdem, weil B fast nichts spart: Der Prüfer sucht in beiden Fällen nach den Typen beider Argumente, und B braucht einen Satz mehr, der verbietet. Matrix mal Vektor und Meter mal Meter sind auch die ersten zwei Beispiele, die einem zu der Frage einfallen; mit B müsste man erklären, warum gerade sie nicht gehen. **Was C nicht kann:** Einheiten rechnet es nicht von selbst aus. Jedes Paar schreibt jemand hin, `Meter * Sekunde` also auch.

**Sätze.** Unter C: N1 bis N9 und N11. Unter B dazu N1b. Unter A keiner; die bessere Meldung unten lohnt sich trotzdem.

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

Beide rechnen dasselbe. Verschieden sind nur die Codes mancher Fehler: Zweimal dieselbe Festlegung ist unter A `E-NAME-02`, unter B `E-TYP-14`.

**A (Empfehlung): `defop` mit dem Zeichen als Namen.** Wer einen eigenen Operator schreiben kann, kann damit auch ein Rechenzeichen schreiben; es gibt nichts Neues zu lernen. Die Typen stehen an den Parametern. Im Graphen ist es ein eigener Graph mit zwei Eingängen und einem Ausgang wie jeder `defop`. In den Zeichnungen, die es vom Korpus gibt (`korpus/graphen.html`), ist ein `defop` ein Graph und eine `instance` nur eine Karte mit Text. Und eine Fehlermeldung kann die Zeile vorschlagen, die fehlt.

Der Preis: Es sieht aus wie ein `defop`, verhält sich aber wie eine Instanz. Es darf mehrere davon geben, mit verschiedenen Typen. Es verdeckt das eingebaute `*` nicht. Es gilt im ganzen Programm, auch wo kein `use` sein Modul nennt. Und es darf nichts lesen und sich nichts merken. Dafür braucht es einen Satz, N3: Ein eigenes Rechenzeichen ist kein Name. Er nimmt es von elf entschiedenen Regeln über Namen aus; sie stehen unter „Wurzeln und Konflikte“.

**B: `instance` für Interfaces der Bibliothek,** `Add`, `Sub`, `Mul`, `Div` und `Neg`. Was sich wie eine Instanz verhält, sieht dann auch so aus, und „Überladung nach Typ geht nur über Interfaces“ ([[DEFOP-28]]) bleibt Wort für Wort stehen. Alles, was für Instanzen in Modulen gilt, passt ohne Ausnahme. Ein allgemeiner Operator könnte später sagen, was er braucht: `:where [(Add t)]`. So ähnlich steht es in `korpus/22-pga`, und zwei der Probeprogramme schrieben im ersten Entwurf `(instance Num Bruch …)` und `(instance Num Complex …)`. Am entschiedenen Text ist B die kleinere Änderung: [[IFACE-06]] bekommt eine zweite Gestalt, und fehlt die Instanz, bleibt es bei `E-TYP-09` statt `E-TYP-12` ([[IFACE-11]]).

Der Preis: fünf Namen, die man kennen muss, eine neue Schreibweise `[Matrix Vektor -> Vektor]`, die es sonst nirgends gibt, und die Typen stehen nicht an den Parametern ([[IFACE-09]]).

**Nicht auf der Karte** steht eine Mischung, `(instance * [(m Matrix) (v Vektor)] -> Vektor …)`. Sie ist so kurz wie A und braucht bei den Namen keine Ausnahme, weil sie eine Instanz ist. Nur hätte `instance` dann zwei Gestalten: einmal ohne Typen und mit dem Namen der Methode innen, einmal mit Typen und ohne Methode. Wer sie besser findet als A und B, sagt es; sie ist möglich.

**Warum A.** Ich gewichte, was man beim Schreiben und im Graphen sieht, höher als die Zahl der Regeln, die sich ändern. Die Ausnahmen lernt niemand auswendig: Mehrere `defop *` für verschiedene Typen und ein `(+ 1 2)`, das weiter 3 ist, sind das, was jeder erwartet. Allgemeine Operatoren über Zahlen kann Fuga heute nicht, und keines der Programme vermisst sie; ein Interface dafür kann später dazukommen, ohne dass sich an A etwas ändert. **Wer anders gewichtet,** nimmt B: Sind dir wenige, gerade Regeln wichtiger als eine kurze Zeile, ist B die bessere Antwort.

**Sätze.** Unter A: N1 bis N9 und N11. Unter B treten I1 bis I4 an die Stelle von N1 bis N4, N6 und N7.

## Punkte ohne Karte

P1 bis P9 gelten, wenn Karte 1 B oder C ergibt, P10 und P11 in jedem Fall. Keiner davon entscheidet in einem Programm des Korpus oder eines Szenarios, ob es einen Fehler bekommt oder wie es läuft (ADR-0079 Satz 1).

**P1 Jede Richtung einzeln.** `(* 2 matrix)` und `(* matrix 2)` sind zwei Definitionen (N1). Dass `a * b` dasselbe ist wie `b * a`, stimmt für Matrizen und Motoren nicht, also rät der Prüfer es nicht. Bei Vektoren steht die Zahl auf beiden Seiten ([[LIB-33]]); das bleibt. Fehlt eine Richtung, ist es `E-TYP-09` (N8), und die Meldung nennt die andere.

**P2 Eine Zahl ohne Punkt.** Neben einem Vektor aus `Float` darf man `2` statt `2.0` schreiben, denn dort wird ein `Float` erwartet ([[LIB-34]]). Neben einem eigenen Typ soll dasselbe gelten, wenn es dieses Zeichen dort mit `Float` gibt und nicht mit `Int` (N5). Gibt es beide, ist `2` ein `Int`, wie [[NUM-08]] es sonst sagt.

| mit `(defop * [(k Float) (m Meter)] -> Meter …)` | Ergebnis |
| --- | --- |
| `(* 2 (Meter :wert 3.0))` | 6 Meter |
| `(* 2 3 (Meter :wert 3.0))` | 18 Meter; `(* 2 3)` wird als `Float` erwartet, also auch die 2 und die 3, wie neben einem Vektor heute |
| `(let [k 2] (* k (Meter :wert 3.0)))` | 6 Meter, ebenso |
| `(* 2 (Meter :wert 3.0))`, und es gibt auch `Meter * Meter` | 6 Meter: Eine Zahl ist nie ein `Meter` |
| `(* (Meter :wert 3.0) 2)` | `E-TYP-09`: Die andere Richtung fehlt |

| mit `Int * Bruch → Bruch` und `Float * Bruch → Float` (nur unter Karte 1 C), 1/2 | Ergebnis |
| --- | --- |
| `(* 2 b)` | der Bruch 2/2 |
| `(* 2.0 b)` | 1.0 |

**P3 Mehr als zwei Argumente** rechnen von links wie überall: „`(op a b c …)` ist `(op (op a b) c …)`.“ ([[LIB-04]]). Jeder Schritt sucht sich seine Definition. Kein neuer Satz; das Beispiel ist die Zeile des Kalman-Filters.

**P4 Das Minus davor** braucht seine eigene Definition mit einem Parameter (N1). `(- m)` aus `0 - m` zu machen ginge nur, wenn der Typ eine Null hätte. Ohne sie ist `(- m)` `E-TYP-09` wie heute.

**P5 `derive` schreibt keine Rechenzeichen.** `korpus/22-pga` fragt: „(derive Add Scale Motor) feldweise?“ Feld für Feld stimmt `+` für Vektoren, Matrizen und komplexe Zahlen, aber nicht für Brüche: 1/2 + 1/3 wäre 2/5. `*` Feld für Feld stimmt für keinen der Typen in diesem Dokument. [[IFACE-07]] nennt für `derive` „eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …)“; das offene Paket Text und Daten (Pull Request 374) schlägt genau diese vier vor. Rechenzeichen kommen nicht dazu. Kein neuer Satz.

**P6 `sum` und `mean` bleiben bei den Typen der Bibliothek.** Über eine leere Liste ergibt `sum` 0 ([[COLL-50]]), und welcher Bruch oder welche Matrix 0 ist, weiß die Bibliothek nicht. Für eigene Typen heißt es `(fold null xs (fn [a b] (+ a b)))`: Mit der Null 0/1 ergeben 1/2 und 1/3 dort 5/6. `(sum brueche)` bleibt `E-TYP-09`. **Zweifel:** Probe 56 hat genau das vermisst. Eine andere Antwort wäre eine Null je Typ, etwa als weitere Definition; das ist mehr Sprache für eine Zeile, die `fold` schon kann. Kein neuer Satz.

**P7 Rechenzeichen lesen nichts und merken sich nichts** (N7). Wer `(+ a b)` liest, erwartet, dass nur `a` und `b` zählen. So verlangt es Fuga von Methoden schon ([[PURE-22]]), mit `E-FREI-01`; wo der Befund steht, sagt [[PURE-34]]: in der Zeile dessen, was liest oder sich etwas merkt. Ein `defop` mit Zustand heißt weiter mit einem Wort.

**P8 Im ganzen Programm, einmal je Paar, und kein Name** (N3, N4, N6). Nehmen wir an, `geo` legt `+` für `Meter` fest und `farbe` legt `+` für `Lack` fest. Wäre `+` dort ein Name wie jeder andere, brächte `(use geo farbe)` ihn zweimal, und `(+ 1 2)` wäre `E-NAME-06` ([[MOD-12]]). Mit einem einzigen `use` verdeckte er das eingebaute `+` ([[MOD-11]]). Beides will niemand. Deshalb bringt `use` ihn nicht, `:private` nennt ihn nicht, und er gilt überall, wo ein Wert seines Typs steht. Instanzen halten es ebenso ([[MOD-49]], [[MOD-50]]).

**P9 Ein Name statt des Werts.** `(let [+ …] …)` verdeckt `+` weiter für sein ganzes `let`, auch das eigene ([[LET-08]]). `+` ohne Klammern als Wert, `(fold null xs +)`, kennt das Modell heute für keinen Typ und hält an; dieses Paket ändert daran nichts. Eine Methode eines eigenen Interfaces heißt auch künftig nicht `+` oder `*` (N9).

**P10 `mod`, `min`, `max`, `abs`, `<` und `=` gehören nicht dazu.** `mod`, `min`, `max` und `abs` sind schon Wörter; `(betrag z)` ist für eine komplexe Zahl so gut wie `(abs z)`. `=` und `<` haben mit `Eq` und `Ord` ihren Weg. Das offene Paket Text und Daten lässt `Ord` nur von `derive` schreiben, Feld für Feld. Ein Bruch vergleicht sich so falsch: 1/2 läge vor 1/3, weil 2 vor 3 liegt. Wer Brüche sortiert, nimmt den Wert als Schlüssel. Kein neuer Satz.

**P11 Ein eigenes Interface hat einen Typ** ([[NR-41]], N10). Ein Interface sagt, was ein Typ können muss, etwa sich mischen lassen (`Lerp`). Mit zweien ließe sich sagen, was für ein Paar gilt:

```fuga
(definterface Trifft [a b] (trifft [(x a) (y b)] -> Bool))
(instance Trifft Kreis Rechteck (trifft [k r] …))
```

Empfehlung: nein, vorerst. Jede andere Zahl als eins ist `E-FORM-03`, und die Meldung nennt den Ausweg. Das einzige Programm im Korpus, das zwei Typen will, ist `22-pga`, und es will sie für `*`. Das beantwortet Karte 1; seine Zeile 18 bleibt unter jeder Antwort ein Fehler, denn eine Methode heißt nicht `*`. Deshalb hat der Punkt keine Karte (ADR-0079 Satz 1). Die Marionette mit Motoren kommt mit einem Typparameter aus, denn der Motor steht fest: „`sandwich` über Punkt und Linie: `(definterface Move [t] (sandwich [(m Motor) (x t)] -> t))`“ (`korpus/41-befunde.md`, Abschnitt 4).

**Zweifel:** Probe 55 (Formen, die sich treffen) schrieb im ersten Entwurf genau das Interface oben. Sie brauchte am Ende trotzdem ein Enum aus Kreis und Rechteck und ein `match`, weil beide in einer Liste liegen und eine Liste einen Typ hat. Wer Umrechnungen von jedem Typ in jeden schreiben will, bräuchte zwei Typen; kein Programm tut das bisher. Ein Ja verlangte mindestens fünf Sätze: welche Instanz ein Aufruf findet, was `->` in `[a b -> c]` heißt und wo eine Instanz das `c` nennt, dass zwei Instanzen für dasselbe Paar ein Fehler sind, wo jeder Typparameter stehen muss und wie `:where` ein Paar schreibt. Und ein Nein lässt sich später ohne Schaden aufheben: Was heute ein Fehler ist, darf morgen gültig werden.

## Graph, Meldungen, GPU, Engine

**Im Graphen.** Der Knoten heißt `*` und hat zwei Eingänge, für Zahlen, Vektoren und eigene Typen derselbe. Welche Rechnung dahintersteht, folgt aus den beiden Kabeln, wie heute bei Zahl und Vektor. Hängt erst eines daran, kann der Editor anbieten, was daneben passt, denn alle Definitionen stehen im Programm. Ein Klick auf den Knoten öffnet unter Karte 2 A den eigenen Graphen dahinter. Vorher weiß der Editor den Typ des Ausgangs nicht; auch das ist bei Vektoren heute so. In vvvv gamma heißt derselbe Gedanke „Adaptive Nodes“. Zum Editor gibt es noch keinen entschiedenen Text; das hier ist, was die Antwort ihm erlaubt, kein Satz.

**Meldungen.** Heute sagt der Prüfer zu `(+ m m)` nur, `m` sei ein `M`, und erwartet sei „?“. Das hilft niemandem. Der Bau macht daraus: „`*` mit `Vektor` und `Matrix` gibt es nicht; dieses Programm hat `*` für `Matrix` und `Vektor`“, und wenn es keines hat, den Vorschlag `(defop * [(a Vektor) (b Matrix)] -> … …)`. Der Code bleibt `E-TYP-09`. Auch unter Karte 1 A lohnt sich die bessere Meldung, dann mit dem Rat, einen Operator mit Namen zu schreiben.

**Typen, die noch niemand kennt.** In `(fn [v] (* m v))` ist der Typ von `v` offen, bis jemand den `fn` aufruft. Der Prüfer wartet dann, wie heute neben einem Vektor ([[LIB-34]]). Mit einem `Vektor` (1, 4) und der Matrix (2 0; 0 1) ergibt der Aufruf (2, 4). In manchen Sprachen macht das Zusammenspiel von überladenen Zeichen und Zahlen ohne Typ das Prüfen sehr langsam, in Swift vor allem. Hier droht das nicht: Der Prüfer probiert nichts durch, er wartet, bis beide Typen bekannt sind, und schlägt einmal nach.

**GPU.** Ein eigenes Rechenzeichen läuft im Shader, wo jeder eigene Operator läuft, mit denselben Grenzen ([[GPU-25]]): keine Listen, keine Rekursion. Ein `generate` von 2 × 2 Texeln, das an jedem Texel aus seinem Ort `p.uv` eine komplexe Zahl `c` macht und den Realteil von `(+ (* c c) c)` gibt, ergibt im Versuch 0.25, 1.25, −0.25 und 0.75, und so kommt es auch von Hand heraus. WGSL kann eigene Rechenzeichen nicht: Dort sind nur die eingebauten überladen, und zwei Funktionen dürfen nicht gleich heißen. Die Engine schreibt deshalb je Definition eine Funktion mit eigenem Namen und setzt ihren Aufruf ein. Eine Matrix aus Listen, wie im Kalman-Filter, geht im Shader nicht, eine aus festen Feldern schon.

**Bilder aus eigenen Typen.** Ein Raster aus komplexen Zahlen mal ein anderes rechnet an jedem Texel das eigene `*` (N11). Feld für Feld, wie [[RASTER-08]] es für jede Rechnung sagt, wäre es falsch; der Konflikt steht unter „Wurzeln und Konflikte“.

**Engine.** Welche Definition gilt, steht nach dem Prüfen fest. Beim Laufen wird nichts gesucht; ein eigenes Rechenzeichen kostet so viel wie derselbe Operator mit einem Namen. In `engine/` gibt es dafür heute nichts zu ändern: Sie liest Programme bisher nur.

**Was der Bau kostet.** Unter Karte 2 A eine weitere Quelle für die Tabelle, die es für Vektoren und Zeiten schon gibt (`TYPE_PAIRS` und `PAIRS` in [[73-library]]), eine Weiche in [[52-defop]] und in [[70-modules]] und die Regeln zu den neuen Sätzen. Unter Karte 2 B dieselbe Tabelle und eine neue Form von `instance` in [[59-interfaces]]; die Module bleiben, wie sie sind. P11 ist ein Befund statt eines Halts.

## Wurzeln und Konflikte

**Die Wurzel** ist Karte 1: Unter A entfallen Karte 2 und alle Punkte außer P10 und P11.

**W1 Ein Name, eine Signatur (Konflikt).** [[DEFOP-28]] sagt: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ [[DEFOP-27]] sagt: „Es gibt keine Überladung nach der Anzahl der Argumente.“ Eigene Rechenzeichen sind nach Typ überladen und das `-` auch nach der Zahl der Argumente. Für die Typen der Bibliothek ist beides schon so ([[LIB-33]], [[TIME-05]], [[LIB-08]]); jetzt käme es für eigene dazu. Unter Karte 2 A ändert N2 den Satz; unter Karte 2 B bleibt [[DEFOP-28]], wie er ist, denn die Zeichen sind dann Methoden von Interfaces, und das `-` gehört zu zweien, `Sub` und `Neg`.

**W2 Ein eigenes Rechenzeichen ist kein Name (Konflikt, nur unter Karte 2 A).** N3 nimmt es von diesen entschiedenen Regeln aus. Ihr Wortlaut bleibt, aber sie gelten für weniger:

| Regel | was sie für einen Namen sagt | was für ein eigenes Rechenzeichen gilt |
| --- | --- | --- |
| [[DEFOP-08]] | verdeckt Eingebautes | verdeckt nichts; `(+ 1 2)` bleibt 3 |
| [[DEFOP-11]] | zwei `defop` mit demselben Namen sind `E-NAME-02` | nur bei denselben Typen (N4) |
| [[DEFOP-12]] | beginnt mit einem Kleinbuchstaben, sonst `E-NAME-04` | darf `+`, `-`, `*`, `/` heißen (N1). Ohne eigenen Typ gilt die Regel weiter, auch für ihr Beispiel `(defop + [(a Int) (b Int)] -> Int a)` |
| [[MOD-01]] | gilt in seinem Modul und wohin `use` es bringt | gilt in jedem Modul (N6) |
| [[MOD-03]] | `E-NAME-02` nur in einem Modul | auch in zweien (N4) |
| [[MOD-07]], [[MOD-11]], [[MOD-12]] | `use` bringt es, es verdeckt die Bibliothek, zweimal gebracht ist es `E-NAME-06` | `use` bringt es nicht |
| [[MOD-10]] | verdeckt, was `use` bringt | es gibt nichts zu verdecken |
| [[MOD-27]] | darf hinter `:private` stehen | `E-MODUL-02` |
| [[IFACE-13]] | ein `defop` und eine Methode gleichen Namens sind `E-NAME-02` | kommt nicht vor (N9) |

**W3 Der Name einer Methode (Konflikt).** Nach [[IFACE-10]] gilt für eine Methode, was für ein `defop` gilt. Darf ein `defop` nun `*` heißen, ließe sich daraus lesen, dass auch eine Methode es darf, etwa in `(definterface Move [t] (* [(m Motor) (x t)] -> t))`. Das ist nicht gemeint, denn dann gäbe es zwei Wege zu demselben Zeichen. N9 sagt es ausdrücklich; heute ist es schon `E-NAME-04`.

**W4 Raster aus Records (Konflikt).** [[RASTER-08]] sagt: „Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld.“ Das `*` für komplexe Zahlen rechnet nicht Feld für Feld. Zwei andere Regeln geben das richtige Ergebnis: Ein Operator über Texeln „bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle“ ([[RASTER-30]]), und ein eigener Operator ist so einer, wenn seine Typen in einen Texel passen ([[RASTER-31]]). Das offene Paket Rechnen mit Bildern (Pull Request 365) liest „jede Rechnung“ ebenso: Ein Raster aus Records rechnet, was der Record rechnet. N11 legt es für die Rechenzeichen fest. Ohne eigenes `*` bleibt es dort `E-TYP-09`. Bis die Raster aus Records gebaut sind, hält das Modell an.

**Nicht berührt** ist Pull Request 348 (Gemälde und Animation). Er nennt als Grund für `compose` statt `*`, dass Fuga nicht überlädt. Unter der Empfehlung stimmt dieser Grund für eigene Typen nicht mehr; `Pose` ist aber ein Typ der Bibliothek, und die Karten dazu sind beantwortet. Es bleibt dort bei `compose`.

## Folgerungen

- **Z1 `korpus/22-pga`** bekommt in jedem Fall einen Befund an Zeile 18. Unter der Empfehlung entfällt die Zeile, und die erzeugte Datei definiert `*` und `+` mit `defop`. Der Korpus bleibt, wie er ist; was der Prüfer dort meldet, steht in den Erwartungen des Treibers.
- **Z2 Rekursion.** `(defop + [(a Bruch) (b Bruch)] -> Bruch (+ a b))` ruft sich selbst auf und läuft bis zur Grenze der Tiefe ([[PURE-29]]), wie jeder Operator, der das tut.
- **Z3 Zustand außen.** `(+ (prev weg (Meter :wert 0.0)) (Meter :wert 0.5))` zählt 0.5, 1.0, 1.5 Meter in drei Ticks: `prev` steht beim Aufrufer, nicht im Zeichen.
- **Z4 Enums** gehen wie Records: Mit `(defenum Drehung (Keine) (Um Float))` und einem eigenen `+` ist `(+ (Um 0.25) (Um 0.5))` `(Um 0.75)`.
- **Z5 `|>`** setzt wie immer das erste Argument ein ([[DEFOP-29]]): `(|> meter (* 2))` ist `(* meter 2)`.
- **Z6 `:private`** kann ein Rechenzeichen nicht nennen, denn es ist kein Name (N3); `(module m :private [*])` bleibt `E-MODUL-02`, auch wenn `m` ein `*` festlegt.

## Wortlaut der neuen Sätze

Unter den Empfehlungen, Karte 1 C und Karte 2 A. „Eigener Typ“ heißt hier: ein Record oder ein Enum, das das Programm definiert, in welchem Modul auch immer. „Eigenes Rechenzeichen“ heißt: ein `defop`, der nach N1 so heißt; er legt sein Zeichen für die Typen seiner Parameter fest, in ihrer Reihenfolge.

- **N1** Ein `defop` darf `+`, `-`, `*` oder `/` heißen, wenn er genau zwei Parameter hat, `-` auch mit genau einem, wenn sie alle positionell sind, keiner eine Typvariable im Typ hat und mindestens einer einen eigenen Typ.
- **N2** (statt [[DEFOP-28]]; [[DEFOP-27]] bekommt die Ausnahme für `-`) Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces und über die Rechenzeichen `+`, `-`, `*` und `/`.
- **N3** Ein eigenes Rechenzeichen ist kein Name: Was eine Regel über den Namen eines `defop` sagt, gilt für es nicht.
- **N4** Legen zwei `defop` dasselbe Rechenzeichen für dieselben Typen fest, meldet der Prüfer `E-NAME-02` an der zweiten Definition, und stehen sie in verschiedenen Modulen, an beiden.
- **N5** Neben einem Wert von einem eigenen Typ wird an einem Rechenzeichen ein `Float` erwartet, wenn das Zeichen für ihn an dieser Stelle mit `Float` festgelegt ist und nicht mit `Int`.
- **N6** Ein eigenes Rechenzeichen gilt in jedem Modul des Programms, auch in einem, das sein Modul nicht benutzt.
- **N7** Ein eigenes Rechenzeichen ist umgebungsfrei: Liest es etwas, auch über einen Aufruf, oder hat es Zustand oder eine Wirkung, ist das `E-FREI-01`.
- **N8** Ein Rechenzeichen zwischen zwei Werten, von denen mindestens einer einen eigenen Typ hat, und ein `-` vor einem solchen Wert ist der Aufruf des `defop`, der es für ihre Typen festlegt; gibt es keinen, ist es `E-TYP-09`.
- **N9** Eine Methode eines eigenen Interfaces heißt nicht `+`, `-`, `*` oder `/`; sonst meldet der Prüfer `E-NAME-04`.
- **N10** (statt [[IFACE-04]], beantwortet [[NR-41]]) Ein eigenes Interface hat genau einen Typparameter; jede andere Zahl ist `E-FORM-03` an der Definition.
- **N11** Über Rastern aus eigenen Typen rechnet ein eigenes Rechenzeichen Texel für Texel, nicht Feld für Feld.

Aus N3 folgt: `use` bringt ein eigenes Rechenzeichen nicht, `:private` nennt es nicht, und es verdeckt weder das eingebaute noch ein anderes.

Unter Karte 1 B zusätzlich:

- **N1b** Ein eigenes Rechenzeichen mit zwei Parametern ergibt den eigenen Typ, den einer von ihnen hat, und der andere hat denselben Typ oder ist `Int` oder `Float`; sonst ist sein Name `E-NAME-04`.

Unter Karte 2 B statt N1 bis N4, N6 und N7. In N8 steht dann „der Instanz, die“ statt „des `defop`, der“. Dass eine Instanz überall gilt, einmal je Typ, und nichts liest, sagen [[MOD-49]], [[IFACE-05]], [[MOD-50]] und [[PURE-22]] schon.

- **I1** Die Bibliothek hat die Interfaces `Add`, `Sub`, `Mul` und `Div` mit den Methoden `+`, `-`, `*` und `/` über zwei Typen und ein Ergebnis und `Neg` mit der Methode `-` über einen Typ und ein Ergebnis.
- **I2** Eine Instanz von `Add`, `Sub`, `Mul` oder `Div` nennt ihre Typen als `[A B -> C]`, eine von `Neg` als `[A -> C]`.
- **I3** Mindestens einer der Typen vor dem Pfeil ist ein eigener Typ; sonst ist die Instanz `E-TYP-14`.
- **I4** Zwei Instanzen eines dieser Interfaces mit denselben Typen vor dem Pfeil sind `E-TYP-14`, auch wenn der Typ dahinter ein anderer ist.

## Die Sätze an Beispielen

Gerechnet mit dem Versuch, außer wo „von Hand“ steht. `Meter`, `Bruch`, `Matrix` und `Vektor` sind Records.

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N1, N8 | `(defop * [(a Meter) (b Meter)] -> Quadratmeter …)`, 3 mal 4 | `(Quadratmeter :wert 12.0)` |
| N1, N8 | `(defop * [(d Dreh) (v Vec2)] -> Vec2 …)`, eine Vierteldrehung mal (1, 0) | `(0.0 1.0)` |
| N1, N8 | `(defop - [(a Meter)] -> Meter …)`, `(- (Meter :wert 2.0))` | `(Meter :wert -2.0)` |
| N1 | `(defop * [(a Vec2) (b Vec2)] -> Float …)`: kein eigener Typ | `E-NAME-04`, von Hand |
| N1 | `(defop + [(a Meter) (b Meter) (c Meter)] -> Meter …)`: drei Parameter | `E-NAME-04`, von Hand |
| N1 | `(defop * [(k t) (m Meter)] -> Meter m)`: eine Typvariable | `E-NAME-04`, von Hand |
| N1 | `(defop - [:a (a Meter)] -> Meter …)`: benannt | `E-NAME-04`, von Hand |
| N2 | `plus` für zwei `Meter` und `plus` für zwei `Bruch` | `E-NAME-02` wie heute: Ein Name hat eine Signatur |
| N2, N4 | `+` für zwei `Meter` und `+` für zwei `Bruch` | beide gelten, von Hand |
| N3 | `+` für zwei `Meter`, daneben `(+ 1 2)` | 3 |
| N3 | `geo` legt `+` für `Meter` fest, `farbe` für `Lack`; `(use geo farbe)` und `(+ 1 2)` | 3, von Hand; als Name wäre es `E-NAME-06` |
| N4 | `+` für zwei `Meter`, zweimal in einem Modul | `E-NAME-02` an der zweiten, von Hand |
| N4 | `geo` definiert `Meter`; `a` und `b` benutzen `geo` und legen beide `+` für zwei `Meter` fest | `E-NAME-02` an beiden, von Hand |
| N5 | die Tabellen in P2 | dort |
| N6 | `geo` definiert `Meter`, `strecken` benutzt `geo` und legt `+` fest, `main` benutzt nur `geo` und rechnet 1 Meter plus 2 Meter | 3 Meter, von Hand |
| N11 | ein Raster aus `Complex` mit dem Wert i an jedem Texel, mal sich selbst | −1 an jedem Texel, von Hand; Feld für Feld wäre es i |
| N7 | `(defop + [(a Meter) (b Meter)] -> Meter (let [n (prev n 0)] a))` | `E-FREI-01` in der Zeile des `prev`, von Hand |
| N8 | `(* v m)`, wo es nur `Matrix * Vektor` gibt | `E-TYP-09` |
| N8 | nur `(defop - [(a Meter) (b Meter)] …)`, `(- (Meter :wert 2.0))` | `E-TYP-09` |
| N8 | `(let [f (fn [x] (+ x x))] (f (Meter :wert 2.0)))` | `(Meter :wert 4.0)` |
| N8 | `(+ (Meter :wert 2.0))` mit einem Argument | `E-AUFRUF-01` wie heute ([[LIB-03]]) |
| N9 | `(definterface Move [t] (* [(m Motor) (x t)] -> t))` | `E-NAME-04` wie heute |
| N10 | `(definterface Trifft [a b] …)`, `(definterface Leer [] …)` | `E-FORM-03`, von Hand; heute halten beide an |
| N1b | `Meter * Meter → Quadratmeter`, `Matrix * Vektor → Vektor` | `E-NAME-04`, von Hand |
| N1b | `Matrix * Matrix → Matrix`, `Float * Matrix → Matrix` | gültig, von Hand |
| I1, I2 | `(instance Mul [Matrix Vektor -> Vektor] (* [m v] …))`, `(* m v)` | (4, 4), von Hand |
| I2 | `(instance Mul Matrix (* [a b] …))` | `E-FORM-03`, von Hand |
| I3 | `(instance Mul [Vec2 Vec2 -> Float] …)` | `E-TYP-14`, von Hand |
| I4 | `(instance Mul [Meter Meter -> Quadratmeter] …)` und `(instance Mul [Meter Meter -> Float] …)` | `E-TYP-14` an der zweiten, von Hand |

Mit einem Typ, den die Signatur offen lässt, ändert sich nichts: `(defop doppelt [(x t)] -> t (+ x x))` ist `E-TYP-09` wie heute.

## Nicht in diesem Paket

- **`<`, `sort` und `Ord` für eigene Typen:** das offene Paket Text und Daten, Pull Request 374 (P10).
- **`sum` über `Vec2`** ist heute `E-TYP-09`, obwohl `+` dort geht. Das meldet die Suche nach Lücken als Fehler des Modells.
- **Allgemeine Operatoren über Zahlen,** `(defop doppelt [(x t)] -> t (+ x x))`. Kein Programm braucht sie; der Weg dorthin wäre ein Interface der Bibliothek.
- **Instanzen für Listen,** `(instance Plus (List t) …)`: heute `E-TYP-03`. Wer mit Listen rechnen will, packt sie in einen Record.
- **Fertige Matrizen in der Bibliothek.** Sie lösten den Kalman-Filter, aber weder Brüche noch Motoren noch Meter; eine Matrix 4 × 4 für Posen steht in Pull Request 348 als verworfene Antwort.
- **Einheiten, die sich selbst ausrechnen.** Aus Meter durch Sekunde von selbst eine Geschwindigkeit zu machen, wäre ein eigenes System von Typen.

## Belege

- Stand der Sprache: `python model/spec.py run` an `main` bei bc2cdbd, für jede Zeile der Tabelle unter „Was heute gilt“.
- Programme: `docs/brainstorming/korpus/22-pga.fuga`, `docs/brainstorming/korpus/41-befunde.md` Abschnitt 4, `docs/brainstorming/marionette-ga/41a-marionette-pga.fuga`. Die Probeprogramme 17, 47, 54, 55 und 56 liegen nicht im Repository; ihre Zeilen stehen oben. Ihre heutige Fassung lief mit einer Vorschau offener Pakete, nicht mit `main`.
- WGSL: [die Spezifikation des W3C](https://www.w3.org/TR/WGSL/): Überladen sind dort nur vordefinierte Operatoren und Funktionen, und zwei Deklarationen auf oberster Ebene dürfen nicht gleich heißen.
- Swift: [Exponential time complexity in the Swift type checker](https://www.cocoawithlove.com/blog/2016/07/12/type-checker-issues.html), 2016, über Swift 3; neuere Fassungen habe ich nicht gemessen.
- vvvv gamma: [Language, Adaptive Nodes](https://thegraybook.vvvv.org/reference/language/language.html).

## Nachtrag 1, 22.12.2026, 19:35 UTC: die Antworten auf beide Karten

- **Karte 1:** Johannes hat um 19:29:15 UTC „Ja, jedes Paar mit eigenem Typ“ gewählt. Das ist Antwort C.
- **Karte 2:** Johannes hat um 19:30:31 UTC „Wie einen eigenen Operator“ gewählt. Das ist Antwort A. Die Frage stand mit kürzeren Antworten auf einer Karte im Projektchat; als Preis nannte sie: „Von defop * darf es mehrere geben, von anderen Namen nicht.“

Damit gelten für den Bau die Sätze N1 bis N9 und N11, dazu N10 aus P11. N1b und I1 bis I4 entfallen. Nicht auf den Karten standen P1 bis P11, die Konflikte W1 bis W4 und die Folgerungen Z1 bis Z6, darunter die elf Regeln über Namen in W2. Über sie entscheidet der Merge des Pull Requests, und die Entscheidung nennt sie einzeln. An P6 (`sum` über eigene Typen) und P11 (ein Interface über zwei Typen) bleibt der Zweifel stehen; eine Karte dazu hat Johannes bisher nicht verlangt.

Gebaut wird erst auf sein Wort.

Berichtigung, 22.12.2026, 19:33 UTC: Nachtrag 1 ist um 19:31 UTC entstanden, nicht um 19:35 UTC.
