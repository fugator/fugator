//! Relations between a score and what its rules compare it with: the same edits on a list, a list that is written out, a
//! look at each of its clips, a `Timeline` with the same clips, and itself where the program changes or starts anew
//! (AGENTS.md rule 30). What a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 8;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::of_block(text, TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Both parts of the pair that the program gives are the same in each tick.
fn gives_the_same_twice(text: &str) {
    for tick in ticks(text) {
        let Some(Value::Pair(parts)) = &tick.value else {
            panic!("{text}: {:?}", tick.value);
        };
        assert_eq!(parts[0], parts[1], "{text}");
    }
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn of<'s>(&mut self, of: &[&'s str]) -> &'s str {
        of[usize::try_from(self.below(of.len() as u64)).expect("a small number")]
    }
}

/// So many clips at 97 places, some with an end.
fn many_clips(count: usize) -> String {
    format!(
        "(for-each [i (range {count})]
           (clip i (seconds (float (mod (* i 613) 97)))
             :until (if (= (mod i 3) 0) (None) (Some (seconds (float (+ 1 (mod (* i 211) 113))))))
             :from (seconds (* 0.25 (float (mod i 5))))))"
    )
}

/// So many edits, of which a third puts a clip in, a third takes one away and a third changes one.
fn many_edits(count: usize) -> String {
    format!(
        "(for-each [j (range {count})]
           (let [n (mod (* j 7919) 431)
                 c (clip (* 1000 j) (seconds (float (mod (* j 389) 101))))]
             (if (= (mod j 3) 0) (Insert c) (if (= (mod j 3) 1) (Remove n) (Replace n c)))))"
    )
}

/// SCORE-06, SCORE-08, SCORE-29 to SCORE-34: a score that is edited has the clips that a list has with which the same is
/// done by hand, in the order of their times and of their numbers. That holds for one of few clips as for one of many,
/// also for one that loses all of them and gets new ones.
#[test]
fn an_edited_score_is_an_edited_list() {
    for (clips, edits) in [(0, 40), (1, 40), (127, 9), (128, 9), (129, 9), (400, 300)] {
        let (first, edits) = (many_clips(clips), many_edits(edits));
        gives_the_same_twice(&format!(
            "(defrecord Von (cs (List (Clip Int))) (frei Int))
             (let [first {first}
                   es {edits}
                   numbered (for-each [c first] (with c :nr c.what))
                   by-hand (fold (Von :cs numbered :frei {clips}) es
                     (fn [v e]
                       (match e
                         ((Insert c) (Von :cs (append v.cs [(with c :nr v.frei)]) :frei (+ v.frei 1)))
                         ((Remove n) (with v :cs (filter v.cs (fn [c] (not (= c.nr n))))))
                         ((Replace n new)
                           (with v :cs (for-each [c v.cs] (if (= c.nr n) (with new :nr n) c)))))))
                   sorted (sort-by (sort-by by-hand.cs (fn [c] c.nr)) (fn [c] c.at))]
               (pair (clips (edit (score first) es)) sorted))"
        ));
        // All at once, or one after the other.
        gives_the_same_twice(&format!(
            "(let [s (score {first}) es {edits}]
               (pair (clips (edit s es)) (clips (fold s es (fn [s e] (edit s [e]))))))"
        ));
        // Without any clip it still knows the numbers that it has given.
        gives_the_same_twice(&format!(
            "(let [s (score {first})
                   gone (edit s (for-each [c (clips s)] (Remove c.nr)))
                   new (clip 7 (seconds 2))]
               (pair (clips (edit gone [(Insert new)])) [(with new :nr {clips})]))"
        ));
    }
}

/// SCORE-17 to SCORE-25: what is recorded in one tick after the other is what a list says of it: a clip for each time
/// that the value has changed, which ends where the next one begins. What lies before the place that was written last
/// changes nothing, and neither does the same value again.
#[test]
fn what_is_recorded_is_what_a_list_says() {
    for (values, each) in [(1, 1), (2, 5), (127, 1), (128, 2), (129, 1), (300, 2)] {
        let count = values * each;
        gives_the_same_twice(&format!(
            "(let [log (fold (score Float) (range {count})
                     (fn [s i]
                       (let [k (seconds (float i))
                             s (record s k (floor (/ (float i) {each}.0)))]
                         (record (record s k (floor (/ (float i) {each}.0))) (- k (seconds 0.5)) -1.0))))
                   written (for-each [i (range {values})]
                     (with (clip (float i) (seconds (float (* {each} i)))
                             :until (if (= i {last}) (None) (Some (seconds (float (* {each} (+ i 1)))))))
                       :nr i))]
               (pair (clips log) written))",
            last = values - 1,
        ));
    }
}

