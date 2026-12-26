//! The picture of a camera (`86-devices`): what lines say of it, as the engine does not open one itself.

use super::*;

/// What a camera of this size brings goes to the output.
fn seen(options: &str) -> String {
    format!("(Camera k {options})\n(output main (port k image))")
}

/// A picture of this size and of one colour.
fn picture([width, height]: [u32; 2], color: &str) -> String {
    format!("(generate (pixels {width} {height}) (fn [p] {color}))")
}

/// DEVICE-34, DEVICE-35, DEVICE-37, DEVICE-40: the picture is transparent and as large as `:size` says until the first
/// one comes, and the last one stands, also where the camera goes.
#[test]
fn the_last_picture_of_a_camera_stands() {
    let size = [3, 2];
    let red = picture(size, "(rgb 1.0 p.uv.x 0.0)");
    let lines = [
        (1, format!("k image {red}")),
        (4, "k :gone".to_string()),
        (4, format!("k image {}", picture(size, "(rgb 0.0 0.0 1.0)"))),
    ];
    let lines = lines.map(|(k, line)| (k, Incoming::Line(line)));
    let of = seen(":size [3 2]");
    let host = played(&of, 4, lines.to_vec());
    assert_eq!(host.refused.len(), 1, "{:?}", host.refused);
    assert!(same(&host.ticks, &rehearsed(&of, &host)));
    let shows = |picture: &str| {
        let host = played(&format!("(output main {picture})"), 1, Vec::new());
        format!("{:?}", host.ticks[0].effects)
    };
    let effects = |k: usize| format!("{:?}", host.ticks[k].effects);
    assert_eq!(effects(0), shows(&picture(size, "(rgba 0.0 0.0 0.0 0.0)")));
    for k in 1..4 {
        assert_eq!(effects(k), shows(&red), "{k}");
    }
}

/// DEVICE-35: `image` is as large as `:size` says, so a picture of another size does not come in, nor does one of
/// something else than colours.
#[test]
fn a_picture_has_the_size_of_its_camera() {
    let is_large = "a picture of another size than the camera has";
    for (picture, says) in [
        (picture([2, 2], "(rgb 1.0 0.0 0.0)"), is_large),
        (picture([2, 3], "(rgb 1.0 0.0 0.0)"), is_large),
        (picture([3, 2], "0.5"), "signatures"),
        ("0.5".to_string(), "signatures"),
    ] {
        let line = Incoming::Line(format!("k image {picture}"));
        let host = played(&seen(":size [3 2]"), 2, vec![(1, line)]);
        assert_eq!(host.refused.len(), 1, "{picture}");
        assert_eq!(host.refused[0].1, says, "{picture}");
        assert_eq!(
            format!("{:?}", host.ticks[0].effects),
            format!("{:?}", host.ticks[1].effects)
        );
    }
}

/// DEVICE-35: without a `:size` a picture is 1920 × 1080, and a show takes one of them for each tick of `main`.
#[test]
fn the_pictures_of_a_camera_may_be_large() {
    let shade = |k: u64| picture([1920, 1080], &format!("(rgb 0.{k} 0.0 0.0)"));
    let lines = (1..5).map(|k| (2 * k, Incoming::Line(format!("k image {}", shade(k)))));
    let of = seen("");
    let host = played(&of, 12, lines.collect());
    assert!(host.refused.is_empty(), "{:?}", host.refused);
    let again = rehearsed(&of, &host);
    let shown = |ticks: &[Tick], k: usize| ticks[k].effects[0].value.clone();
    for k in 2..6 {
        assert_eq!(shown(&host.ticks, k), shown(&again, k));
        assert_ne!(shown(&host.ticks, k), shown(&host.ticks, k - 1));
    }
}

/// The first program goes on, once it has played three ticks, as the second one does, and a red picture of 2 x 1 comes
/// before this tick.
fn swapped(first: &str, second: String, comes: u64) -> Rehearsed {
    let red = picture([2, 1], "(rgb 1.0 0.0 0.0)");
    let new = New {
        text: second,
        confirm: false,
    };
    let mut host = Rehearsed {
        may_keep: true,
        ends: 12,
        incoming: vec![(comes, Incoming::Line(format!("k image {red}")))],
        versions: vec![(3, new)],
        ..Rehearsed::default()
    };
    let outcome = play(&program(first), None, &mut host);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    host
}

