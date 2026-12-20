# Rattle (Anthropic): Abgleich mit Fugator

Stand: 20.12.2026. Grundlage ist ein Klon von `anthropics/rattle` (`--depth 1`, nur gelesen, außerhalb dieses Repositorys), Commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` vom 17.12.2026. Alle Pfade unten sind von der Wurzel des Klons aus geschrieben; dort liegen `rattle/`, `antt/`, `skills/` und `x86-model/` nebeneinander. Johannes hat die Notiz am 20.12.2026 verlangt (Projektchat, „Ja lege den Bericht mal an“). Nichts hier ist eine Entscheidung. Die Abschnitte 2 bis 5 geben wieder, was Johannes in seiner Nachricht vom 20.12.2026, 09:47 UTC, im Projekt-Thread „Ideen aus Rattle für Fugator prüfen“ abwog, nach Issue #286; sie sind seine Einschätzung, nicht sein Beschluss, und die Ausführung ist die des Autors. Wo eine Aussage allein vom Autor stammt, steht **[U]**.

**Legende zur Belastbarkeit**

- **[V-Code]**: im Klon nachgelesen, Pfad angegeben.
- **[V-Doku]**: in README oder Doku des Repositorys nachgelesen.
- **[U]**: unsicher; eigene Ableitung oder nicht in dieser Sitzung geprüft.

Zitate sind kurz und wörtlich; Code ist nicht übernommen. Lizenz des Repositorys: Apache-2.0.

---

## 1. Was Rattle ist und warum wir hinsahen

Rattle ist laut README eine „Rust-like, dependently-typed language“ mit Verifikation bis zu den Bytes der ausgeführten Datei, einem verifizierten Backend und Bazel als Build. Der Stand ist: „Research preview. Not maintained and not accepting contributions.“ **[V-Doku]** Die Verträge (`requires` und `ensures`) stehen in den `.rt`-Dateien, geschrieben in AnTT; die `.antt`-Dateien neben dem Code halten Spezifikationen und Beweise (README, „Overview“; Kopf von `skills/rattle/SKILL.md`). **[V-Doku]**

Wir sahen hin, weil Rattle ein Projekt ist, in dem Agenten Code und Nachweise gegen eine strenge Prüfung schreiben, wie bei uns; der Ordner `skills/rattle/` ist dafür geschrieben. Beweise, AnTT und abhängige Typen sind nach Johannes' Einschätzung für Fugator kein Vorbild (Abschnitt 4). Übrig bleiben Arbeitsweisen.

## 2. Jetzt aufgegriffen (Einschätzung von Johannes, 20.12.2026; nichts entschieden)

### a) Der Saum an einer Schwelle

- Im Raytracer-Beispiel gibt es `Passes` und `Touches`. `Touches` darf früher anhalten, nämlich in einer Haut der Dicke ε; der Kommentar sagt: „Slack: it may stop early, in a skin ε thick, since rounding can't tell a graze from a miss.“ `rattle/examples/ray_tracer/optics/specs/Solids.antt`, Zeilen 39 bis 46. **[V-Code]**
- `skills/rattle/references/large.md`, Nr. 10: „Let the cases of a branch overlap by a margin, so that either rounding is allowed.“ **[V-Code]**
- Das führte zur Frage NR-100 (#284): Ein Vergleich von Float im GPU-Körper kann nahe der Schwelle kippen, und AN-03 nennt `Bool`: „Schritte mit `Int` und `Bool` weichen nicht ab.“ Die Frage NR-100 (PR 294) fragt, wie dieser Halbsatz zu lesen ist, wenn die `Float`-Argumente eines Vergleichs schon abweichen dürfen; diese Notiz nimmt keine der Lesarten. Die Frage stellt Antworten nebeneinander (darunter einen solchen Saum) und wählt keine.

### b) Die schnelle innere Schleife

- `skills/rattle/SKILL.md`, „The loop“: nach jeder Änderung ein schneller Lauf mit `bazel run //PACKAGE:NAME.dev`, „adding `-- --only PREFIX` for some functions“, also optional für einzelne Funktionen; „A small crate takes seconds, so run it after each edit.“ Und: „`.dev` gives no verdict“; fertig ist erst der volle Build. **[V-Code]**
- Bei uns kostet `check --no-drivers` etwa 14 s gegen Minuten des vollen `check`; die 14 s (2 Kerne, Python 3.13) stammen aus Johannes' Nachricht vom 20.12.2026, 09:47 UTC, wie ADR-0096 (PR 295) sie zitiert. Daraus entstand der Vorschlag ADR-0096 (#285). Er lässt Regel 16 stehen.

## 3. Vorgemerkt, noch nicht als Issue geschnitten (Johannes' Auswahl, 20.12.2026; die Ausführung ist die des Autors; nichts entschieden)

