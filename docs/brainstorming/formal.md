# Formalisieren: Zusagen, Gesetze, Annahmen

Status: fünfte Fassung vom 04.12.2026, mit einem Nachtrag vom selben Tag in Abschnitt 15. Entschieden sind der Einstieg (Abschnitt 12) und wo und in welcher Form gebaut wird (Abschnitt 14). Vorgelegt und nicht entschieden sind der Vorschlag im Übrigen (die Punkte in Abschnitt 11, soweit die Abschnitte 12 und 14 sie nicht entscheiden), die Folgerungen aus der Recherche vom 04.12. (Abschnitt 13, KR22 bis KR29) und das Aufsetzen (Abschnitt 15, mit KR30 bis KR33, NR14 und NR15). In die anderen Dateien ist nichts eingetragen.

Anlass (Johannes, 03.12.): "wir sollten unsere Gesetze formalisieren", und: "wir müssen nicht so weit wie lean gehen ... also alles beweisen ... aber wir sollten die low hanging fruits mitnehmen ... und unseren Sprachentworf hinreichend beweisbar machen ... also auf Annahmen aufbauend".

Vorarbeit: eine Machbarkeitsprobe vom 02.12.2026, gebaut außerhalb dieses Ordners (Chat "Formalisieren mit Python"). Ihre Dateien `bericht.md`, `fuga_check.py` und `gegenprobe.py` hat Johannes am 03.12. in diesen Chat gegeben; im Ordner liegen sie noch nicht (wo, ist offen, Abschnitt 11). Nachgerechnet am 03.12. an einer Kopie des Korpus, der seit dem 02.12. unverändert ist: 26 Fehlerfälle, davon 24 genau und 2 mit einem zweiten Fund; 56 Programme ohne Lesefehler, 17 Funde; Reparatur 26 von 26; Umbenennen über 82 Dateien und 278 Bindungen ohne Abweichung. Das sind die Zahlen des Berichts.

Am 03.12. hat dieser Chat die Probe im eigenen Arbeitsbereich auf die Entscheidungen bis zum 03.12. gebracht, neu laufen lassen und bewertet (Fassung 2; Johannes: "bringe es auf den aktuellen Stand der Entscheidungen ... prüfe es wieder ... so erhalten wir eine aktuelle Analyse ... dann bewerte diese kritisch ... durchdenke sie ... spiele sie durch"). Der Bericht dazu (`bericht2.md`) und die Dateien (`fuga_check.py`, `gegenprobe.py`, `mutation.py`, `zeilenprobe.py`, `vorgelegt.py`, 63 neue Fehlerfälle, 16 Gutfälle) sind im Chat übergeben; im Ordner liegen sie nicht. Abschnitt 0a sagt, was daraus für diesen Vorschlag folgt; Abschnitt 9 führt die Befunde beider Berichte.

Kennungen in dieser Datei: ZS (Zusage), AN (Annahme), FR (Frucht), KR (Prüfung), NR (Frage an den Text aus Fassung 2 der Probe). Die einzelnen Buchstaben sind in den anderen Dateien fast alle vergeben (KR9).

## 0 Prüfung der ersten Fassung (03.12.; Johannes: "durchdenke das nochmal gründlich und kritisch ... danach treffen wir eine Entscheidung")

Die Richtung hält: im Kleinen belegen, ausdrücklich unter Annahmen, ohne Lean. In der Ausführung waren zwei Begriffe falsch geschnitten (KR1, KR4), zwei Aussagen zu stark (KR3, KR5), ein Satz ein Zirkel (KR11), und es fehlten fünf Dinge (KR2, KR6 bis KR8, KR10).

- KR1, Begriffsfehler. "Annahme" mischte drei Dinge. Pflichten der Runtime, die selbst entschiedene Gesetze sind (Journal, feste Eingänge im Tick, Umschalten zwischen zwei Ticks, getrennter Fork), gehören ins Modell. Wer sie annimmt, nimmt weg, was zu zeigen ist: etwa ob reicht, was die Regeln ins Journal schreiben. Echte Annahmen betreffen nur, was außerhalb unserer Regeln liegt. Die dritte Sorte war eine statische Regel (nichts Exaktes hängt an der GPU; Fehlerfall F07). Jetzt: Annahmen nur über das Außen; die Gesetze der Laufzeit stehen im Modell; dazu eine einzige Brücke zur Engine, die Konformität (Abschnitt 4).
- KR2, fehlte. Die Liste der Zusagen war ein erster Griff, und es fehlte, woran man eine Zusage erkennt. Jetzt: Eine Zusage ist ein Satz über alle Programme oder alle Läufe, der scheitern kann, obwohl jedes Gesetz für sich richtig umgesetzt ist. Es fehlten unter anderem NE 6.6 Punkt 1 ("Zeit ändert nie, was ein Tick rechnet."), E13 ("Innerhalb der Island ändert die Blockgröße nichts am Ergebnis") und die Zusage aus `kern.md` 7 Nummer 14. Eine Durchsicht aller Dateien steht aus (FR0).
- KR3, zu stark. "In diesen Grenzen ist das ein Beweis" stimmt wörtlich und führt in die Irre. Es bleiben drei Abstände: Modell gegen Prosa, klein gegen alle, Modell gegen Engine. Und "klein" ist wirklich klein: geschätzt sechs bis acht Knoten je Programm; Paare von Fassungen nur als Programm mit einer Mutation.
- KR4, falsch eingeordnet. "Umschreibungen ändern nichts" ist keine Zusage. Eine Umschreibung gilt nach Definition (`kern.md` 1.2). Prüfen lässt sich, ob das, was die Regeln sonst über eine Kurzform sagen, aus ihrer Auflösung folgt. Und "Abzweigung stört nicht" ist in einem Modell aus Funktionen fast leer; das Gewicht liegt bei der Engine.
- KR5, Aufwand geschönt. Der Interpreter ist nicht "mittel". Er umfasst neun Formen mit Kontexten, Aktivierung und fehlenden Werten. Tragbar ist er in fünf Schritten, von denen jeder für sich etwas belegt. Der Planer braucht Zellen und Typen; Typen gibt es bis NH und NM nur vereinfacht.
- KR6, fehlte. Ein Modell altert still, wenn sich ein Gesetz ändert. Jede Funktion des Modells trägt deshalb den Wortlaut, auf den sie sich stützt, und ein Lint prüft, dass er noch so in der Datei steht.
- KR7, fehlte. Die Gegenprobe durch Weglassen: Schaltet man ein Gesetz im Modell ab, muss mindestens eine Zusage scheitern. Das zeigt mechanisch, welche Zusage auf welchem Gesetz ruht, und es zeigt Eigenschaften, die zu schwach geprüft sind.
- KR8, fehlte: die niedrigsten Früchte. Die Zusagen als Prüfliste für jeden neuen Vorschlag, von Hand und ab sofort; und ein Lint über Kennungen, Verweise und zitierten Wortlaut in den Dateien. Beides braucht kein Modell. Der erste Befund damit steht in Abschnitt 10.
- KR9, Kennungen. Z, A, F, P und R waren schon vergeben (NE 6.6 Z8; A1 bis A6 sind Aufgaben in `korpus/aenderungen`; 6.1 F7 und F01 bis F20; P.9). Ein Lint braucht ohnehin Kennungen, die für sich eindeutig sind.
- KR10, Arbeitsteilung. "Modell und Prosa stammen vom selben Autor" stand als Schwäche da, ohne Antwort. Die Probe hat 13 Befunde gebracht, weil jemand baute, der nur die Dateien hatte. Das ist der Hebel: Das Modell baut, wer nur den Text hat. Damit entfällt aus der ersten Fassung "eine Entscheidung ist erst fertig mit Funktion und Fall"; Entscheidungen warten nicht auf das Modell (Abschnitt 7).
- KR11, Zirkel. "Im Modell steht nur, worauf eine Zusage ruht" setzt voraus, was erst das Modell zeigt, und ein Gesetz außerhalb des Modells kann eine Zusage unbemerkt brechen. Jetzt: Der Kern steht ganz im Modell; für jedes Gesetz außerhalb steht ein Satz, warum es keine Zusage treffen kann.
- KR12, bestätigt. Einen Referenz-Interpreter nennen die Entscheidungen schon: E2 ("im Referenz-Interpreter als `fold` definiert"), NE (als Orakel für `generate`, Lifting und Pools), E12. Die Engine braucht ihn ohnehin; hier entsteht er früher und kleiner.
- KR13, aus dem Code der Probe gelesen (03.12.). Erstens: Die Probe führt Buch über jede Antwort, die sie selbst geben musste (ihre Tabellen zur Bibliothek, die Liste ihrer Annahmen). Das gehört für jedes Modell zur Methode (Abschnitt 7). Zweitens: Seit dem 02.12. sind drei Entscheidungen gefallen (NF Schritt 1 bis 3), und an der Probe zeigt nichts das an. Ihr Sonderfall für einen übergebenen Operator vom Typ `Op` gilt weiter, obwohl es den Typ nicht mehr gibt, und für die neuen Fehlerfälle aus NF Schritt 1 und 2 hat sie keine Regeln. Ihre Regeln verweisen mit Abschnitt und Nummer auf `kern.md`, nicht mit Wortlaut. Das ist der Fall, den KR6 meint. Drittens: FR2 ist begonnen, nicht fertig. 26 Regeln haben Fall und Reparatur, 16 haben keinen Fall. Viertens, zum Aufwand: Leser, Auflösung der Namen (auch die Regel für `prev`) und das Finden der Zellen gibt es schon; FR3 und FR4 fangen nicht bei null an.

## 0a Analyse der Probe, Fassung 2 (03.12.): was sie an diesem Vorschlag ändert

Zahlen der Fassung 2: 64 Regeln (Fassung 1: 42), jede mit Kennung, Quelle, Wortlaut, Fall und Reparatur, eine ohne Fall (hängt an Probe R1); 89 Fehlerfälle, davon 87 genau und 2 mit einem zweiten Fund; 16 Gutfälle, die ohne Fund durchgehen müssen und es tun; 56 Programme mit 36 Funden in 23 Dateien; Reparatur 89 von 89; Umbenennen über 161 Dateien und 383 Bindungen ohne Abweichung; 744 eingestreute Verstöße, alle gefunden; Mutationstest 277 von 311 bemerkt; Lint über 81 Belege ohne Befund.

