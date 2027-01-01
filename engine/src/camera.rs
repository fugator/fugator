//! The cameras of a program that plays (`86-devices`): each is opened beside the ticks, and a tick of `show` takes in the
//! newest picture that has come.

use crate::beside::{Beside, Devices, named};
use crate::command::Told;
use crate::compute::{LARGE, MOST_TEXELS};
use crate::device::OF_A_PICTURE;
use crate::media::{Camera, Media, Sight};
use crate::play::{Incoming, Peripheral};

/// Each `Camera` of the program that plays.
pub(crate) type Cameras = Devices<Box<dyn Camera>>;

/// How large the pictures of a device are for the program (DEVICE-35, NDI-02, NDI-11). The checker saw two numbers there.
/// A picture that is larger than a raster can be is refused before anybody makes room for it.
pub(crate) fn size(of: &Peripheral) -> Result<[u32; 2], String> {
    let Some(written) = of.options.get(":size") else {
        return Ok(OF_A_PICTURE);
    };
    let mut sides = written.trim_matches(['[', ']']).split_whitespace();
    let sides = [(); 2].map(|()| sides.next().and_then(|side| side.parse::<f64>().ok()));
    let [width, height] = sides.map(|side| side.unwrap_or(1.0));
    match width * height <= MOST_TEXELS as f64 {
        true => Ok([width as u32, height as u32]),
        false => Err(format!("{LARGE}: {written}")),
    }
}

impl Beside for Box<dyn Camera> {
    const KIND: &'static str = "Camera";

    fn missing(name: &str) -> String {
        format!(
            "this program opens no camera: the line `{name} :back` says that it is there, and then lines say what it sees"
        )
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let rate = of.options.get(":fps").and_then(|rate| rate.parse().ok());
        media.looks(&Sight {
            device: named(of)?.as_ref(),
            size: size(of)?,
            rate,
        })
    }

    fn says(&self) -> String {
        (**self).says()
    }

    fn problem(&mut self) -> Option<String> {
        (**self).problem()
    }
}

impl Cameras {
    /// What has happened to them since the last tick of `show`, and the newest picture of each.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        for (name, camera) in self.open() {
            let picture = camera.sees();
            incoming.extend(picture.map(|picture| Incoming::Picture(name.to_string(), picture)));
        }
        (incoming, told)
    }
}
