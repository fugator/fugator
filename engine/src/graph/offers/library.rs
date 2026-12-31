//! The nodes of the library, by topic: how each is called and what goes in. What a node takes and gives is not said
//! here, but asked of the checker.

/// Each topic with its nodes, one to a line. A word that begins with `_` is an input and says what it is called, and one
/// with `__` is the one into which a wire goes before all others. What stands behind a call are inputs that it can do
/// without.
pub(super) const TOPICS: [(&str, &str); 15] = [
    (
        "Numbers",
        "(+ _a _b)
(- _a _b)
(* _a _b)
(/ _a _b)
(mod _a _b)
(min _a _b)
(max _a _b)
(clamp _x _low _high)
(mix _a _b _t)
(lerp _a _b _t)
(abs _x)
(floor _x)
(ceil _x)
(round _x)
(fract _x)
(int _x)
(float _x)
(floor-int _x)
(ceil-int _x)
(round-int _x)
(step _edge __x)
(smoothstep _low _high __x)
(ease-in _t)
(ease-out _t)
(ease-in-out _t)
(sqrt _x)
(pow _x _y)
(exp _x)
(log _x)
(sin _x)
(cos _x)
(tan _x)
(asin _x)
(acos _x)
(atan _x)
(atan2 _y _x)",
    ),
    (
        "Conditions",
        "(if _test _then _else)
(= _a _b)
(not= _a _b)
(< _a _b)
(<= _a _b)
(> _a _b)
(>= _a _b)
(not _x)
(and _a _b)
(or _a _b)
(select _test _then _else)",
    ),
    (
        "Vectors",
        "(vec2 _x _y)
(vec3 _x _y _z)
(ivec2 _x _y)
(ivec3 _x _y _z)
(length _v)
(distance _a _b)
(normalize _v)
(limit-length _v _most)
(dot _a _b)
(cross _a _b)
(unit-circle _turns)
(angle-of _v)
(rotate _v _turns)",
    ),
    (
        "Colours",
        "(rgb _red _green _blue)
(rgba _red _green _blue _alpha)
(over _below _above)
(fade _colour _by)
(shift-hue _colour _turns)
(luma _colour)
(gradient-map _x _dark _bright)
(paper-grain _picture _strength) :scale _scale",
    ),
    (
        "Chance",
        "(random _id)
(random2 _id)
(random3 _id)
(hash _x)
(hash-float _x)
(noise2 _at) :seed _seed
(noise3 _at) :seed _seed
(fbm _at) :octaves _octaves :seed _seed",
    ),
    (
        "Time",
        "now
tick-dt
wall-clock
(seconds _x)
(cycle _t _length)
(anim-at _anim _t)
(days-between _from _to)
(time-between? _t _from _to)
(format-time _t _how)
(parse-time _text)
(parse-date _text)
(parse-wall-time _text)",
    ),
    (
        "State",
        "(prev _x _start)
(hold-when _test _x :init _start)
(smooth _x _time)
(delay _x _time)
(debounce _x _time)
(history _x :depth _count)
(changed? _x)
(rising _x)
(falling _x)
(time-true _x)
(time-scaled _x)
(first?)
(since-enter)
(entered?)
(reset-when _test _x)
(every-when _test _x)
(every _count _x)
(pulse-every _count) :phase _phase
(pulse-rate _hertz)
(readback _x _start)",
    ),
    (
        "Lists",
        "(for-each [x _xs] _y)
(range _count)
(count _xs)
(append _xs _more)
(filter _xs (fn [x] _test))
(fold _start __xs (fn [so-far x] _next))
(iterate _x _times (fn [x i] _next))
(sum _xs)
(mean _xs :else _else)
(min-of _xs :else _else)
(max-of _xs :else _else)
(any _xs)
(all _xs)
(first _xs)
(last _xs)
(at _xs _number)
(set-at _xs _number _x)
(take _xs _count)
(take-last _xs _count)
(drop _xs _count)
(drop-last _xs)
(find _xs (fn [x] _test))
(find-last _xs (fn [x] _test))
(remove-where _xs (fn [x] _test))
(update-where _xs (fn [x] _test) (fn [x] _next))
(flatten _lists)
(reverse _xs)
(sort _xs)
(sort-by _xs (fn [x] _by))
(group-by _xs (fn [x] _by))
(distinct _xs)
(contains? _xs _x)
(bounded _xs _most)
(retain _xs :key (fn [x] _key) :for _time)
(added _xs) :key (fn [x] _key)
(removed _xs) :key (fn [x] _key)
(merge _a _b)
(gather _test _xs)",
    ),
    (
        "Pairs and maps",
        "(pair _a _b)
(get _map _key)
(entries _map)
(keys _map)
(values _map)
(put _map _key _x)
(remove _map _key)
(from-entries _pairs)",
    ),
    (
        "What may be missing",
        "(or-else _x _else)
(and-then _x (fn [x] _next))
(is-none _x)
(Some _x)
(Ok _x)
(Err _x)
(oks _xs)
(catch _x)
(first! _xs)
(last! _xs)
(at! _xs _number)
(get! _map _key)",
    ),
    (
        "Texts",
        "(str _x)
(format _text _x)
(join _texts _between)
(split _text _at)
(upper _text)
(lower _text)
(trim _text)
(starts-with? _text _start)
(chars _text)
(graphemes _text)
(drop-last-grapheme _text)
(parse-int _text)
(parse-float _text)",
    ),
    (
        "Pictures",
        "(fill _size _x)
(generate _size (fn [p] _x))
(rel _scale)
(pixels _width _height)
(vox _width _height _depth)
(size-of _picture)
(sample _picture _at) :edge _edge :filter _filter
(texel _picture _at) :edge _edge",
    ),
    (
        "Drawing",
        "(draw-strokes _strokes)
(draw _mesh :fragment (fn [f i] _colour))
(mesh _vertices)
(curve _points)
(fit-curve _points) :tolerance _tolerance
(points _curve)
(length-of _curve)
(camera :eye _eye :target _target :up _up :fov _fov)
(project _at _pose) :camera _camera",
    ),
    (
        "Scores",
        "(record _score _at __value) :from _from
(play _score _at (fn [what t] _value) :else _otherwise)
(edit _score _edits)
(score-at _score _at)
(clips _score)
(score _clips)
(clip _what _at) :until _until :from _from :fade-in _in :fade-out _out
(Insert _clip)
(Remove _number)
(Replace _number _clip)",
    ),
    (
        "Poses",
        "(pose) :pos _pos :rot _rot :scale _scale
(compose _outer _inner)
(invert _pose)
(place _pose _at)
(turn _axis _turns)",
    ),
];