- KR14, bestätigt und beziffert (zu FR2 und zu "wann", Abschnitt 11). Regeln, die am Tag der Entscheidung laufen, zeigen sofort, was sonst liegen bleibt. Seit E15 und N11 (30.11., 01.12.) verlangt jeder Wert-Port einen Startwert; im Korpus hat keiner einen (14 Funde), und `kern.md` 10.4 nennt es nicht. Seit E11 (30.11.) liest ein GPU-Körper eine Liste über `bounded`; `17` tut es direkt. Drei Posten aus 10.4 hat die Probe ohne Hinsehen wiedergefunden. Die Liste in 10.4 ist von Hand geführt und zählt selbst falsch (NR5).
- KR15, zu schwach (Abschnitt 2 Punkt 3 der zweiten Fassung: eine Funktion mit Kennung, ein Fehlerfall, eine Reparatur). Das war für jede Regel erfüllt, und doch fehlte in 9 von 29 Zeilen der Tabellen 9.1 und 9.2 etwas oder war etwas falsch. Es waren halbe Regeln (der Startwert prüfte nur Operatoren mit Zustand, nicht `send`; von "Schrittzahl oder Abbruch" nur die Schrittzahl), eine fehlende Regel (Pool mit einem Record wechselnder Größe) und eine, die zu viel meldete. Gefunden hat das erst das Gegenzählen: je Zeile der Tabelle die naheliegenden Verstöße und daneben, was erlaubt bleibt. Fälle, Reparatur, Einstreuen und Mutationstest waren davor grün. Ein Zweig, der fehlt, hat keine Mutante, und Fälle aus der Hand dessen, der die Regel schrieb, prüfen, was er bedacht hat.
- KR16, zu stark (Abschnitt 1). "Code kann nicht schweigen" stimmt nicht. Code kann keine zwei Lesarten zugleich haben. Schweigen kann er auf zwei Arten: Ein Satzteil ist nicht umgesetzt (KR15), oder die Regel hängt an etwas, das der Code nicht kennt. In den Programmen kennt die Probe an 18 % der Bedingungen und an 22 % der Ergebnisse von Aufrufen keine Art; jede Regel, die an der Art hängt, sagt dort nichts, und man sieht es nicht. Ein Modell braucht deshalb drei Urteile: Fund, kein Fund, nicht beurteilt.
- KR17, fehlte: das Register. Gegenzählen braucht eine Liste, die vor dem Code da ist. Für 9.1 und 9.2 gibt es sie; für die Regeln aus `kern.md` 2 bis 7, aus K1 und aus den Abschluss-Dateien nicht. Der Lint an der Probe (KR6, gebaut) meldet einen geänderten Satz und einen geänderten Absatz; eine neue Regel an anderem Ort sieht er nicht. Das Register der statischen Regeln ist damit die niedrigste Frucht nach FR0.
- KR18, zu grob (KR10, Abschnitt 7). In der zweiten Fassung stand, über einen Text, der schweigt oder zwei Lesarten zulässt, stolpere nur, wer ihn allein hat. Das stimmt so nicht: Beim Nachziehen hier sind 13 neue Fragen an den Text entstanden (NR1 bis NR13). Antworten erzwingt der Code, gleich wer ihn schreibt. Unabhängigkeit schützt etwas anderes: die Fälle und das Lesen. Beim Gegenzählen waren 2 von 67 Proben falsch erwartet, und zehn Mängel lagen in den Funktionen; beides von derselben Hand, aber nicht am selben Ort, deshalb fand das eine das andere. Daraus der schärfere Vorschlag für die Arbeitsteilung: Wer die Funktion schreibt, schreibt nicht ihre Proben (Abschnitt 7).
- KR19, bestätigt. Jede Prüfung fand etwas, das keine andere fand: der Lauf über die Programme zwei falsche Funde (Namen über die Grenzen von Programmen hinweg; `bounded`), Reparatur und Umbenennen je einen Fehler der Probe, das Gegenzählen die zehn Mängel, der Lint eine Regel ohne Wortlaut, der Mutationstest 34 Zweige ohne Fall. Keine ist entbehrlich.
- KR20, Grenze. Die Analyse betrifft nur statische Regeln. Von den Zusagen ZS1 bis ZS18 trifft sie keine; über Bedeutung, Swap und Abläufe sagt sie nichts. Die Probe ist mit 2204 Zeilen an ihrer Grenze: Ohne Typen (NH, NM) und ohne Signaturen der Bibliothek (199 Köpfe im Korpus haben keine) wächst sie nicht sinnvoll weiter.
- KR21, durchgespielt am offenen Vorschlag (NF Abschnitt 6 Punkt 2, die Angabe für eine Arbeits-Island). Als Regeln hingeschrieben: Die vier Fehler und zwei der drei Hinweise sind prüfbar. "Logik für Geräte" ist es nicht, solange nicht dasteht, woran man sie erkennt. Die Beispiele aus Abschnitt 6 gehen durch. Die doppelte Teilung aus Y43 hätte keine statische Regel gefunden.

## 1 Die Wurzel

Fuga wird nicht bewiesen wie in Lean. Belegt wird im Kleinen und ausdrücklich unter Annahmen. Dafür trennen wir, was in den Dateien bisher gemischt steht:

- Ein **Gesetz** ist eine Regel, die wir entscheiden, für die Sprache und für die Laufzeit (E, N, W, K, NE, NF). Es lässt sich nicht beweisen, nur eindeutig, vollständig und widerspruchsfrei machen. Dafür steht es im Modell: Code kann keine zwei Lesarten zugleich haben. Schweigen kann er (KR16); dagegen stehen das Register und das Urteil "nicht beurteilt".
- Eine **Zusage** ist ein Satz über alle Programme oder alle Läufe, der scheitern kann, obwohl jedes Gesetz für sich richtig umgesetzt ist (die Invarianten aus N1; NE 6.6; "zugesagt" in `kern.md` 7). Sie lässt sich belegen oder widerlegen.
- Eine **Annahme** ist ein Satz über das, was außerhalb unserer Regeln liegt: fremder Code, Rechner, GPU, Betriebssystem, wer das Programm schreibt, der Gebrauch. Sie lässt sich nicht aus den Gesetzen zeigen; jemand löst sie ein, und sie wird gemessen.
- Die **Konformität** ist die Brücke zur Engine: Die Engine verhält sich wie das Modell. Sie wird später mit Tests eingelöst.

Geprüft wird ein Zusammenhang: Aus den Gesetzen folgen unter den Annahmen die Zusagen. N1 ist schon so gebaut: "Acht Invarianten, jede als Test" (heute elf), und die Ausnahmen darin sind Annahmen ("Ausgenommen sind Defekte und nativer Code, der sich nicht als deterministisch ausweist.").

## 2 Was "hinreichend" heißt

1. Jede Zusage hat einen Satz über dem Modell, ihre Annahmen und einen Beleg: Grad 2, wo er erreichbar ist, sonst Grad 1 mit einer Begründung in Worten. Was nur die Engine zeigen kann, steht als Konformität.
2. Jede Annahme nennt ihre Art, wer sie einlöst und wie sie geprüft wird.
3. Jede statische Regel steht im Register und hat eine Funktion mit Kennung und Wortlaut; je Satzteil des Wortlauts eine Probe mit Fall und Reparatur, daneben einen Gutfall für das, was erlaubt bleibt (KR15, KR17). Wo die Funktion nicht urteilen kann, sagt sie es (KR16).
4. Der Kern steht ganz im Modell: die neun Formen `fn`, `let`, `if`, `match`, `for-each`, `prev`, `reset-when`, `every-when`, `catch` und die Gesetze der Laufzeit, auf die N1 sich stützt. Operatoren der Bibliothek stehen als Signatur darin, Kurzformen als Umschreibung. Für jedes andere Gesetz steht ein Satz, warum es keine Zusage treffen kann.
5. Jede Funktion des Modells trägt den Wortlaut, auf den sie sich stützt (KR6), und besteht die Gegenprobe durch Weglassen (KR7). Wie fest die Fälle die Funktionen halten, steht als Zahl da (Mutationstest, KR19).

| Grad | Was vorliegt |
| --- | --- |
| 0 | behauptet |
| 1 | Zufall: viele zufällige Programme und Eingaben, kein Gegenbeispiel |
| 2 | erschöpfend im Kleinen: alle Programme bis zu einer kleinen Größe über einer kleinen Grammatik, mit allen kurzen Eingaben; für Fassungen jedes kleine Programm mit jeder einzelnen Mutation. Bis zu dieser Größe gilt der Satz ausnahmslos, darüber ist er nicht gezeigt |
| B | Begründung in Worten, die für alle Programme gilt (zusätzlich zu 1 oder 2) |
| 2s | vorgelegt am 04.12. (KR27): automatisch mit einem Solver, für alle Werte und bei Induktion für alle Längen, innerhalb fester Grenzen der Struktur. Nicht geplant; möglich für einzelne Sätze |
| 3 | Beweis mit einem Beweisassistenten (Lean und ähnliche). Nicht geplant |

Auch mit Grad 2 bleiben drei Abstände. Modell gegen Prosa: Das Modell kann ein Gesetz falsch wiedergeben; dagegen stehen der Wortlaut an jeder Funktion, die Gegenprobe und ein Modell, das baut, wer nur den Text hat. Klein gegen alle: dagegen stehen Zufall über größeren Programmen, die Begründung in Worten und AN8. Modell gegen Engine: dagegen steht die Konformität.

## 3 Annahmen (Entwurf)

| Nr | Art | Annahme | Quelle | Prüfung |
| --- | --- | --- | --- | --- |
| AN1 | fremder Code | Nativer Code hält, was er angibt (rein, deterministisch, Snapshot, klein) | N1 Invarianten 10 und 11; NF Schritt 2: "Für nativen Code gilt, was er angibt; prüfen lässt sich davon nur, was der Compiler sieht." | je Operator: zweimal rechnen, Snapshot und zurück |
| AN2 | Rechner | Dieselbe Rechnung ergibt auf der CPU dasselbe Bit, auf einem Rechner und für `:exact` zwischen Rechnern. Die Engine muss dafür selbst etwas tun (feste Rundung, keine Wege, die am Prozessor hängen, keine Reihenfolge, die an Threads hängt); der Rest ist Annahme über Prozessor und Compiler | N1: "auf der CPU auf das Bit"; ND: "In einer Zelle steht nie ein NaN" | der Korpus auf zwei Rechnern |
| AN3 | GPU | Zwei Läufe desselben Kernels stimmen nur ungefähr überein | N1: "auf der GPU so genau, wie zwei Rechner übereinstimmen" | Messung im Spike |
| AN4 | Betriebssystem, Treiber | Sie geben der Engine Zeit und Threads so, dass Vorrang, Messung und harte Grenze möglich sind; ein Tick lässt sich streichen (ein nativer Aufruf erst, wenn er zurückkommt, NE 6.6 Z8); Speicher lässt sich zählen (E18 Regel 10) | NE 6.6 | eingestreute Störungen |
| AN5 | Defekte | Fehler der Engine, des Treibers, des Rechners sind ausgenommen | N1 Invarianten 10 und 11 | nur Tests |
| AN6 | Autor | Was ein Programm über sich sagt, stimmt, soweit `check` es nicht sehen kann (Grenzen, `:max`, Angaben an Islands) | E10, NE 6.6, NF | `check`, soweit es reicht |
| AN7 | Gebrauch | Annahmen über die Praxis, an denen Zahlen hängen (wie groß eine Show ist, wie lang ein Probelauf sein muss). Noch zu sammeln | verstreut | Erfahrung, Probe |
| AN8 | Methode | Fehler in den Regeln zeigen sich an kleinen Programmen. Darauf ruht Grad 2 | diese Datei | jedes Gegenbeispiel, das anders gefunden wird, auf seine kleinste Größe bringen und mit der Grenze vergleichen |