/// DEVICE-35, DEVICE-53, DEVICE-54: the last picture stays over a swap that changes how fast the camera is. One that
/// changes how large it is comes only as long as there is none.
#[test]
fn a_picture_stays_over_a_swap() {
    let host = |options: &str, comes: u64| swapped(&seen(":size [2 1]"), seen(options), comes);
    let after = |host: &Rehearsed| format!("{:?}", host.ticks.last().unwrap().effects);
    let before = |host: &Rehearsed| format!("{:?}", host.ticks[2].effects);
    let faster = host(":size [2 1] :fps 60", 2);
    assert!(faster.taken.contains("swap"));
    assert_eq!(after(&faster), before(&faster));
    assert!(!host(":size [1 1]", 2).taken.contains("swap"));
    let larger = host(":size [1 1]", 11);
    assert!(larger.taken.contains("swap"));
    assert_ne!(after(&larger), before(&larger));
}

/// A cell that holds a picture keeps it over a swap after which the camera's are as large as before (DEVICE-35).
#[test]
fn a_cell_keeps_a_picture_over_a_swap() {
    let of = |options: &str| {
        let camera = format!("(Camera k {options})\n");
        // Red as long as the cell lasts.
        camera + "(let [seen (port k image)\n old (prev old seen)] (output main (- seen old)))"
    };
    let host = swapped(&of(":size [2 1]"), of(":fps 60 :size [2 1]"), 2);
    assert!(host.taken.contains("swap"));
    let effects = host.ticks.iter().map(|tick| format!("{:?}", tick.effects));
    let effects: Vec<_> = effects.collect();
    assert_ne!(effects[2], effects[1]);
    assert_eq!(effects.last(), Some(&effects[2]));
}

/// PORT-07, DEVICE-37: a start value that a read names stands there until the first picture comes, with its own size. A
/// cell that begins with it keeps it over a swap only where that size stays.
#[test]
fn a_cell_begins_with_the_start_value_of_a_read() {
    let of = |size: [u32; 2]| {
        let read = format!(
            "(port k image :init {})",
            picture(size, "(rgb 0.0 p.uv.x 0.0)")
        );
        format!(
            "(Camera k :size [2 1])\n(let [seen {read}\n old (prev old seen)] (output main old))"
        )
    };
    let is_taken = |from, to| swapped(&of(from), of(to), 11).taken.contains("swap");
    assert!(is_taken([2, 1], [2, 1]));
    assert!(is_taken([3, 1], [3, 1]));
    assert!(!is_taken([3, 1], [2, 1]));
    assert!(!is_taken([2, 1], [3, 1]));
}

/// DEVICE-34: of all that a line can speak to, only a camera takes a picture.
#[test]
fn a_picture_comes_to_nothing_but_a_camera() {
    let blue = picture([2, 1], "(rgb 0.0 0.0 1.0)");
    let control = format!("(Control c)\n(output main (control c :init {blue}))");
    let island = |of: &str| {
        format!(
            "(defisland a :tick 60 :in [(seen (Events {of}))] :out [(n Int :init 0)]\n  (send (count seen) -> n))\n\
             (port a n)"
        )
    };
    for (of, line) in [
        (control, format!("c {blue}")),
        (island("(Texture Color)"), format!("a seen {blue}")),
        (island("(List (Texture Color))"), format!("a seen [{blue}]")),
    ] {
        let host = played(&of, 2, vec![(1, Incoming::Line(line))]);
        assert_eq!(host.refused.len(), 1, "{of}");
        assert_eq!(host.refused[0].1, "signatures", "{of}");
    }
}

/// A picture larger than the engine takes ends no process.
#[test]
fn a_picture_beyond_every_size_stops() {
    for size in [
        "100000 100000",
        "99999999999999999999 1",
        "1 0000004294967296",
    ] {
        let of = seen(&format!(":size [{size}]"));
        let outcome = run(&program(&of), &Recording::of_block(&of, 2));
        assert!(matches!(outcome, Outcome::Stop { .. }), "{size}");
    }
}
