# Rattle (Anthropic): was Fugator übernimmt und was nicht

Stand: 20.12.2026. Grundlage ist ein Klon von `anthropics/rattle` (`--depth 1`, nur gelesen, außerhalb dieses Repositorys), Commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` vom 17.12.2026. Pfade unten beginnen, wenn nichts anderes steht, mit `rattle/` im Klon. Johannes hat die Notiz am 20.12.2026 verlangt (Projektchat, „Ja lege den Bericht mal an“). Nichts hier ist eine Entscheidung; was Johannes abgewogen hat, steht als seine Einschätzung vom 20.12.2026, nicht als Beschluss.

**Legende zur Belastbarkeit**

- **[V-Code]**: im Klon nachgelesen, Pfad angegeben.
- **[V-Doku]**: in README oder Doku des Repositorys nachgelesen.
- **[U]**: unsicher; eigene Ableitung oder nicht in dieser Sitzung geprüft.

Zitate sind kurz und wörtlich; Code ist nicht übernommen. Lizenz des Repositorys: Apache-2.0.

---

## 1. Was Rattle ist und warum wir hinsahen

Rattle ist laut README eine „Rust-like, dependently-typed language“ mit Verifikation bis zu den Bytes der ausgeführten Datei, einem verifizierten Backend und Bazel als Build. Der Stand ist: „Research preview. Not maintained and not accepting contributions.“ **[V-Doku]** Die Verträge stehen in AnTT (`.antt`-Dateien neben dem Code). **[V-Code]**

Wir sahen hin, weil Rattle ein Projekt ist, in dem Agenten Code und Nachweise gegen eine strenge Prüfung schreiben, wie bei uns; der Ordner `skills/rattle/` ist dafür geschrieben. Beweise, AnTT und Abhängige Typen sind für Fugator kein Vorbild (Abschnitt 4). Übrig bleiben Arbeitsweisen.

## 2. Jetzt aufgegriffen (Einschätzung von Johannes, 20.12.2026; nichts entschieden)

### a) Der Rand an einer Schwelle

- Im Raytracer-Beispiel gibt es `Passes` und `Touches`. `Touches` darf früher anhalten, nämlich in einer Haut der Dicke ε; der Kommentar sagt: „Slack: it may stop early, in a skin ε thick, since rounding can't tell a graze from a miss.“ `examples/ray_tracer/optics/specs/Solids.antt`, Zeilen 39 bis 46. **[V-Code]**
- `skills/rattle/references/large.md`, Nr. 10: „Let the cases of a branch overlap by a margin, so that either rounding is allowed.“ **[V-Code]**
- Das führte zur Frage NR-100 (#284): Ein Vergleich von Float im GPU-Körper kann nahe der Schwelle kippen, und AN-03 sagt über Bool nichts dazu. Die Frage stellt Antworten nebeneinander (darunter einen solchen Saum) und wählt keine.

### b) Die schnelle innere Schleife

- `skills/rattle/SKILL.md`, „The loop“: nach jeder Änderung ein schneller Lauf, bei dem nur Funktionen mit einem Präfix geprüft werden (`-- --only PREFIX`); „A small crate takes seconds, so run it after each edit.“ Und: „`.dev` gives no verdict“; fertig ist erst der volle Build. **[V-Code]**
- Bei uns kostet `check --no-drivers` etwa 14 s gegen Minuten des vollen `check` (gemessen auf 2 Kernen). Daraus entstand der Vorschlag ADR-0096 (#285). Er lässt Regel 16 stehen.

## 3. Vorgemerkt, noch nicht als Issue geschnitten

- **Mutationstests der Engine** (zum Beispiel `cargo-mutants`) als Gegenprobe zum Vergleich mit dem Modell, also die andere Richtung von `model/mutation.py`, sobald Engine-Code auf `main` liegt. Lizenz und Version (MIT, 27.1.0 auf crates.io) sind aus dem Gedächtnis genannt. **[U]** Ein Vorschlag brauchte die Lizenzliste von ADR-0083 und einen Fehler in `selftest` (Regel 18).
- **Variante von Spike S2 (#251):** nach einer Änderung sofort einen allgemeinen, schon gebauten Kernel laufen lassen, während der spezialisierte entsteht. Vorbild: „Monomorphization is optional“ in `docs/GUIDE.md` („just an optimization“). **[V-Doku]** Die Spezifikation braucht dafür keinen Satz, weil ADR-0054 Werte vergleicht und nicht, wie kompiliert wurde.
- **Hinweis fürs erste Engine-Issue, ohne Vorgabe:** Indizes, Arenen und Interning statt Zeigerbäumen. In Rattle ist `compiler/engine` ein Abfragesystem, das nur neu rechnet, was sich ändert („This is the red-green algorithm“, `src/lib.rt`); `src/interner.rt` „Numbers keys in the order that they arrive, so that a recorded read takes four bytes“, mit `IdVec` aus `compiler/base/src/id.rt`; Arenen liegen unter `library/arena`. `compiler/pool` ist dagegen ein Thread-Pool für parallele Schleifen, kein Speicher-Pool. **[V-Code]** Dafür keine fremde Crate (ADR-0059 Satz 2); ein Abfragesystem wie Salsa erst, wenn eine Messung es verlangt.
- **Tabelle Meldung | Ursache | Abhilfe** für einen Engine-Skill, erst wenn sich Abweichungen beim Bau wiederholen. Vorbild: `skills/rattle/references/errors.md`, Spalten „Seen | Cause | Write“. **[V-Code]** Einen Engine-Skill gibt es noch nicht.

## 4. Nicht übernommen, zur Kenntnis

- Beweise, AnTT, Abhängige Typen, Bazel und ein verifiziertes Backend: ein anderes Ziel als unseres.
- Twins (zwei Implementierungen, die sich prüfen): ADR-0054 ist strenger, weil das Modell jeden Wert beurteilt.
- Islands per Seed: `model/drivers/islands.py` läuft alle Verschränkungen innerhalb seines Horizonts durch; bei längeren Horizonten wieder ansehen.
- Ein Spec-Satz zum zweistufigen Swap: nicht nötig (siehe Abschnitt 3, S2).

## 5. Leitsatz für die Engine

`skills/rattle/references/large.md`, Nr. 2: „Run, test and time before proving. … Edits rename goals, so prove once the design holds still.“ **[V-Code]** Für uns: erst laufen lassen, vergleichen und messen; Härtung erst, wenn der Entwurf stillsteht.