## 4 Konformität: was die Engine dem Modell schuldet

Keine Annahme der Sprache, sondern die Liste der späteren Tests der Engine, je Teil des Modells: die Schrittfunktion; feste Eingänge im Tick (`kern.md` 1.3: "Im Tick fest ist alles, was Fuga-Code liest"); Zustellung (E13, E15: "Kein Lesen im selben Tick zwischen Islands"); das Journal (NE 8.2 Punkt 2); Umschalten zwischen zwei Ticks (E19 Regel 1); der getrennte Fork (ND: "Wirkungen sind Daten, `Stored` ist eine eigene Kopie (Invariante 4)"); Grenzen für Zeit und Speicher (NE 6.6). Eingelöst wird sie später: gleiche Programme und Journale, gleiche Ergebnisse, mit dem Modell als Orakel; dazu Läufe ohne Echtzeit mit eingestreuten Störungen.

## 5 Zusagen und worauf sie ruhen (Entwurf; die Durchsicht aller Dateien steht aus)

| Nr | Zusage | Quelle | Annahmen | Beleg, geplant | Ziel |
| --- | --- | --- | --- | --- | --- |
| ZS1 | Null-Swap | N1.1 | keine | Planer: gleichbedeutende Fassungen ergeben den leeren Plan; eine reine Wertänderung ändert keine Zelle | 2 |
| ZS2 | Frisch gleich | N1.2 | keine | Interpreter und Planer: Swap ohne Zuordnung gegen Start der neuen Fassung | 2 |
| ZS3 | Wiedergabe gleich | N1.3 | AN1, AN2 | zwei Islands mit Journal: Zu zeigen ist, dass reicht, was die Regeln ins Journal schreiben | 1 und B |
| ZS4 | Abzweigung stört nicht | N1.4 | keine | im Modell fast leer (KR4) | Konformität |
| ZS5 | Alles oder nichts | N1.5 | keine; die Außenwelt ist ausgenommen (E18 Regel 5) | Automat des Swap: kein erreichbarer Zustand mit halbem Swap; eine Ablehnung ändert nichts | 2 |
| ZS6 | Kein stiller Verlust | N1.6 | keine | Planer: Jede Zelle der alten Fassung ist zugeordnet oder steht im Plan | 2 |
| ZS7 | Hin und zurück | N1.7 | keine | Planer: jedes kleine Programm mit jeder Mutation, hin und zurück | 2 |
| ZS8 | Wiederverwendung ändert kein Ergebnis | N1.8 | AN2, AN3 | nichts im Modell | Konformität |
| ZS9 | Hinsehen ändert nichts | N1.9 | AN1 | Interpreter: Bedarf, der nur durch Ansehen entsteht, ändert keinen Wert, keinen Fehler und keine Wirkung des Programms | 2 |
| ZS10 | Noch einmal gleich | N1.10 | AN1, AN2 | Begründung über die neun Formen (kein Eingang außer Zustand, Eingängen, Werten und Fassung); dazu zweimal rechnen, in getrennten Prozessen | 1 und B |
| ZS11 | Gehalten gleich | N1.11 | AN1 | zwei Interpreter: alles neu gegen nur bei Änderung | 2 |
| ZS12 | Unbenutztes ändert nichts | NE 5.2b Regel 8: "Das Verhalten hängt damit nicht davon ab, ob Unbenutztes gerechnet wird." | keine | zwei Auswertungen, faul und eifrig, mit fehlenden Werten | 2 |
| ZS13 | Zeit ändert nie, was ein Tick rechnet | NE 6.6 Punkt 1 | AN1 | folgt mit ZS10; dazu ein Automat: Ausgelassene und verspätete Ticks ändern nur, was als Wert hineinkommt (`now`, `tick-dt`) | 2 und B |
| ZS14 | Die Blockgröße ändert innerhalb der Island nichts | E13 | AN1 | Interpreter im Sample-Takt mit zwei Blockgrößen | später |
| ZS15 | Was nicht klein ist, wird nur bei Änderung neu gerechnet | `kern.md` 7 Nummer 14 | keine | im Interpreter zählen, wie oft ein Ausdruck läuft | 2 |
| ZS16 | Überlast macht nichts kaputt | NE 6.6 | AN4 | Der Satz ist zu schärfen: Was heißt "kaputt"? (kein Event geht verloren, kein Port bleibt ohne Wert, kein Zustand verlässt seinen Typ) | offen |
| ZS17 | Ein Hänger sperrt niemanden aus | NE 6.6 | AN4 | Automat: Nach einem gestrichenen Tick rechnen alle anderen Islands weiter; zu schärfen | offen |
| ZS18 | Voller Speicher beendet nicht den Host | NE 6.6 | AN4 | nichts im Modell | Konformität |

Befund beim Aufstellen:

- Neun Zusagen ruhen auf keiner Annahme (ZS1, ZS2, ZS4 bis ZS7, ZS12, ZS15; ZS11 bis auf nativen Code). Acht davon sind reine Sprache und Laufzeit nach unseren Regeln und lassen sich im Modell belegen; ZS4 gehört der Konformität.
- ZS16 und ZS17 sind als Sätze noch nicht scharf genug, um prüfbar zu sein.
- ZS8 und ZS18 gehören der Engine.

Keine Zusage, aber zu prüfen (KR4): Was die Regeln über eine Kurzform sagen, folgt aus ihrer Auflösung; etwa `kern.md` 7 Nummer 10 über `hold-when` aus `(let [v (if c k (prev v start))] v)`.

Kandidaten, noch nicht als Zusage gefasst: ein Urteil von `check` hängt nicht an den Namen der Bindungen (die Gegenprobe der Probe prüft das schon); parallel gleich nacheinander (aus E15; das Ergebnis hängt nicht an der Verschränkung der Islands); der Regler pumpt nicht (NF Abschnitt 6 Punkt 11, vorgelegt); keine Arbeits-Island steht still, solange das Bild rechnet (NF Abschnitt 6 Punkt 10, vorgelegt).

## 6 Die niedrig hängenden Früchte, in dieser Reihenfolge

| Nr | Was | Bringt | Aufwand |
| --- | --- | --- | --- |
| FR0 | Die Zusagen als Prüfliste für jeden neuen Vorschlag, von Hand und ab sofort; die Tabelle in Abschnitt 5 durch eine Durchsicht der Dateien vervollständigen | wirkt sofort, ohne Code | klein |
| FR1 | Ein Lint über die Dateien: Kennungen eindeutig, jeder Verweis hat ein Ziel, zitierter Wortlaut steht noch so da. Dazu das Register der statischen Regeln (Kennung, Wortlaut, Ort), gegen das gezählt wird (KR17) | der Überblick; findet Regeln, die halb oder gar nicht umgesetzt sind | klein; dass ersetzte Regeln nicht mehr zitiert werden, braucht eine Liste der Ersetzungen. Der Lint über den Wortlaut der Regeln ist an der Probe gebaut |
| FR2 | Der statische Checker der Probe (Fassung 2: 64 Regeln mit Kennung und Wortlaut), die Signaturen der Bibliothek als Datei, die Befunde beider Berichte | die Regeln von `check`; die Liste für das Nachziehen des Korpus aus dem Lauf statt von Hand (KR14) | Fassung 2 vom 03.12.: Fall und Reparatur zu jeder Regel bis auf eine, 16 Gutfälle, gegengezählt für 9.1 und 9.2. Offen: Gegenzählen für den Rest, das dritte Urteil (KR16), Typen und Signaturen (KR20) |
| FR3 | Der Referenz-Interpreter für den Kern auf der CPU, `step(zustand, eingänge) -> (zustand, wirkungen)`, in fünf Schritten: (1) `let`, `prev`, `if`, Zahlen; (2) `every-when`, `reset-when`, `(entered?)`; (3) `for-each` mit `:key`, Listen, Events und `fold`; (4) `catch` und fehlende Werte; (5) zwei Islands, Ports, Journal | ZS2, ZS9 bis ZS13, ZS15; mit Schritt 5 ZS3; die Kurzformen | groß; jeder Schritt belegt für sich etwas |
| FR4 | Der Planer als reine Funktion über zwei Beschreibungen (N2 bis N5); braucht die Zellen aus FR3 und einen vereinfachten Typ | ZS1, ZS6, ZS7 | mittel |
| FR5 | Kleine Automaten, erschöpfend durchsucht, bis alle erreichbaren Zustände besucht sind (KR22): Lebenslauf eines Swap, Zustellung zwischen zwei Islands, Sperren und Entsperren, Lebenslauf einer Meldung | ZS5, ZS13, ZS17, "parallel gleich nacheinander" | klein je Automat |
| FR6 | Arithmetik durch Aufzählen: die Formel des Rasters für alle benutzten Raten, Teiler und Phase, Verzögerungen | Zahlen, die bisher behauptet sind | klein |
| FR7 | Die Gegenprobe durch Weglassen und der Wortlaut an jeder Funktion | welche Zusage auf welchem Gesetz ruht; hält das Modell am Text | klein, sobald FR3 steht |

Später, nicht jetzt: Lastregler und Anteile (nach NK); Abläufe über mehrere Rechner (NL; dafür käme ein eigenes Werkzeug wie Quint oder TLA+ in Frage); die Engine.

Womit: reines Python wie in der Probe. Hypothesis und Z3 sind in den Arbeitsumgebungen dieses Chats nicht installiert; für Grad 2 braucht es sie nicht.

## 7 Arbeitsteilung und Arbeitsweise (Vorschlag)

