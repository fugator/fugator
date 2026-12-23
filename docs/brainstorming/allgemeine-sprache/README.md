# Zwanzig kleine Programme für eine allgemeine Sprache

Geschrieben am 22.12.2026 für die Frage, was Fuga als allgemeine Sprache noch fehlt (Issue #385). Zwölf gewöhnliche Programme (`g01` bis `g12`) und acht kleine Installationen (`i01` bis `i08`), alle ohne Malen. Jedes steht so da, wie man es zuerst schreiben würde, auch mit Namen, die es noch nicht gibt. Nichts hier ist entschieden, und kein Name hier ist ein Vorschlag für die Bibliothek.

Das [[PRD]] misst an ihnen ([[ADR-0120]] Satz 5). Gezählt wird so:

- Ein Programm zählt, wenn `python model/spec.py run --ticks 8 DATEI` jeden Tick rechnet, ohne Befund und ohne `not determined`, und dabei gibt, was das Programm tun soll: einen Wert, oder bei einer Installation die Wirkungen an ihren Ausgängen. Braucht es ein Gerät, gehört dazu das Drehbuch, das ihm Eingaben gibt.
- Heißt eine Funktion am Ende anders, wird das Programm angepasst.
- Verbietet eine entschiedene Regel, wie ein Programm hier steht, wird es umgeschrieben, und die Zeile unten nennt die Regel.
- Um einen Teil zu umgehen, der noch fehlt, wird kein Programm umgeschrieben.

Kein `check` rechnet sie nach; sie liegen nicht im Ordner des Korpus. Die Spalte rechts ist der Stand vom 22.12.2026 auf `main` bei `bc2cdbd`: **3 von 20**. Am 23.12.2026 hat das Paket „Dateien, Filme und Uhrzeit“ ([[ADR-0133]]) fünf Programme umgeschrieben, `g09`, `i02`, `i03`, `i04` und `i08`; ihre Zeilen sagen, was das Modell seither sagt, gemessen im Zweig des Pakets, auf dem auch „Text und Daten“, „Operatoren mit Zustand“ und „Geräte und Ausgänge“ liegen; dort rechnen **11 von 20**, und mit `i02` und `i03` wären es 13, stünde die Größe des Ausgangs fest.

| Datei | Was es tut | Was das Modell sagt |
| --- | --- | --- |
| `g01-fizzbuzz` | FizzBuzz mit Zahlen als Text | hält: `str` |
| `g02-primzahlen` | die ersten zehn Primzahlen | rechnet |
| `g03-woerter` | die häufigsten Wörter eines Textes | hält: `split`, `group-by`, `entries`, `pair`, `sort-by` |
| `g04-rechner` | ein Rechenbaum, rekursiv ausgewertet | `E-TYP-15`: Ein Enum enthält sich nur über eine Liste; muss umgeschrieben werden |
| `g05-life` | das Spiel des Lebens auf 5 × 5 Feldern | hält: `at`, `at!` |
| `g06-konto` | eine kleine Buchhaltung, Befehle gefaltet | rechnet |
| `g07-labyrinth` | der kürzeste Weg in einem Graphen | rechnet |
| `g08-statistik` | Mittel, Streuung, Median | hält: `sort-by`, `at` |
| `g09-csv` | eine CSV-Datei lesen | rechnet, als `File` mit einem Record je Zeile ([[FILE-51]]) |
| `g10-quicksort` | Quicksort, rekursiv | hält: Die Grenze der Tiefe hat noch keine Zahl |
| `g11-dreigewinnt` | der Gewinner bei Drei gewinnt | hält: `at` |
| `g12-snake` | Snake mit Tasten | `E-MUSTER-01`: Ein Text ist kein Muster; muss umgeschrieben werden. Hält außerdem an der Tastatur |
| `i01-mikro-licht` | ein Mikrofon macht das Licht heller | hält: Mikrofon, DMX, `rms`, `smooth` |
| `i02-diashow` | eine Diashow aus einem Ordner, mit Überblenden | hält nur noch, weil niemand die Größe des Ausgangs nennt (Kasten `output-size` in [[67-rasters]]); mit einer Größe rechnet es |
| `i03-sensor` | kommt jemand näher als 1 m, startet der Film | hält nur noch an der Größe des Ausgangs, wie `i02`. Der Film bekommt eine Zeit ([[FILE-01]]); `:restart` und `film.audio` gibt es nicht |
| `i04-uhr` | eine Infotafel mit Uhrzeit und Terminen aus einer Datei | hält: Schrift. Ein `File` braucht `:else` ([[FILE-42]]), `wall-clock` steht ohne Klammern ([[TIME-22]]) |
| `i05-abstimmung` | eine Abstimmung über eine Webseite, als Balken | hält: Webseite, `at!`, `bars`, `output` |
| `i06-boden` | ein Tracker über OSC, um jede Person wächst ein Kreis | `E-AUFRUF-01`: `vec3` nimmt drei Zahlen, keinen `Vec2` und eine Zahl, und `draw` zeichnet ein Netz, keine Liste mit einer Funktion; muss umgeschrieben werden. Hält außerdem an OSC, `circle`, `output` |
| `i07-sequencer` | eine Tonfolge mit acht Schritten | hält: Tonausgabe, `sin`, `get`, `midi->hz` |
| `i08-exponat` | ein Knopf zählt Besucher und schreibt ein Protokoll | rechnet. Ein `CsvLog` nennt seinen Record ([[FILE-77]]), und der Taster liefert `pressed` ([[DEVICE-27]]) |
