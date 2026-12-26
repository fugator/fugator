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
    for picture in [
        picture([2, 2], "(rgb 1.0 0.0 0.0)"),
        picture([2, 3], "(rgb 1.0 0.0 0.0)"),
        picture([3, 2], "0.5"),
        "0.5".to_string(),
    ] {
        let line = Incoming::Line(format!("k image {picture}"));
        let host = played(&seen(":size [3 2]"), 2, vec![(1, line)]);
        assert_eq!(host.refused.len(), 1, "{picture}");
        assert_eq!(
            format!("{:?}", host.ticks[0].effects),
            format!("{:?}", host.ticks[1].effects)
        );
    }
}

/// DEVICE-35, DEVICE-53, DEVICE-54: the last picture stays over a swap that changes how fast the camera is. One that
/// changes how large it is comes only as long as there is none.
#[test]
fn a_picture_stays_over_a_swap() {
    let line = Incoming::Line(format!("k image {}", picture([2, 1], "(rgb 1.0 0.0 0.0)")));
    let host = |options: &str, comes: u64| {
        let new = New {
            text: seen(options),
            confirm: false,
        };
        let mut host = Rehearsed {
            may_keep: true,
            ends: 12,
            incoming: vec![(comes, line.clone())],
            versions: vec![(3, new)],
            ..Rehearsed::default()
        };
        let outcome = play(&program(&seen(":size [2 1]")), None, &mut host);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        host
    };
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