- Dieser Chat entscheidet die Gesetze und führt diese Datei: Zusagen, Annahmen, Befunde. FR0 und FR1 entstehen hier, dazu das Register und die Proben je Satzteil, aus dem Text geschrieben und nicht aus dem Code (KR17, KR18).
- Die Funktionen des Modells (FR2 bis FR7) baut, wer nur die Dateien hat, lesend und im eigenen Arbeitsbereich, wie bei der Probe. Wer die Funktion schreibt, schreibt nicht ihre Proben (KR18).
- Das Modell führt Buch über jede Antwort, die es selbst geben musste, weil der Text sie nicht gibt. Diese Liste ist der wichtigste Teil seines Berichts (KR13).
- Befunde kommen als Liste hierher und werden in Gruppen entschieden, wie die Befunde aus dem Korpus.
- Entscheidungen warten nicht auf das Modell. Zur Schlussprüfung hat jede Zusage ihren Grad. Vorgelegt am 04.12. (KR25): Eine Gruppe schließt erst, wenn Modell und Proben zu ihren Regeln nachgezogen und gelaufen sind.
- Die Liste für das Nachziehen des Korpus (`kern.md` 10.4) kommt, soweit es statische Regeln sind, aus dem Lauf und nicht aus der Hand (KR14).
- Ist das Design durch, zieht das Modell in den Ordner und später ins Repo, als Orakel für die Engine.
- Ab sofort, von Hand: Jeder Vorschlag nennt, welche Zusagen er treffen kann und warum sie halten.

## 8 Was nicht dazugehört

- Ein Beweis für alle Programme mit Werkzeug.
- Was die GPU rechnet, und alles, was an echter Zeit hängt; davon nur die statischen Regeln und, wo nötig, ein Kostenmodell.
- Typen, bis NH und NM durch sind.

Bekannte Grenze: Ein Teil des Modells wird ersetzt, wenn die Engine ihren eigenen Referenz-Interpreter bekommt. Was bleibt, sind die Eigenschaften, die Fälle mit ihren Erwartungen und diese Tabellen.

## 9 Aus der Probe offen (nach den Berichten vom 02.12. und 03.12.2026; geprüft am 03.12. mit Fassung 2)

Im Fehlerkorpus (Kennungen des Berichts):

- Probe P1, F18: ein zweiter Fehler im Fall (die Zelle ist ein Pool von `Boid`, der neue Wert ein Pool von `Boid2`).
- Probe P2, F16: ein zweiter Fehler im Fall (die Schrittzahl ist kein Literal, und `:max` fehlt). Die Meldung rät zu `readback` oder einer festen Zahl; beides braucht dazu `:max`. Auch `n 4` als Bindung ist dem Wortlaut nach "kein Literal".
- Probe P3, W06: Meldung und Programm passen nicht zusammen, die Namen sind vertauscht.
- Probe P4, F01: Der Vorschlag der Meldung stimmt nur für eine der beiden Kanten; an der anderen bleibt E-NAME-01.
- Probe P5, F15, F17, W02, W03, W05: nicht selbsttragend; die Typen der Ports stehen nicht in der Datei.
- Probe P6, F04: benutzt `do`, über das nichts entschieden ist (NI); nach `kern.md` 2 Nr. 12 ginge der Körper des `fn` auch ohne.
- Probe P7, F20: benutzt `:to` am Ausgangsport; was "derselbe Wert-Port" in zwei Islands heißt, steht nirgends.
- Neu als Vorschlag: 63 Fehlerfälle (F21 bis F81, W07, W08) und 16 Gutfälle (G01 bis G16). Von den 15 Zeilen in 9.1 und 9.2, bei denen "fehlt" steht, haben 14 einen Fall; offen bleibt `sample` mit Filter. Die Codes sind Vorschläge.

In `kern.md`:

- Probe R1, 5.2 Nr. 4 gegen 9.2: Ist `:key` an einem CPU-Pool erlaubt?
- Probe R2, 5.3 Nr. 3: Gilt "`:else` ist Pflicht bei `mean`" auch über einem Raster, das nie leer ist? Drei Orte im Korpus schreiben es ohne.
- Probe R3, 6.2 Nr. 4 (E9 Regel 5): Wann stehen zwei verschiedene Ausdrücke für Größen schon beim Übersetzen als ungleich fest? F06 erwartet das.
- Probe R4, 4.1 Nr. 5: Wo liegt die Grenze zwischen E-KAUSAL-01 und E-KAUSAL-02?
- Probe R5, 4.1 Nr. 4 und 5: Jeder Kreis ohne `prev` enthält einen Vorwärtsverweis. Welcher Code gilt?
- Probe R6, 2 Nr. 1: Darf eine Bindung heißen wie das Control oder der Port, den sie liest? `01` tut es bei Ports.

Neu aus Fassung 2 (NR; jede ist ein Ort, an dem der Code eine Antwort brauchte, die der Text nicht gibt):

- NR1, 2 Nr. 4: Darf der Payload eines Enum-Falls ohne Feldnamen stehen? Der Text zeigt `(Erase (id StrokeId))`; `01`, `15` und das Projekt schreiben `(FromPen PenEvent)`.
- NR2, 4.1 Nr. 4 gegen Nr. 5: Ein Kreis darf durch `readback` laufen, Vorwärtsverweise gibt es aber nur in `prev`. Ein Kreis nur durch `readback` lässt sich so im `let` nicht schreiben.
- NR3, K1 Regel 1: Darf das Keyword eines benannten Parameters anders heißen als der Name im Eintrag?
- NR4, 7 Nr. 14 gegen Nr. 15: Ist ein `generate` mit fester Arbeit je Texel klein (Nr. 15: "auf der GPU feste Arbeit je Texel oder je Element"), oder nicht klein, weil es über ein Raster rechnet (Nr. 14)? Daran hängt der Hinweis aus 9.3 ("läuft in jedem Tick wegen eines einzelnen Eingangs").
- NR5, 10.4: "13 fehlende Fälle"; 9.1 und 9.2 zählen 15 Zeilen mit "fehlt".
- NR6, 9.1: "umgebungsfrei, wo der Host außerhalb eines Ticks auswertet": Welche Einträge welcher Deklarationen das sind, steht nirgends.
- NR7, 3 Nr. 8: die Liste der Leseformen (K22, NG). Die Probe nimmt die an, die Korpus und `kern.md` nennen.
- NR8, 2 Nr. 8: Heißt ein Eingang im Kopf einer Island wie der Ausgang seiner Quelle?
- NR9, 7 Nr. 7: Gilt "sonst ist es ein Fehler" auch für Ports von Deklarationen und Geräten? Gälte es, kämen 7 Eingänge im Kopf dazu (`03`, `04`, `16`, `33`, `35`, `36`, Projekt) und bis zu 14 Orte, an denen ein fremder Port gelesen wird.
- NR10, 9.4 und 3 Nr. 8: Ein Operator kann senden, aber "Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar". Worauf sendet er?
- NR11, 4.2 Nr. 1: Darf im Startwert ein `prev` auf einen äußeren Namen stehen, wie im `fn` (3 Nr. 4)? Der Text sagt "ohne eigenen Zustand".
- NR12, E11 und V4: Gibt es die Grenze im Typ noch (`(List Emitter :max 8)` in `17`), oder nur `(bounded liste n)`?
- NR13, 9.2, 9.4 und 6.1 Nr. 3: 9.2 nennt "Listen wechselnder Länge", 9.4 "Listen, Strings und Events", 6.1 "Uniform oder Upload". Die Probe liest es so: Eine Liste von außen geht im GPU-Körper nur über `bounded`; angelegt wird dort keine.

In den Programmen, soweit nicht schon in `kern.md` 10.4:

- Wert-Port ohne Startwert (7 Nummer 7), 14 Funde: `01`, `04`, `15`, `16`, `33`, `34`, `36` (zwei), `38` und fünf im Projekt. Die Programme lesen an 31 Orten mit `(port …)`: 3 Event-Ports, 14 Ports von Islands außerhalb des Programms, 14 Wert-Ports einer Island im Programm; von diesen hat keiner `:init`, weder am Leser noch am Port. Es fehlt an 10 Ausgängen. Dass kein einziger Port im Korpus einen Startwert trägt, ist auch eine Frage an den Entwurf (NG).
- `17` Zeile 57 liest eine Liste direkt in einem GPU-Körper (NR12).
- `26` Zeilen 36 und 37 schreiben `:empty` statt `:else` (N11).
- Der Fund in `08` Zeile 28 (`:run` als `fn` mit Zustand) ist seit NF Schritt 1 in 10.4 vermerkt.

Regeln ohne Fehlerfall: seit Fassung 2 nur noch `:key` am CPU-Pool (hängt an R1). Nicht gebaut, mit Grund: was Typen braucht (Sammlung statt Element, `xfade` ohne `Lerp`, `sample` mit Filter, der Typ der Zweige eines `if`); was Längen braucht (`for-each` ohne `:wrap`); was die Bedeutung einer Deklaration braucht (Logik für Geräte, Cue mit `:fade`, dasselbe Gerät unter zwei Deklarationen); `:gpu` (die Teilmenge für WGSL ist nicht bestimmt); die beiden Hinweise aus NF Schritt 3 (NR4); die Hinweise des Preflight.

Vorbedingung aus der Probe: Viele Regeln hängen an Eigenschaften von Operatoren der Bibliothek (hat Zustand, Texel-Operator, Art des Ergebnisses, Ebene der Slots). Die Probe musste 62 Operatoren annehmen und kannte 193 Köpfe im Korpus nicht (Fassung 2, mit den neuen Fällen: 199). `check` braucht früh eine maschinenlesbare Liste der Signaturen (NM). Bis dahin schweigt jede Regel, die an der Art eines Werts hängt, überall dort, wo ein solcher Kopf im Weg steht (KR16).

## 10 Erster Befund mit der Prüfliste (03.12.)

Gegen ZS3 und ZS10 gelesen: E2 sagt, Ports liefern Events "mit Position in der Tick-Ordnung". E15 erlaubt mehrere Schreiber an einem Event-Port. Was die Tick-Ordnung ist, vor allem für zwei Sender mit derselben Sendezeit, steht in keiner der durchsuchten Dateien (`kern.md`, `korpus/befunde.md`, die Abschluss-Dateien zu ND, NE und NF, `abgleich.md`, dazu v0.2 und Blueprint v4). Das Wort kommt nur in E2 und in `kern.md` 5.1 vor. Ohne die Ordnung ist "Wiedergabe gleich" für ein `fold` über so einen Port nicht gezeigt. Geht an NG.

## 11 Offen dazu