- **Mutationstests der Engine** (zum Beispiel `cargo-mutants`) als Gegenprobe zum Vergleich mit dem Modell, also die andere Richtung von `model/mutation.py`, sobald Engine-Code auf `main` liegt. Lizenz und Version: MIT, 27.1.0, veröffentlicht am 02.06.2026, nach der API von crates.io, abgefragt am 20.12.2026. **[V-Doku]** Ob und wie ein solches Werkzeug käme, ist nicht entschieden. ADR-0083 Satz 1 handelt von „Ein Programm, das aus diesem Repository gebaut wird“; ADR-0059 sagt unter „Zu Satz 2“: „Keine Crate im Sinn von Satz 2 sind […] ein Werkzeug, das die Prüfung bei GitHub installiert“. Ob ein lokal laufendes Werkzeug unter diese Sätze fällt, sagen sie nicht. **[U]**
- **Variante von Spike S2 (#251):** nach einer Änderung sofort einen allgemeinen, schon gebauten Kernel laufen lassen, während der spezialisierte entsteht. Vorbild: „Monomorphization is optional“ in `rattle/docs/GUIDE.md` („just an optimization“). **[V-Doku]** Ob die Spezifikation dafür einen Satz braucht, ist offen; nach dem Issue gehört „a spec sentence for a two-stage swap“ zu dem, was Johannes nicht aufnahm (Abschnitt 4). Offene Punkte dazu: Ein Spike wird nicht am Modell gemessen (ADR-0084 Satz 2); ADR-0054 Satz 2 verlangt „auf das Bit“ nur auf der CPU, und was „derselbe Wert“ auf der GPU heißt, ist offen (NR-100); die Prüfung von AN-03 lässt „derselbe Kernel auf zwei GPUs“ laufen, ein zweistufiger Swap aber lässt für ein Programm zwei verschiedene Kernel laufen. Diese Notiz schließt daraus nichts. **[U]**
- **Hinweis fürs erste Engine-Issue, ohne Vorgabe:** Indizes, Arenen und Interning statt Zeigerbäumen. In Rattle ist `compiler/engine` ein Abfragesystem, das nur neu rechnet, was sich ändert („This is the red-green algorithm“, `rattle/compiler/engine/src/lib.rt`); `rattle/compiler/engine/src/interner.rt` „Numbers keys in the order that they arrive, so that a recorded read takes four bytes“, mit `IdVec` aus `rattle/compiler/base/src/id.rt`; Arenen liegen unter `rattle/library/arena`. `rattle/compiler/pool` ist dagegen ein Thread-Pool für parallele Schleifen, kein Speicher-Pool. **[V-Code]** Eine Crate, die nicht in diesem Repository liegt, kommt nach ADR-0059 Satz 2 „nur mit einer Entscheidung in die Engine“; ob ein Abfragesystem wie Salsa je kommt, ist offen, und Johannes' Nachricht nennt als Zeitpunkt, wenn eine Messung es verlangt.
- **Tabelle Meldung | Ursache | Abhilfe** für einen Engine-Skill, erst wenn sich Abweichungen beim Bau wiederholen. Vorbild: `skills/rattle/references/errors.md`, Spalten „Seen | Cause | Write“. **[V-Code]** Einen Engine-Skill gibt es noch nicht.

## 4. Nicht aufgenommen, zur Kenntnis (Johannes' Einschätzung, 20.12.2026; nichts entschieden)

- Beweise, AnTT, abhängige Typen, Bazel und ein verifiziertes Backend: ein anderes Ziel als unseres.
- Twins: in Rattle Abbilder von Rattle-Funktionen in AnTT, die ein Vertrag braucht (`rattle/examples/exprc/README.md`, `rattle/examples/exprc/specs/Twins.antt`). **[V-Code]** Dass ADR-0054 strenger sei, weil das Modell jeden Wert beurteilt, ist die Lesart des Autors. **[U]**
- „Islands per Seed“ ist Johannes' Wort aus seiner Nachricht, kein Wort aus Rattle: Die Zeitpläne, die aus einem Seed gezogen werden, gehören AnTT (`antt/docs/parallelism.md`, `antt/crates/antt/tests/walks_oracle.rs`). **[V-Code]** Bei uns läuft `model/drivers/islands.py` alle Verschränkungen innerhalb seines Horizonts durch; bei längeren Horizonten wieder ansehen.
- Ein Satz der Spezifikation zum zweistufigen Swap: nach dem Issue „a spec sentence for a two-stage swap“, unter „Not taken, for the record“. Warum, steht dort nicht; offene Punkte stehen in Abschnitt 3 (S2).

## 5. Ein Satz für die Engine (von Johannes genannt, 20.12.2026; kein Satz der Spezifikation, keine Regel)

`skills/rattle/references/large.md`, Nr. 2: „Run, test and time before proving. … Edits rename goals, so prove once the design holds still.“ **[V-Code]** Rattles Wort ist „proving“, das Beweisen; Fugator beweist nicht (Abschnitt 4). Was an dessen Stelle träte, etwa wann die Engine gegen das Modell verglichen und gemessen wird, ist nicht entschieden.
