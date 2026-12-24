//! What a value is as a picture. What a program gives is not stated here (AGENTS.md rule 30).

use fugator::picture::Picture;
use fugator::{Outcome, Program, Recording, Value, run};

/// A picture is as wide and as high as the raster it shows.
#[test]
fn a_picture_has_the_size_of_its_raster() {
    let text = "(generate (pixels 3 2) (fn [p] p.uv.x))";
    let Outcome::Values { ticks, .. } = run(&Program::new(text), &Recording::ticks(1)) else {
        panic!("the engine computes a raster of three by two texels");
    };
    let value = ticks[0].value.as_ref().expect("the tick has a value");
    let Value::Raster { size, .. } = value else {
        panic!("the value is a raster: {value:?}");
    };
    let picture = Picture::of(value).expect("a raster of Float is a picture");
    let (width, height) = picture.size();
    assert_eq!(size, &[width, height]);
}