1. ob die Wurzel gilt: Gesetze, Zusagen und Annahmen getrennt, die Konformität als Brücke; belegt wird "aus Gesetzen und Annahmen folgen die Zusagen", höchstens bis Grad 2 mit Begründung;
2. ob "hinreichend" so gefasst ist wie in Abschnitt 2;
3. wer das Modell baut (Vorschlag, geschärft nach KR18: Die Funktionen baut, wer nur die Dateien hat; Register und Proben entstehen hier; die Gegenposition ist: alles hier, mit dem Nachteil aus KR15). Entschieden am 04.12.: alles hier (Abschnitt 14);
4. wann: FR0 und FR1 mit dem Register sofort; FR2 läuft ab jetzt mit jeder Entscheidung mit, die eine statische Regel ändert (KR14), oder erst wieder zur Schlussprüfung; FR3 bis FR7 neben NG bis NI, und die Schlussprüfung verlangt die Grade (die Gegenposition ist: alles erst nach dem Design);
5. das Kleinere: die Kennungen dieser Datei; Sprache des Codes (im Repo gilt Englisch, die Probe ist deutsch); wo die Dateien der Probe liegen (Vorschlag: unter `docs/brainstorming/probe/`, als Unterlage des Entwurfs und auf Deutsch; ins Repo kommt später das echte `check`; bis dahin liegen sie nur im Chat und im Arbeitsbereich dieses Chats, der die Sitzung nicht überdauert); wohin der Befund aus Abschnitt 10 geht (Vorschlag: NG);
6. neu aus der Analyse: wann die 15 neuen Funde im Korpus und NR1 bis NR13 entschieden werden (Vorschlag: die Ports, NR7 bis NR10 und der Befund aus Abschnitt 10 mit NG; NR4 mit dem Abschluss von NF; NR1 bis NR3, NR5, NR6 und NR11 bis NR13 als Nachträge zum Kern beim Abschluss von NF; die Befunde Probe P1 bis P7 und R1 bis R6 ebenso; die Funde gehen in die Liste für das Nachziehen des Korpus).

## 12 Entschieden am 04.12.2026

Johannes, 04.12., auf den Vorschlag, klein anzufangen und nach Ertrag zu entscheiden: "ja .. ich denke das geht in die richtige Richtung ... wir halten unsere Implementierung so klein wie möglich". Davor nannte er als das für ihn Entscheidende, dass sich "beweisen" lasse, "das unsere Zusagen ... also was Fuga uns verspricht auch formal eingehalten wird", und zum Modell: "das wäre dann ja auch ein super orakel für die spätere rust implementierung".

Entschieden ist der Einstieg:

1. ein Automat für die Zustellung zwischen zwei Islands; er klärt dabei die Tick-Ordnung (Abschnitt 10);
2. Schritt 1 des Interpreters (`let`, `prev`, `if`, Zahlen; FR3);
3. danach wird gezählt, was beide gefunden haben. Finden sie nichts, hört der Ausbau auf, und es bleibt der statische Checker.

Dazu als Grundsatz: Das Modell bleibt so klein wie möglich. Was das heißt, ist am selben Tag so vorgelegt und blieb ohne Widerspruch: Es rechnet naiv und langsam, ohne Optimierung; es sagt, was herauskommen muss, nicht wie. Nachgebaut werden der Prüfer, die Bedeutung der Sprache auf der CPU, der Planer für den Swap und die Abläufe der Laufzeit in logischer Zeit. Nicht nachgebaut werden, was der Compiler für die GPU erzeugt, echte Zeit, Treiber, Geräte, Leistung und nativer Code. Ausführbar heißt dabei nicht symbolisch: Das Modell rechnet kleine Programme wirklich aus und probiert Abläufe durch.

Weiter offen: der Wortlaut der Wurzel und von "hinreichend" (Abschnitt 11 Punkte 1 und 2; die Richtung ist bestätigt, der Wortlaut nicht ausdrücklich), wer baut (Punkt 3), aus Punkt 4, ob FR2 mit jeder Entscheidung mitläuft, die Punkte 5 und 6, und KR22 bis KR29.

## 13 Recherche vom 04.12.2026: Ansätze zwischen Testen und Beweis

Auftrag (Johannes): "müssen nicht so weit wie lean gehen ... aber formal "beweisen" ... bzw. hinreichend belegen wäre auch ziemlich spannend ... recherchiere dazu im Internet ganz genau ... was gibt es für ansätze ... wie weit kommt man relativ einfach etc". Die Zahl in eckigen Klammern nennt die Quelle am Ende des Abschnitts. Gelesen sind von den meisten Quellen Zusammenfassung und Auszüge, nicht der ganze Text.

### 13.1 Die Ansätze, vom Billigen zum Teuren

| Ansatz | Was man bekommt | Wer es so macht | Aufwand | Grad hier |
| --- | --- | --- | --- | --- |
| Ausführbare Spezifikation als Orakel | eindeutige Regeln; Testvektoren und Vergleichsläufe für die echte Implementierung | Ethereum: Spezifikation als ausführbares Python, daraus Testvektoren für die Clients [5]. WebAssembly: Jedes neue Merkmal muss im offiziellen Referenz-Interpreter umgesetzt sein, bevor es Standard wird, und die Rust-Engine Wasmtime vergleicht sich beim Fuzzing mit ihm [6][7]. S3: Referenzmodelle, rund 1 % der Größe der Implementierung [1] | klein, solange das Modell naiv bleibt | Voraussetzung für alles Weitere |
| Zufallstests von Eigenschaften (property-based), auch über Folgen von Aktionen | Gegenbeispiele, automatisch verkleinert | Redex [8], S3 [1], Cedar [4]; für Python Hypothesis [20] | klein | 1 |
| Erschöpfend im Kleinen: alle Fälle bis zu einer Größe, bei Automaten alle erreichbaren Zustände | der Satz gilt in den Grenzen ausnahmslos | TLA+ bei AWS [3], Quint [11], Alloy 6 [20]; für Regeln einer Sprache αCheck [19] | klein bis mittel | 2 |
| Symbolisch mit einem Solver, automatisch | alle Werte, bei Induktion alle Längen, innerhalb fester Grenzen der Struktur | Kind 2 für Lustre [12], Kani für Rust [15], Rosette [13], CrossHair für Python [14], der Verifier von Lingua Franca [16] | mittel; jedes Werkzeug mit eigenen Einschränkungen | 2s (KR27) |
| Beweisassistent | der Satz für alle Programme | Cedar in Lean [4], Hazel [23], Vélus [26] | groß | 3 |

Der Name der Gattung ist "lightweight formal methods": kleine, gezielte Modelle, vollautomatische Prüfung, schnelle Rückmeldung [10].

### 13.2 Was die Berichte über Aufwand und Ertrag sagen

- Redex ("Run Your Research"): Neun Arbeiten einer Konferenz wurden als ausführbare Modelle nachgebaut und geprüft; in allen neun fanden sich Fehler. Den Aufwand für ein Modell setzen die Autoren etwa so hoch an wie das Setzen in LaTeX [8].
- S3 ShardStore: 450 Zeilen Referenzmodelle gegen rund 44 000 Zeilen Implementierung, in der Sprache der Implementierung, damit das Team sie selbst pflegt. 16 Fehler blieben vor der Produktion hängen: 10 durch Zufallstests gegen das Modell, 6 durch das Durchsuchen von Verschränkungen. Alle Prüfungen zusammen machen rund 20 % der Größe der Implementierung aus; für volle Verifikation nennt der Bericht das Drei- bis Zehnfache. Der Anfang kostete zwei Fachleute neun Monate und einen dritten drei. Die Autoren sagen selbst, dass bestandene Prüfungen keine Korrektheit beweisen [1].
- AWS mit TLA+ (2015): Modelle fanden Fehler im Entwurf, die nach Angabe der Autoren keine andere ihnen bekannte Technik fand; einzelne brauchten Abläufe von 35 Schritten [3].
- AWS 2025: Mehrere Mittel stehen nebeneinander (Modelle, Zufallstests, deterministische Simulation, Fuzzing, das Prüfen von Logs gegen die Spezifikation). Beweise kosten viel und bleiben deshalb kritischen Grenzen vorbehalten [2].
- Cedar: ein ausführbares Modell in Lean mit Beweisen der wichtigsten Eigenschaften, dazu Millionen zufälliger Vergleiche mit der Rust-Implementierung. Das Beweisen fand 4 Fehler, die Tests 21. Modell und Beweise entstanden in etwa sechs Monaten; veröffentlicht wird nur, wenn Modell, Beweise und Vergleichstests aktuell sind [4].
- WebAssembly: Ein neues Merkmal der Sprache braucht formale Definition, Prosa, Umsetzung im Referenz-Interpreter und Tests. Seit März 2025 entsteht das aus einer einzigen Quelle (SpecTec); das Werkzeug fand dabei zehn Fehler in fünf Vorschlägen [6].
- JavaScript: ESMeta gewinnt aus der Prosa des Standards eine ausführbare Form und prüft damit den Standard selbst [9]. Rust: Das Typ-Team führt mit a-mir-formality ein ausführbares Modell des Typsystems als Schritt zwischen Mathematik und Compiler [21].
- Kleine Fälle: Die Annahme AN8 heißt in der Literatur "small scope hypothesis". Sie ist eine Hypothese mit stützenden Studien, kein Satz: In der bekanntesten fing erschöpfendes Testen im Kleinen die meisten eingebauten Fehler [10].
- Testen vor dem Beweisen ist auch dort üblich, wo am Ende bewiesen wird (QuickChick für Coq): Die meisten Einsichten kommen aus Gegenbeispielen [19].
- Beweise mit KI, soweit 2026 berichtet: KI-Beweiser schließen Beweispflichten in Lean, und der Kern von Lean prüft jedes Ergebnis. Die eigentliche Arbeit bleibt, die richtige Eigenschaft hinzuschreiben. Andere Berichte nennen an echtem Code noch schwache Ergebnisse [18].

### 13.3 Vorarbeiten zu Fragen von Fuga