/// The names of the library that are no node of the list, and why.
#[cfg(test)]
pub(super) const LEFT_OUT: [(&str, &str); 7] = [
    (
        "a type, which a node cannot be",
        "Vec2 Vec3 IVec2 IVec3 Color Hit Pose Quat Pair Map StrokeId ShowTime Duration Anim WallTime Date \
         TimeOfDay Weekday Layout Audio Stereo Option Result Joint Motion Part Corner Score Clip Edit",
    ),
    (
        "a value that one writes",
        "pi tau NoteEvent NoteOn NoteOff ControlChange TouchPoint Body ClockReading PenSample PenStroke PenEvent \
         Committed Monday Tuesday Wednesday Thursday \
         Friday Saturday Sunday wall-time None Error raise",
    ),
    (
        "a form with branches, names or parts of its own, which one writes",
        "let do fn match cond xfade states with sequence wait wait-for stay repeat together try is became? \
         state-time |> list pool anim fit-anim iterate-until iterate-all",
    ),
    (
        "an effect, or a part of one",
        "send emit nothing output when osc WriteText WriteImage Save Keep Moved",
    ),
    (
        "a definition or a declaration",
        "module use defop defrecord defenum definterface instance defisland derive Tracker Control Trigger Pen \
         Stored Font Image Images Video Sound Model Timeline File Folder CsvLog OscIn Serial AudioIn MidiIn Timecode Gpio \
         Keyboard Touch AudioOut DmxOut OscOut MidiOut NdiIn NdiOut Venue Cues Presets Bindings",
    ),
    (
        "it reads a declaration of the program, which its name says",
        "port control fired? stored texture audio duration ended? track playhead passed? file model ok? ready? age position",
    ),
    (
        "it stands for something else, or the engine does not know it yet",
        "tick-rate event-id id-of new-id silence stereo pan layout text extent draw-text hud is-nan finite? \
         finite",
    ),
];

#[cfg(test)]
mod tests {
    use super::super::trial::library;
    use super::{LEFT_OUT, TOPICS};
    use crate::graph::wrong;
    use crate::{Program, Size, module};

    /// Each name of the library is in the list, or it is said why it is not.
    #[test]
    fn no_name_is_forgotten() {
        let of_the_list: Vec<&str> = library().iter().map(|of| of.name.as_str()).collect();
        let left_out: Vec<&str> = LEFT_OUT
            .iter()
            .flat_map(|of| of.1.split_whitespace())
            .collect();
        let count = |names: &[&str], name: &str| names.iter().filter(|of| **of == name).count();
        let is_once = |name: &&str| count(&of_the_list, name) + count(&left_out, name) == 1;
        let names = module::names_of_nodes().into_iter();
        let forgotten: Vec<&str> = names.filter(|name| !is_once(name)).collect();
        assert!(forgotten.is_empty(), "{forgotten:?}");
    }

    /// A node of the list is one that the checker takes, and its inputs have names.
    #[test]
    fn each_node_is_one() {
        let count = TOPICS.iter().map(|of| of.1.lines().count()).sum::<usize>();
        assert_eq!(library().len(), count);
        let mut faults = Vec::new();
        for of in library() {
            let text = format!("(let [x {}] 0.0)", of.with_all().0);
            // Without a size of its picture a program has none that is relative to it.
            let size = Size::read("640x360").unwrap();
            let wrong = wrong(&Program { text: &text, size });
            let codes: Vec<&str> = wrong.iter().map(|of| of.code.as_str()).collect();
            // What an `Err` has on its other side nothing says there, nor what the clips of a score hold that a `Remove`
            // is for.
            let is_right = codes.is_empty() || matches!(of.name.as_str(), "Err" | "Remove");
            if !is_right {
                faults.push(format!("{text}: {codes:?}"));
            }
            let more = of.more.iter().map(|more| &more.0);
            let mut inputs = of.needs.iter().map(|need| &need.input).chain(more);
            assert!(inputs.all(|input| !input.name.is_empty()), "{text}");
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }
}