/// SCORE-09 to SCORE-13: the clip that holds at a place is the last one of those that a look at each of them finds, and
/// what is played there is what the function gives for it.
#[test]
fn what_holds_is_the_last_that_a_look_at_all_finds() {
    for count in [0, 1, 128, 129, 500] {
        let clips = many_clips(count);
        gives_the_same_twice(&format!(
            "(let [s (score {clips})
                   ks (for-each [i (range 240)] (seconds (- (* 0.5 (float i)) 2.0)))
                   holds (fn [c k] (and (not (< k c.at)) (match c.until ((None) true) ((Some e) (< k e)))))
                   by-hand (for-each [k ks] (last (filter (clips s) (fn [c] (holds c k)))))]
               (pair (for-each [k ks] (score-at s k)) by-hand))"
        ));
        gives_the_same_twice(&format!(
            "(let [s (score {clips})
                   ks (for-each [i (range 240)] (seconds (- (* 0.5 (float i)) 2.0)))]
               (pair
                 (for-each [k ks] (play s k (fn [x t] (+ (float x) (seconds t))) :else -1.0))
                 (for-each [k ks]
                   (match (score-at s k)
                     ((None) -1.0)
                     ((Some c) (+ (float c.what) (seconds (+ (- k c.at) c.from))))))))"
        ));
    }
}

/// SCORE-14, SCORE-15 with LINE-23 to LINE-34: a score plays what a track plays whose clips compute the same, also where
/// they blend into each other.
#[test]
fn a_score_plays_what_a_track_plays() {
    let mut chance = Chance(0x5c02_e5c0_2e5c_02e5);
    for _ in 0..40 {
        let (mut track, mut score, mut at) = (String::new(), String::new(), 0);
        let count = 1 + chance.below(6);
        for number in 1..=count {
            at += 1 + chance.below(3);
            let (mut of_a_track, mut of_a_score) = (String::new(), String::new());
            // In a track an open clip ends where the next one begins (LINE-23).
            let ends = number < count || chance.below(3) > 0;
            if ends {
                let end = at + 1 + chance.below(5);
                of_a_track += &format!(" :until 0:{end:02}");
                of_a_score += &format!(" :until (Some (seconds {end}))");
            }
            for (word, may) in [(":from", true), (":fade-in", true), (":fade-out", ends)] {
                if may && chance.below(2) == 0 {
                    let time = chance.of(&["0.5", "1.0", "1.75", "3.0"]);
                    let of_a_source = match word {
                        ":from" => format!("0:0{time}"),
                        _ => time.to_string(),
                    };
                    of_a_track += &format!(" {word} {of_a_source}");
                    of_a_score += &format!(" {word} (seconds {time})");
                }
            }
            track += &format!(
                " (Clip (fn [t] (+ {number}.0 (* 0.1 (seconds t)))) 0:{at:02}{of_a_track})"
            );
            score += &format!(" (clip {number}.0 (seconds {at}){of_a_score})");
        }
        gives_the_same_twice(&format!(
            "(Timeline stueck (Track licht{track}))
             (let [s (score [{score}])
                   ks (for-each [i (range 130)] (seconds (* 0.2 (float i))))
                   f (fn [x t] (+ x (* 0.1 (seconds t))))]
               (pair
                 (for-each [k ks] (track stueck.licht k :else -1.0))
                 (for-each [k ks] (play s k f :else -1.0))))"
        ));
    }
}

/// SCORE-01, STATE-04: a score in a cell goes on where the program changes beside it, whatever its clips hold.
#[test]
fn a_score_goes_on_when_the_program_changes() {
    for (types, value) in [
        ("", "n"),
        ("", "[(float n) 0.5]"),
        (
            "(defenum Look (Ruhe) (Welle (tempo Float)))",
            "(if (= (mod n 3) 0) (Ruhe) (Welle (float n)))",
        ),
        (
            "(defrecord Lampe (hell Float) (name String))\n(derive Eq Lampe)",
            "(Lampe :hell (float n) :name (str n))",
        ),
    ] {
        let program = |beside: &str| {
            format!(
                "{types}
(let [n (+ (prev n 0) 1)
      log (record (prev log (score [(clip {value} (seconds 0) :until (Some (seconds 1)))])) (seconds (float n)) {value})
      hand (edit (prev hand log) [(Insert (clip {value} (seconds (float (- 9 n)))))])]
  (do {beside} [(clips log) (clips hand)]))"
            )
        };
        let one = program("(nothing)");
        let changed = format!("{one}\n;; === swap 5\n{}", program("(let [a 1] (nothing))"));
        let shown = |text: &str| -> Vec<_> { ticks(text).into_iter().map(|t| t.value).collect() };
        assert_eq!(shown(&one), shown(&changed), "{changed}");
    }
}