- Reihenfolge von Events (Tick-Ordnung, Abschnitt 10): Lingua Franca gibt jedem Event eine Marke aus Zeit und Mikroschritt. Die Marken sind total geordnet, und alle Events werden in dieser Ordnung behandelt [16]. Ein Kandidat für NG.
- Lesen zwischen Islands (E15): Das Prinzip heißt Logical Execution Time (Giotto). Eingänge werden am Anfang gelesen, Ausgänge nach einer festen logischen Zeit sichtbar, und auf jeder Verbindung liegt eine Verzögerung; das Ergebnis hängt dann nicht mehr an der Rechenzeit [17]. Der bekannte Preis ist Latenz.
- Verschiedene Raten: Rhine (Haskell) trägt die Takte im Typ und verlangt zwischen verschiedenen Takten ausdrücklich einen Puffer, der umtastet; für feste Raten gibt es eine deterministische Einteilung [22].
- Swap mit Zustand: "The essence of live coding" fasst ein Live-Programm als Zustand plus Schrittfunktion und überträgt den Zustand beim Austausch automatisch nach seiner Struktur: Was passt, bleibt; Neues kommt aus dem Anfangszustand des neuen Programms [22]. Das ist die Aufgabe unseres Planers (N2 bis N5); dort geht es über den Typ des Zustands, bei uns über den Ort der Zelle im Programm.
- Was bei einem Austausch im Lauf "richtig" heißt: Hayden und andere beschreiben es über Eigenschaften, die ein Nutzer sieht, und prüfen sie automatisch an einem Programm, das aus der alten und der neuen Fassung zusammengesetzt ist [24]. Das passt zu "Programm mit einer Mutation" (Grad 2).
- Löcher: Für Hazel ist mit einem Vertauschungssatz gezeigt, dass sich nach dem Füllen eines Lochs weiterrechnen lässt, statt neu zu starten (fill-and-resume); die Metatheorie des Kernkalküls ist mechanisiert [23]. Der Bauart nach ein Satz wie "Frisch gleich".
- Zeit in einer Live-Coding-Sprache: Für Sonic Pi gibt es eine formale Semantik der Zeit (virtuelle gegen echte Zeit), mit Sätzen auf dem Papier und für einen Kern ohne Threads. Der Austausch von Code im Lauf ist dort nicht formalisiert [25]. Die Zusagen zum Swap wären Neuland.
- `prev`, `every-when`, `reset-when`: Die Entsprechungen in Lustre und seinen Nachfolgern (`pre`, Takte mit `when`, `reset`) sind mechanisiert, bis zu einem bewiesenen Compiler [26]. Die Zuordnung der Formen ist von hier, nicht aus der Quelle; der Interpreter lässt sich daran messen.
- Für die Engine später: deterministische Simulation (FoundationDB baute den Simulator vor der Datenbank; bei TigerBeetle läuft der echte Code im Simulator, mit einem Seed wiederholbar) [27]; Traces der Implementierung gegen das Modell prüfen [28]; Kani für einzelne Funktionen in Rust [15]; quint-connect spielt Abläufe aus einem Modell gegen Rust-Code ab [11]; Stateright prüft Automaten, die danach unverändert laufen [20].

### 13.4 Was nicht einfach ist

- Grenzen bleiben Grenzen. Was im Kleinen gilt, ist für große Programme nicht gezeigt [1][10].
- Tiefe. Ein Fehler kann einen langen Ablauf brauchen, auch in einem kleinen Modell [3]. Daraus KR22.
- Pflege. Wo das Vorgehen trägt, ist die Kopplung Pflicht und nicht guter Wille [4][6]. Daraus KR25.
- Solver. Kani rechnet ohne Zusätze nur in Grenzen; CrossHair arbeitet mit Stellvertretern für Werte, und die Täuschung ist nicht vollständig [14][15]. Rosette verlangt, das Modell in Racket zu schreiben [13].
- Beweise. Sechs Monate für Modell und Beweise bei Cedar [4]; AWS behält Beweise wegen ihres Aufwands kritischen Grenzen vor [2].

### 13.5 Folgerungen (vorgelegt, nicht entschieden)

- KR22, zu FR5. Automaten werden durchsucht, bis kein neuer Zustand mehr kommt, nicht nur über kurze Abläufe. Für ein kleines, endliches Modell deckt das Abläufe jeder Länge. Kostet nichts.
- KR23, zum Orakel. Das Modell schreibt Testvektoren als Dateien (Programm und Journal hinein, Werte und Wirkungen je Tick heraus), und die Engine liest sie, wie bei Ethereum [5]. Das ist das gemeinsame Format; ein Aufruf über Sprachgrenzen ist nicht nötig.
- KR24, eine Quelle statt zwei. Bei Ethereum steht das ausführbare Python im Text der Spezifikation, bei WebAssembly entsteht die Prosa aus der formalen Quelle. Für die Spezifikation v0.3 hieße das: Die Regeln des Kerns tragen ihre ausführbare Definition im Text, und das Modell entsteht durch Herausziehen. Dafür spricht, dass Regel und Code nicht auseinanderlaufen (KR13, KR15); dagegen, dass der Text schwerer zu lesen wird. Zu entscheiden, wenn Schritt 1 und 2 des Interpreters stehen.
- KR25, Kopplung. Eine Gruppe schließt erst, wenn Modell und Proben zu ihren Regeln nachgezogen und gelaufen sind. Das nimmt KR10 zum Teil zurück: Entscheidungen warten nicht, der Abschluss einer Gruppe schon.
- KR26, Vorgabe an den Blueprint. Die Engine bekommt von Anfang an einen deterministischen Modus zum Simulieren (ein Thread, simulierte Uhr, eingestreute Störungen) und schreibt Traces im Format des Modells. Nur so wird die Konformität (Abschnitt 4) billig prüfbar; nachträglich ist das teuer.
- KR27, Grad 2s. Wo ein Solver ohne Umbau hilft: die Arithmetik aus FR6 für alle ganzen Zahlen statt für aufgezählte; später Kani an einzelnen Funktionen der Engine. Nicht jetzt.
- KR28, der Weg zu Grad 3 bleibt offen. Zwei oder drei Sätze über den Planer (ZS1, ZS6, ZS7) ließen sich später wie bei Cedar in Lean fassen, mit KI als Hilfe beim Beweisen. Voraussetzung ist ein kleines Modell aus reinen Funktionen mit ausdrücklichem Zustand. Nicht geplant.
- KR29, Stoff für NG und für Abschnitt 5: Marken aus Zeit und Mikroschritt als Kandidat für die Tick-Ordnung; E15 gegen Logical Execution Time lesen; ZS1, ZS2 und ZS7 an den Formulierungen von [23] und [24] schärfen.
- Werkzeuge: weiter reines Python. Hypothesis, Z3 und CrossHair lassen sich in den Arbeitsumgebungen dieses Chats nicht installieren. Quint wäre der erste Kandidat, falls die Automaten von Hand unhandlich werden (Simulator, zwei Model Checker, Anschluss an Rust); eine zweite Sprache hat aber ihren Preis.

### Quellen

