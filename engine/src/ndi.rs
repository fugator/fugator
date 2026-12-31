//! What a program that plays exchanges with other programs over NDI (`99-ndi`): each `NdiIn` takes in the pictures of a
//! source of the network as a camera does, and each `NdiOut` sends what the program gives it.
//!
//! NDI® is a registered trademark of Vizrt NDI AB, <https://ndi.video>.

use crate::beside::{Beside, Devices, named};
use crate::camera::size;
use crate::command::{State, Told};
use crate::device::{NAME, NDI_OUT};
use crate::leaf::string_of;
use crate::media::{Camera, Media, NDI, Outlet, Sending, Sight};
use crate::picture::Picture;
use crate::play::{Incoming, Peripheral};

/// How many pictures an `NdiOut` sends in a second where the program does not say it (NDI-12).
const RATE: f64 = 60.0;

/// The `NdiIn` of the program that plays.
pub(crate) type Sources = Devices<Source>;
/// Its `NdiOut`.
pub(crate) type Outlets = Devices<Box<dyn Outlet>>;

/// A source of the network, which delivers as a camera does.
pub(crate) struct Source(Box<dyn Camera>);

impl Beside for Source {
    const KIND: &'static str = "NdiIn";

    fn missing(name: &str) -> String {
        format!(
            "this program does not reach {NDI}: the line `{name} :back` says that it is there, and then lines say what it sees"
        )
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let source = media.receives(&Sight {
            device: named(of)?.as_ref(),
            size: size(of)?,
            rate: None,
        })?;
        Ok(Source(source))
    }

    fn says(&self) -> String {
        self.0.says()
    }

    fn problem(&mut self) -> Option<String> {
        self.0.problem()
    }
}

impl Beside for Box<dyn Outlet> {
    const KIND: &'static str = NDI_OUT;

    fn missing(_: &str) -> String {
        format!("this program does not reach {NDI}")
    }

    fn opens(media: &dyn Media, of: &Peripheral) -> Result<Self, String> {
        let name = of.options.get(NAME).map(|name| string_of(name));
        let rate = of.options.get(":fps").and_then(|rate| rate.parse().ok());
        media.transmits(&Sending {
            name: name.as_deref().unwrap_or(&of.name),
            size: size(of)?,
            rate: rate.unwrap_or(RATE),
        })
    }

    fn says(&self) -> String {
        (**self).says()
    }

    fn problem(&mut self) -> Option<String> {
        (**self).problem()
    }
}

impl Sources {
    /// What has happened to them since the last tick of `show`, and the newest picture of each.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let (mut incoming, told) = self.turns();
        for (name, Source(source)) in self.open() {
            let picture = source.sees();
            incoming.extend(picture.map(|picture| Incoming::Picture(name.to_string(), picture)));
        }
        (incoming, told)
    }
}

/// What the program gives its outlets: of each the last picture, which stays there also where the outlet is opened again
/// (DEVICE-63), and whether `Panic` is on.
#[derive(Default)]
pub(crate) struct Given {
    last: Vec<(String, Picture)>,
    is_dark: bool,
}

impl Given {
    /// A version with these devices performs from now on: what an outlet of another one was given is of no use.
    pub(crate) fn goes_on(&mut self, devices: &[Peripheral]) {
        self.last.retain(|(name, _)| {
            devices
                .iter()
                .any(|of| of.kind == NDI_OUT && of.name == *name)
        });
    }

    /// A tick has given these pictures.
    pub(crate) fn takes(
        &mut self,
        outlets: &mut Outlets,
        given: Vec<(String, Picture)>,
        is_dark: bool,
    ) {
        if self.is_dark != is_dark {
            self.is_dark = is_dark;
            outlets
                .open()
                .for_each(|(_, outlet)| outlet.is_put_out(is_dark));
        }
        for (name, picture) in given {
            if let Some((_, outlet)) = outlets.open().find(|(of, _)| *of == name) {
                outlet.shows(picture.clone());
            }
            self.last.retain(|(of, _)| *of != name);
            self.last.push((name, picture));
        }
    }

    /// What has happened to the outlets since the last tick of `show`. One that is open again goes on with the last picture.
    pub(crate) fn comes_in(&self, outlets: &mut Outlets) -> (Vec<Incoming>, Vec<Told>) {
        let (incoming, told) = outlets.turns();
        let is_new = |name: &str| {
            let is_open = |of: &Told| matches!(of, Told::Device { name: of, state: State::Open(_) } if of == name);
            told.iter().any(is_open)
        };
        for (name, outlet) in outlets.open().filter(|(name, _)| is_new(name)) {
            outlet.is_put_out(self.is_dark);
            if let Some((_, picture)) = self.last.iter().find(|(of, _)| of == name) {
                outlet.shows(picture.clone());
            }
        }
        (incoming, told)
    }
}