1. Bornholt u. a.: [Using Lightweight Formal Methods to Validate a Key-Value Storage Node in Amazon S3](https://jamesbornholt.com/papers/shardstore-sosp21.pdf) (SOSP 2021)
2. Brooker, Desai: [Systems Correctness Practices at AWS](https://queue.acm.org/detail.cfm?id=3712057) (2025)
3. Newcombe u. a.: [How Amazon Web Services Uses Formal Methods](https://cacm.acm.org/magazines/2015/4/184701-how-amazon-web-services-uses-formal-methods/fulltext) (CACM 2015); Tabelle der Funde nach [dieser Zusammenfassung](https://www.slideshare.net/slideshow/use-of-formal-methods-at-amazon-web-services/85308364)
4. Disselkoen u. a.: [How We Built Cedar: A Verification-Guided Approach](https://arxiv.org/abs/2407.01688) (2024); AWS: [Lean Into Verified Software Development](https://aws.amazon.com/blogs/opensource/lean-into-verified-software-development)
5. Ethereum: [Consensus Specifications](https://ethereum.github.io/consensus-specs), [pyspec, README](https://github.com/status-im/eth2.0-specs/blob/master/test_libs/pyspec/README.md), [Execution Layer Specifications](https://github.com/ethereum/execution-specs)
6. WebAssembly: [SpecTec has been adopted](https://webassembly.org/news/2025-03-27-spectec/) (2025); Youn u. a.: [Bringing the WebAssembly Standard up to Speed with SpecTec](https://pldi24.sigplan.org/details/pldi-2024-papers/64/Bringing-the-WebAssembly-Standard-up-to-Speed-with-SpecTec) (PLDI 2024); [Wasm SpecTec: Engineering a Formal Language Standard](https://arxiv.org/abs/2311.07223)
7. Wasmtime: [Oracles für das Fuzzing](https://docs.wasmtime.dev/api/wasmtime_fuzzing/oracles/index.html)
8. Klein u. a.: [Run Your Research: On the Effectiveness of Lightweight Mechanization](https://users.cs.northwestern.edu/~robby/lightweight-metatheory) (POPL 2012)
9. Ryu u. a.: [JavaScript Language Design and Implementation in Tandem](https://plrg.korea.ac.kr/assets/data/publication/cacm24-ryu-esmeta.pdf) (CACM 2024); [ESMeta](https://github.com/es-meta/esmeta)
10. Andoni u. a.: [Evaluating the "Small Scope Hypothesis"](http://users.csc.calpoly.edu/~gfisher/work/specl/documentation/related-work/testing/evaluating_small_scope_hypoth.pdf); Sullivan u. a.: [Software Assurance by Bounded Exhaustive Testing](https://users.ece.utexas.edu/~khurshid/papers/BET-issta04.pdf) (ISSTA 2004); Jackson: [Alloy, Folien 2003](https://people.csail.mit.edu/dnj/talks/zb2003/zb2003.noanim.pdf)
11. [Quint](https://quint-lang.org/docs/what-does-quint-do); [Quint Connect](https://quint-lang.org/posts/quint_connect)
12. [Kind 2](https://kind.cs.uiowa.edu/)
13. [Rosette](https://emina.github.io/rosette)
14. [CrossHair](https://github.com/pschanely/crosshair)
15. [Kani, Handbuch](https://model-checking.github.io/kani/print.html); Delmas u. a.: [Kani: A Model Checker for Rust](https://arxiv.org/abs/2607.01504) (2026)
16. Lingua Franca: [Efficient Coordination for Distributed Discrete-Event Systems](https://arxiv.org/pdf/2410.06454); Lin u. a.: [Towards Building Verifiable CPS using Lingua Franca](https://people.eecs.berkeley.edu/~sseshia/pubs/b2hd-lin-emsoft23.html)
17. Lee, Lohstroh: [Generalizing Logical Execution Time](https://ptolemy.berkeley.edu/~eal/publications/LeeLohstroh_GeneralizingLET.pdf); [Giotto auf PRET](https://www2.eecs.berkeley.edu/Pubs/TechRpts/2009/EECS-2009-86.pdf)
18. Klaus u. a.: [A Rust-to-Lean Verification Pipeline with AI Provers: An Experience Report](https://arxiv.org/html/2605.30106) (2026); Tan: [Automating Formal Verification with Reinforcement Learning and Recursive Inference](https://arxiv.org/pdf/2605.30914) (2026)
19. [QuickChick](https://lemonidas.github.io/pdf/QuickChickCoq.pdf); Hriţcu: [A Coq Framework For Verified Property-Based Testing](https://catalin-hritcu.github.io/talks/QuickChick-Verified-Testing-CoqPL.pdf); Cheney, Momigliano: [αCheck](https://arxiv.org/pdf/1704.00617)
20. [Hypothesis, Stateful tests](https://hypothesis.readthedocs.io/en/latest/stateful.html); [Alloy 6](https://alloytools.org/alloy6.html); [Stateright](https://docs.rs/crate/stateright/latest); dazu, nicht weiter verwendet: [FizzBee](https://fizzbee.io), [K Framework](https://runtimeverification.com/blog/k-framework-an-overview)
21. Rust: [a-mir-formality](https://rust-lang.github.io/a-mir-formality/)
22. Bärenz: [essence-of-live-coding](https://www.github.com/turion/essence-of-live-coding) (REBLS 2020); Bärenz, Perez: [Rhine](https://github.com/turion/rhine) (Haskell Symposium 2018)
23. Omar u. a.: [Live Functional Programming with Typed Holes](https://arxiv.org/abs/1805.00155) (POPL 2019)
24. Hayden u. a.: [Specifying and Verifying the Correctness of Dynamic Software Updates](https://www.cs.umd.edu/~mwh/papers/hayden12dsucorrect.html) (VSTTE 2012)
25. Aaron, Orchard, Blackwell: [Temporal Semantics for a Live Coding Language](https://www.cs.kent.ac.uk/people/staff/dao7/publ/farm14-sonicpi.pdf) (FARM 2014)
26. Bourke, Brun, Pouzet: [Mechanized Semantics and Verified Compilation for a Dataflow Synchronous Language with Reset](https://www.di.ens.fr/~pouzet/bib/popl20.pdf) (POPL 2020)
27. [TigerBeetle, Deterministic Simulation Testing](https://docs.tigerbeetle.com/about/vopr); Zhou u. a.: [FoundationDB](https://cacm.acm.org/?p=227399) (CACM)
28. Cirstea u. a.: [Validating Traces of Distributed Programs Against TLA+ Specifications](https://arxiv.org/abs/2404.16075) (2024)

## 14 Entschieden am 04.12.2026: wo gebaut wird und in welcher Form

Johannes, 04.12., nach der Recherche: "wir bauen hier ... und zwar auf den Platte ... die Etherium Idee gefällt mir ... wir formalisieren die Specs ... und finden logische Fehler so während wir noch an den Specs arbeiten ... so können wir unsere Specs auf vollständigkeit prüfen ... lass mal jetzt genau überlegen wie wir das aufsetzen ... auch ordnerstruktur und ähnliches ... wie wir unsere Regeln fomalisieren ... so das normale Sprache und Code in einem Dokument zusammengefasst werden".

Entschieden ist damit:

1. Gebaut wird in diesem Chat (Abschnitt 11 Punkt 3). Der Nachteil aus KR18 bleibt: Wer die Funktion schreibt, schreibt hier auch ihre Proben. Was dagegen steht, sagt 15.3.
2. Gebaut wird auf der Platte, im Ordner `D:\_KOFA_DEV\fugator`.
3. Sprache und Code stehen in einem Dokument (KR24; Vorbild ist die Spezifikation von Ethereum [5]).
4. Formalisiert wird, während an der Spezifikation gearbeitet wird: um logische Fehler früh zu finden und um die Vollständigkeit zu prüfen. Das bestätigt die Richtung von KR25. Die Regel selbst (eine Gruppe schließt erst, wenn Modell und Proben nachgezogen sind) ist nicht ausdrücklich entschieden.

Nicht entschieden ist, wie es aufgesetzt wird. Der Vorschlag dazu steht in Abschnitt 15.

## 15 Aufsetzen: Vorschlag und Probe (vorgelegt am 04.12.2026, nicht entschieden)

Nachtrag vom 04.12.2026, nachmittags: Johannes will den Aufbau der Docs (Vault in Obsidian, ADRs, PRD) mit diesem Aufsetzen zusammen überlegen, mit einer Datei je Regel und je Entscheidung. Der Vorschlag dazu steht in `aufbau.md`. Er ersetzt 15.1 und 15.2, wenn er angenommen wird; 15.3 bis 15.7 gelten weiter, und die Punkte aus 15.8 stehen dort neu (`aufbau.md`, seit der zweiten Fassung Abschnitt 8 und 9).

Geprobt im Arbeitsbereich dieses Chats. Im Ordner sind dafür nur diese Datei geändert und `aufbau.md` angelegt. Die Probe hat Johannes als Paket bekommen (`aufsetzen-probe.zip`: acht Kapitel, die Vereinbarungen als `README.md`, zwei Werkzeuge, ein Treiber). Ihr Inhalt ist ein Ausschnitt von Schritt 2 des Einstiegs (`let`, `if`, `prev`, ganze Zahlen) und nicht abgenommen.

### 15.1 Ordner

```
fugator/
  spec/                  die Spezifikation: Kapitel mit Prosa, Regeln, Modell und Beispielen
    README.md            die Vereinbarungen
    00-grundlagen.md     Befund, drittes Urteil, Verzeichnisse
    10-lesen.md          Text zu Baum
    20-ausdruck.md       Prüfer und Tick als Gerüst, Zahlen
    30-namen.md          let, Sichtbarkeit, Kreise
    35-if.md
    40-zustand.md        prev
    80-zusagen.md
    90-programm.md       prüfen und laufen lassen
    vorschlag/           Vorschläge, eine Datei je Vorlage; nur auf Wunsch geladen
  tools/
    spec.py              lädt die Kapitel und prüft alles
    mutation.py          ändert das Modell und sieht nach, ob ein Beispiel es bemerkt
  tests/
    klein.py             alle kleinen Programme; später Automaten, Zufall, Korpus
  docs/brainstorming/    wie bisher: Entscheidungen, Gruppen, Korpus
```

Die Nummern der Kapitel sind die Reihenfolge des Lesens und Ladens; sie lassen Platz für Sammlungen, Funktionen, Islands und Zustellung (60), Swap (70). Der Korpus bleibt, wo er ist.

### 15.2 Ein Kapitel

Ein Kapitel ist eine Markdown-Datei mit Prosa, Kästen und Blöcken. Das Werkzeug führt die Kapitel aus, wie sie dastehen: Der Code eines Kapitels wird mit den Zeilennummern der Markdown-Datei übersetzt, sodass eine Fehlermeldung die Zeile im Kapitel nennt. Es wird nichts erzeugt und nichts kopiert; im Ordner entsteht keine Datei, die jemand wieder löschen müsste.

| Kasten | Bedeutung |
| --- | --- |
| `[!regel] THEMA.n` | entschieden. Der Wortlaut steht wörtlich in der genannten Quelle |
| `[!auslegung] THEMA.n` | gilt im Modell, ist nicht entschieden: was der Code festlegen musste und in keiner Entscheidung steht |
| `[!offen] NRn` | eine Frage, die der Text nicht beantwortet; das Modell sagt dort "nicht bestimmt" |
| `[!fehlt] Wort` | ein Teil der Sprache, den das Modell noch nicht enthält; auch dort "nicht bestimmt" |
| `[!zusage] ZSn` | ein Satz über alle Programme oder Abläufe, mit Annahmen und Grad |
| `[!vorschlag]` | vorgelegt; steht nie in einem Kapitel, nur in einer Datei unter `vorschlag/` |

Was auf einen Kasten folgt, gehört ihm: der Code (` ```python `), Python-Sitzungen als Probe (` ```pycon `) und Programme mit ihrer Erwartung in der Kopfzeile (` ```fuga frei`, `befund=E-NAME-02@2`, `wert=1,2,3`, `offen=NR15`). Ein Kapitel nennt unter `needs`, welche früheren es benutzt; eine Form hängt ihre Auswertung und ihre Regeln in Verzeichnisse ein, sodass kein früheres Kapitel sie kennen muss.

### 15.3 Was geprüft wird

Bei jedem Lauf (Sekunden):

1. Jedes Kapitel lädt; jeder Block ist für sich gültiges Python und benutzt nur sechs Module ohne Ein- und Ausgabe, Zeit und Zufall.
2. Jedes Beispiel hält.
3. Jeder Kasten ist vollständig: Wortlaut, Quelle, Code oder ein Verweis, Beispiele; zu einer Meldung ein Beispiel, das sie auslöst, und eines ohne Befund.
4. Der Wortlaut jeder Regel steht wörtlich im genannten Satz von `kern.md` oder, bei anderer Quelle, in den Dateien unter `docs/brainstorming`. Was dort nicht steht, kann nur eine Auslegung sein. So trennt das Werkzeug Entschiedenes von Gesetztem.
5. Jede Zeile des Modells wird von einem Beispiel erreicht.
6. Zu jedem "nicht bestimmt" im Code gibt es einen Kasten.
7. Die Treiber laufen: alle Programme bis zu einer Größe durch Prüfer und Modell; jede Zusage an jedem Fall.

Dazu, langsamer (etwa eine Minute): Die Mutationsprobe ändert am Modell jeweils eine Kleinigkeit und sieht nach, ob ein Beispiel es bemerkt (FR7). Auf Wunsch: welche nummerierten Sätze von `kern.md` schon eine Regel haben; und was ein Vorschlag ändert, als Liste der Beispiele, die kippen.

Gegen KR18 stehen damit vier Dinge: die Mutationsprobe (sie prüft die Beispiele), der Lauf über alle kleinen Programme, der Vergleich mit dem Prüfer der Fassung 2 und dass Johannes die Beispiele liest. Ein zweiter Chat, der nur aus dem Wortlaut Beispiele schreibt, bleibt möglich.

### 15.4 Arbeitsweise

1. Ein entschiedener Satz zieht aus `kern.md` in sein Kapitel: Kasten mit dem Wortlaut, darunter Code und Beispiele.
2. Braucht der Code mehr, als der Satz sagt, entsteht eine Auslegung (das Modell rechnet damit weiter) oder eine offene Frage (das Modell bleibt stehen). Beide zählt jeder Lauf auf, und beide gehen an Johannes.
3. Ein Vorschlag ist eine Datei unter `vorschlag/`. Vor der Entscheidung zeigt der Lauf, welche Beispiele und welche Urteile über kleine Programme er ändert; nach der Entscheidung zieht er in die Kapitel.
4. Entschieden wird weiter in den Gruppen-Dateien und in `kern.md`, solange NF bis NI offen sind; die Kapitel folgen.

### 15.5 Ergebnis der Probe

Umfang: 8 Kapitel mit 1540 Zeilen, darin 484 Zeilen Python und 94 Beispiele (86 Programme, 8 Sitzungen); 16 Regeln, 6 Auslegungen, 1 Zusage, 3 offene Fragen, 6 fehlende Teile. Die Werkzeuge haben 581 und 163 Zeilen, der Treiber 98. Alles läuft mit Python ohne Zusatzpakete; gelaufen unter 3.11, 3.12 und 3.13, die Syntax ist gegen 3.10 geprüft. Auf Johannes' Rechner (3.10.12) ist es noch nicht gelaufen, weil dafür Dateien in den Ordner müssten.

- Gegenprobe des Werkzeugs: 17 absichtliche Mängel (falsche Erwartung, Fehler im Code, Regel ohne Quelle, geänderter Wortlaut, falscher Satz als Quelle, Auslegung als Regel ausgegeben, unerreichte Zeile, verbotener Import und andere), alle gemeldet.
- Mutationsprobe, erster Lauf: 362 Änderungen, 51 unbemerkt, obwohl jedes Beispiel hielt und jede Zeile erreicht war. Davon lagen 6 am Werkzeug selbst, 16 an Orten im Baum, die jede Form von Hand ausrechnete, 5 änderten nur den Text einer Meldung, und 24 zeigten auf fehlende Beispiele, auf einen Parameter und auf ein Merkmal, die niemand benutzte. Nach dem Umbau (jeder Knoten kennt seinen Ort) und mit 35 weiteren Beispielen: 311 Änderungen, 0 unbemerkt.
- Eine der Überlebenden des zweiten Laufs zeigte eine stille Festlegung: "der Kopf eines Aufrufs ist kein Name". Mit Funktionswerten an Namen (`kern.md` 3 Nummer 4) stimmt das nicht; das Modell behandelt den Kopf jetzt wie jeden Namen.
- Alle kleinen Programme: 72 032 verschiedene Programme bis 6 Knoten, je 4 Ticks, in etwa 6 Sekunden. Kein Programm, an dem der Prüfer scheitert, und keines, das er durchlässt und das Modell nicht rechnen kann. 15 700 mit Fehler, 3 036 bestimmt, 53 296 nicht bestimmt (46 413 davon nur, weil ein Name frei ist; 3 819 Signaturen, 2 248 NR15, 816 NR11). ZS10 hält in allen 12 144 Ticks der bestimmten Programme. Sechs absichtlich verdorbene Modelle: vier fand der Treiber, zwei fanden nur die Beispiele. Berichtigt am 04.12.2026: Hier standen 79 024 Programme (16 588 mit Fehler, 3 242 bestimmt, 59 194 nicht bestimmt; 52 102, 3 932, 2 248, 912; 12 968 Ticks). Darin waren 6 992 Programme doppelt gezählt, weil `(prev x e)` auf zwei Wegen entsteht. Kein Urteil war falsch, nur die Zählung (`aufbau.md` Abschnitt 6).
- Vergleich mit dem Prüfer der Fassung 2 auf denselben Programmen, in den neun gemeinsamen Codes: Er fand einen Fehler in einer neuen Regel (eine Zelle, deren Name im Startwert selbst gebunden wird, ist eigener Zustand; das Modell hielt es für NR11) und Unterschiede im Lesen des Texts (15.6).

Folgerungen:

- KR30: Ein Dokument trägt. Prosa, Regel, Code und Beispiel stehen untereinander und laufen, ohne dass etwas erzeugt wird.
- KR31: Entschiedenes und Gesetztes lassen sich mechanisch trennen. In fünf kleinen Kapiteln musste der Code sechsmal etwas festlegen, das in keiner Entscheidung steht.
- KR32: Beispiele, die halten, und erreichte Zeilen sagen wenig (wie KR17). Erst die Mutationsprobe zeigt, welche Festlegung ohne Beleg ist; sie gehört zu jedem Abschluss.
- KR33: Wieder fand jede Prüfung etwas, das keine andere fand (wie KR19): die Beispiele, die Mutationsprobe, der Lauf über alle kleinen Programme, der Vergleich mit der Fassung 2.

### 15.6 Was die Probe am Text gefunden hat (vorläufig)

Gefunden beim Schreiben von fünf Kapiteln; zu prüfen und zu entscheiden, wenn die Kapitel im Ordner stehen.

Fragen an den Text:

- NR14, die Zeichenebene: v0.2 nennt Klammern, Keyword und Kommentar und zeigt Beispiele. Was eine Zahl, ein String und ein Name ist, steht in keiner Datei. Der Korpus schreibt Zahlen in vier Formen (`12`, `0.5`, `-3`, `-0.5`) und hat Blätter, die mit einer Ziffer beginnen und keine Zahl sind: `08:00` und `2026-12-24` (`03`), `00:03:20:00` (`10`, `29`), `2/60` (`11`).
- NR15, Zahlen: Wie breit `Int` ist, welches Format `Float` hat, was bei Überlauf geschieht und was `Int` mit `Float` ergibt, steht nicht in `kern.md`, den Abschlussdateien, `befunde.md`, v0.2 und Blueprint v4. ZS10 sagt für die CPU "auf das Bit" zu; dafür braucht es ein Format. Offen bei NM ist bisher nur das Teilen durch null.
- NR11 (Abschnitt 9) bleibt, wie sie ist. Das Modell bleibt dort stehen; im Lauf über die kleinen Programme trifft das 816 von 72 032 (berichtigt wie in 15.5; vorher 912 von 79 024).

Auslegungen, mit denen das Modell rechnet:

| Kennung | Auslegung | Anlass |
| --- | --- | --- |
| LESEN.1 bis LESEN.3 | Klammern schließen mit ihrer eigenen Art; Kommentar bis zum Zeilenende; was Keyword, String, Zahl, `true` und `false`, Name ist | NR14 |
| FORM.1 | Eine Kernform, die nicht wie in `kern.md` 2 geschrieben ist, ist ein Fehler (neuer Code `E-FORM-03`; für Klammern `E-LESEN-01`) | dort stehen die Schreibweisen, nicht, was bei einem Verstoß geschieht |
| LET.6 | Ein Name ist von seiner Bindung an sichtbar; ein Name, der im selben `let` erst später kommt, verdeckt den äußeren noch nicht | gefolgert aus `kern.md` 4.1 Nummer 4 |
| KREIS.2 | Liegt ein Vorwärtsverweis auf einem Kreis, wird der Kreis gemeldet und nicht der Verweis | steht nur in den Erwartungen von F01 und F02 |

Ein bekannter Mangel des Modells: "`if` hat zwei Zweige gleichen Typs" (K4) prüft es nur zur Hälfte. `(if true 1 false)` hat im Modell den Wert 1, weil es noch keine Typen kennt; ein Beispiel hält das fest, damit es auffällt, sobald Typen dazukommen.

Wo der Prüfer der Fassung 2 und das Modell den Text verschieden lesen:

1. `(prev true 1)`: Ist ein Literal ein "Ausdruck ohne Namen"? Das Modell warnt (W-ZUSTAND-03), die Fassung 2 nicht.
2. `(let [x (let [x (prev x 1)] 1)] 1)`: Ist der Vorwärtsverweis mehrdeutig, wenn auch der äußere Name noch nicht gebunden ist? Das Modell meldet E-NAME-03, die Fassung 2 nichts.
3. `(let [x 1 y (let [x y] 1)] 1)`: Zählt eine Bindung, die niemand braucht, zu einem Kreis? Die Fassung 2 meldet den Kreis, das Modell den Vorwärtsverweis.
4. Ein Name, den kein `let` bindet: Die Fassung 2 urteilt trotzdem, das Modell sagt "nicht bestimmt".

### 15.7 Grenzen

- Das Werkzeug sieht nicht, ob der Code einer Regel ihren Satz trifft. Das zeigen nur die Beispiele, und die muss jemand lesen.
- "Hat eine Regel" heißt in der Zählung über `kern.md` nur, dass eine Regel den Satz nennt. Ein Satz mit drei Nachträgen kann zu einem Drittel gebaut sein (heute nennen die Kapitel 13 von 110 nummerierten Sätzen).
- Die Prüfung des Wortlauts trägt, solange `kern.md` und die Gruppen-Dateien die Quelle sind.
- Ein Vorschlag kann heute nur Regeln, Formen und Zusagen ersetzen, die sich in ein Verzeichnis eintragen, keine Hilfsfunktion.
- Die Mutationsprobe kennt neun Arten von Änderung. Was sie nicht ändert, prüft sie nicht.
- Von den kleinen Programmen sind drei Viertel nicht bestimmt, die meisten wegen freier Namen. Der Lauf sagt also wenig über Programme mit Bibliothek.

### 15.8 Zu entscheiden

1. Was gilt, wenn Satz und Code auseinandergehen. Vorschlag: Entschieden werden der Satz und seine Beispiele; der Code ist die Auslegung, die laufen muss. Widerspricht er dem Satz, wird er berichtigt. Braucht er mehr, als Satz und Beispiele sagen, entsteht eine Auslegung oder eine offene Frage. Vektoren für die Engine (KR23) werden aus einem Kapitel erst gezogen, wenn seine Auslegungen entschieden sind. Gegenposition: Der Code gilt, wie bei Ethereum; dann müsste Johannes Python abnehmen, und eine stille Festlegung im Code wäre Regel.
2. Wo die Spezifikation v0.3 steht. Vorschlag: `spec/` wird die Spezifikation v0.3 und entsteht kapitelweise mit dem Modell, nicht mehr als Claude Doc. Das ändert Schritt 5 des Vorgehens (`abgleich.md` Abschnitt 0) und die Abmachung, dass Spezifikation und Blueprint bis zum ersten Code in Claude Docs leben. Der Blueprint v5 bleibt ein Claude Doc. Gegenposition: `spec/` ist nur das Modell, und v0.3 wird daneben geschrieben; dann stehen dieselben Regeln zweimal.
3. Der Übergang (folgt aus 2): `kern.md` und die Gruppen-Dateien bleiben der Ort der Entscheidungen, bis NF bis NI geschlossen sind; `kern.md` wird abschnittsweise abgelöst, wenn seine Sätze im Kapitel stehen.
4. Ob die Kapitel der Probe als erster Stand von Schritt 2 des Einstiegs in den Ordner kommen. Danach käme Schritt 1, der Automat der Zustellung, als Kapitel 60.

Das Kleinere:

| Punkt | Vorschlag |
| --- | --- |
| Namen | Verzeichnisse englisch (`spec`, `tools`, `tests`), Kapitel deutsch |
| Kennungen | Regeln `THEMA.n`, nie umnummeriert; Fragen weiter `NRn`; Meldungen wie im Fehlerkorpus |
| Sprache | Prosa, Wortlaut und Beispiele deutsch; Code, Namen im Code und Kommentare englisch; das Werkzeug meldet deutsch |
| Python | ab 3.10, nur Standardbibliothek |
| Probe Fassung 2 | bleibt als Vergleich; wo ihre Dateien liegen, bleibt offen (Abschnitt 11 Punkt 5) |
| git | richtet dieser Chat nicht ein; im Ordner kann er git nicht benutzen, solange Löschen nicht erlaubt ist |
