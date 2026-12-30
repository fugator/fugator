//! glTF 2.0, as one file (`.glb`) or as JSON with files beside it (`.gltf`): one is a metre there, y points up and z
//! forward, so nothing has to be turned (MODEL-33 to MODEL-35).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use fugator::figure::Corner;
use fugator::json::Json;
use fugator::media::Lies;

use super::json::{count, items, number, numbers};
use super::solid::{self, Matrix, Stands};
use super::{
    Knot, LARGEST, MOST, Material, Moves, NOWHERE, Named, Net, Path, Scene, beside, faceted,
    normal_of, pulled,
};

/// What a file may need so that it is read. What it only uses may be left out by whoever does not know it.
const KNOWN: [&str; 4] = [
    "KHR_mesh_quantization",
    "KHR_texture_transform",
    "KHR_materials_unlit",
    "EXT_texture_webp",
];
const TRANSFORM: &str = "KHR_texture_transform";
const WEBP: &str = "EXT_texture_webp";

/// The numbers that stand for the kinds of a file.
const BYTE: usize = 5120;
const UNSIGNED_BYTE: usize = 5121;
const SHORT: usize = 5122;
const UNSIGNED_SHORT: usize = 5123;
const UNSIGNED_INT: usize = 5125;
const FLOAT: usize = 5126;
/// How many numbers are read out of a file at most: as many as the largest figure needs, a gigabyte.
const MOST_NUMBERS: usize = 1 << 27;
const TRIANGLES: usize = 4;
const STRIP: usize = 5;
const FAN: usize = 6;

/// A file, taken apart.
struct Whole<'l> {
    json: Json,
    /// What a `.glb` has behind its JSON.
    behind: Option<Vec<u8>>,
    buffers: Vec<Vec<u8>>,
    lies: &'l dyn Lies,
    /// What was read of its lists of numbers, by their places, as many parts share them, and how many numbers are left.
    columns: RefCell<HashMap<usize, Rc<Column>>>,
    left: Cell<usize>,
}

pub(super) fn read(bytes: &[u8], lies: &dyn Lies) -> Result<Scene<'static>, String> {
    let (json, behind) = taken_apart(bytes)?;
    let json = std::str::from_utf8(json).ok().and_then(Json::read);
    let json = json.ok_or("its JSON cannot be read")?;
    let version = json.get("asset").and_then(|asset| asset.get("version"));
    if !version
        .and_then(Json::text)
        .is_some_and(|of| of.starts_with("2."))
    {
        return Err("it is no glTF of version 2".to_string());
    }
    let needed = items(&json, "extensionsRequired")
        .iter()
        .filter_map(Json::text);
    if let Some(unknown) = needed.into_iter().find(|name| !KNOWN.contains(name)) {
        return Err(format!(
            "it needs the extension {unknown}, which is not read"
        ));
    }
    let mut whole = Whole {
        json,
        behind: behind.map(<[u8]>::to_vec),
        buffers: Vec::new(),
        lies,
        columns: RefCell::default(),
        left: Cell::new(MOST_NUMBERS),
    };
    whole.buffers = whole.buffers()?;
    whole.scene()
}

/// The JSON of a file and what stands behind it.
fn taken_apart(bytes: &[u8]) -> Result<(&[u8], Option<&[u8]>), String> {
    if !bytes.starts_with(b"glTF") {
        return Ok((bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes), None));
    }
    let (mut json, mut behind) = (None, None);
    let mut rest = bytes.get(12..).unwrap_or(&[]);
    while let Some((head, inside)) = rest.split_at_checked(8) {
        let length = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let chunk = inside.get(..length).ok_or("the file breaks off")?;
        match &head[4..] {
            b"JSON" if json.is_none() => json = Some(chunk),
            b"BIN\0" if behind.is_none() => behind = Some(chunk),
            _ => {}
        }
        // The next one begins at a number that 4 divides.
        rest = inside.get(length.next_multiple_of(4)..).unwrap_or(&[]);
    }
    Ok((json.ok_or("the file breaks off")?, behind))
}

/// The bytes that a `data:` holds.
fn data(uri: &str) -> Option<Vec<u8>> {
    let (_, text) = uri.strip_prefix("data:")?.split_once(";base64,")?;
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut many) = (0u32, 0);
    for sign in text.trim_end_matches('=').bytes() {
        let six = match sign {
            b'A'..=b'Z' => sign - b'A',
            b'a'..=b'z' => sign - b'a' + 26,
            b'0'..=b'9' => sign - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(six);
        many += 6;
        if many >= 8 {
            many -= 8;
            bytes.push((bits >> many) as u8);
        }
    }
    Some(bytes)
}

/// The name of a file as it stands on the disk: `%20` is a space.
fn unescaped(uri: &str) -> String {
    let mut bytes = Vec::with_capacity(uri.len());
    let mut rest = uri.as_bytes();
    while let [first, behind @ ..] = rest {
        let digits = (*first == b'%').then(|| behind.get(..2)).flatten();
        let digits = digits.and_then(|of| std::str::from_utf8(of).ok());
        let sign = digits.and_then(|of| u8::from_str_radix(of, 16).ok());
        bytes.push(sign.unwrap_or(*first));
        rest = if sign.is_some() { &behind[2..] } else { behind };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Numbers out of the file, so many for each element.
struct Column {
    numbers: Vec<f64>,
    each: usize,
}

impl Column {
    fn len(&self) -> usize {
        self.numbers.len() / self.each
    }

    fn at<const N: usize>(&self, k: usize) -> Option<[f64; N]> {
        let numbers = self.numbers.get(k * self.each..(k + 1) * self.each)?;
        numbers.try_into().ok()
    }
}

const BROKEN: &str = "a list of numbers in it does not lie where the file says";

/// The curve of one of the three things that a node does.
struct Curve {
    keys: Rc<Column>,
    /// What stands at each key; with tangents, what comes in before it and what goes out behind it.
    values: Rc<Column>,
    goes: Goes,
}

#[derive(Clone, Copy, PartialEq)]
enum Goes {
    Straight,
    InSteps,
    Smoothly,
}

impl Curve {
    fn at<const N: usize>(&self, time: f64) -> [f64; N] {
        let of = |k: usize| self.values.at::<N>(k).unwrap_or([f64::NAN; N]);
        let value = |k: usize| match self.goes {
            Goes::Smoothly => of(3 * k + 1),
            _ => of(k),
        };
        let keys = &self.keys.numbers;
        let next = keys.partition_point(|&key| key <= time);
        if next == 0 {
            return value(0);
        }
        let last = next - 1;
        if next == keys.len() || self.goes == Goes::InSteps {
            return value(last);
        }
        let long = keys[next] - keys[last];
        let t = (time - keys[last]) / long;
        let (a, b) = (value(last), value(next));
        if self.goes == Goes::Straight {
            return match N {
                4 => around(a, b, t),
                _ => std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t),
            };
        }
        let (out, into) = (of(3 * last + 2), of(3 * next));
        let (t2, t3) = (t * t, t * t * t);
        std::array::from_fn(|k| {
            (2.0 * t3 - 3.0 * t2 + 1.0) * a[k]
                + long * (t3 - 2.0 * t2 + t) * out[k]
                + (3.0 * t2 - 2.0 * t3) * b[k]
                + long * (t3 - t2) * into[k]
        })
    }
}

/// Between two rotations, on the shorter way and at an even speed.
fn around<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    let along: f64 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let way = if along < 0.0 { -1.0 } else { 1.0 };
    let angle = along.abs().min(1.0).acos();
    let [from, to] = match angle < 1e-6 {
        true => [1.0 - t, t],
        false => [1.0 - t, t].map(|part| (part * angle).sin() / angle.sin()),
    };
    std::array::from_fn(|k| from * a[k] + way * to * b[k])
}

/// Which corner of the picture a corner of the skin shows.
struct Shows {
    set: usize,
    offset: [f64; 2],
    turn: f64,
    scale: [f64; 2],
}

impl Shows {
    fn uv(&self, uv: [f64; 2]) -> [f32; 2] {
        let (sin, cos) = self.turn.sin_cos();
        let [u, v] = [uv[0] * self.scale[0], uv[1] * self.scale[1]];
        // Against the clock, as v counts downwards.
        let turned = [cos * u + sin * v, cos * v - sin * u];
        [0, 1].map(|k| (turned[k] + self.offset[k]) as f32)
    }
}

impl Whole<'_> {
    fn of(&self, name: &str) -> &[Json] {
        items(&self.json, name)
    }

    fn buffers(&self) -> Result<Vec<Vec<u8>>, String> {
        let mut long = 0;
        let buffers = self.of("buffers").iter().enumerate().map(|(k, buffer)| {
            let bytes = match buffer.get("uri").and_then(Json::text) {
                Some(uri) => self.behind_a_uri(uri)?,
                None if k == 0 => self.behind.clone().unwrap_or_default(),
                None => Vec::new(),
            };
            long += bytes.len() as u64;
            match long > LARGEST {
                true => Err("what it names is larger than two gigabytes".to_string()),
                false => Ok(bytes),
            }
        });
        buffers.collect()
    }

    fn behind_a_uri(&self, uri: &str) -> Result<Vec<u8>, String> {
        match uri.starts_with("data:") {
            true => data(uri).ok_or("what stands in the file itself cannot be read".to_string()),
            false => {
                let name = unescaped(uri);
                beside(self.lies, &name).map_err(|problem| format!("{name}: {problem}"))
            }
        }
    }

    /// The bytes of a view, and how far its elements lie apart, if it says so.
    fn view(&self, number: &Json) -> Option<(&[u8], Option<usize>)> {
        let view = self.of("bufferViews").get(count(number)?)?;
        let buffer = self.buffers.get(count(view.get("buffer")?)?)?;
        let begin = view.get("byteOffset").map_or(Some(0), count)?;
        let length = count(view.get("byteLength")?)?;
        let bytes = buffer.get(begin..begin.checked_add(length)?)?;
        Some((bytes, view.get("byteStride").and_then(count)))
    }

    /// So many elements of so many numbers each out of a view.
    fn elements(
        &self,
        of: &Json,
        view: &Json,
        many: usize,
        each: usize,
        kind: usize,
    ) -> Option<Vec<f64>> {
        let (bytes, stride) = self.view(view)?;
        let begin = of.get("byteOffset").map_or(Some(0), count)?;
        let wide = match kind {
            BYTE | UNSIGNED_BYTE => 1,
            SHORT | UNSIGNED_SHORT => 2,
            UNSIGNED_INT | FLOAT => 4,
            _ => return None,
        };
        let long = wide * each;
        let stride = stride.unwrap_or(long);
        // Before there is room for them: a broken file may name any number.
        let last = many.saturating_sub(1).checked_mul(stride)?;
        let end = begin.checked_add(last)?.checked_add(long)?;
        if many == 0 {
            return Some(Vec::new());
        }
        if stride < long || end > bytes.len() {
            return None;
        }
        let is_shared = of.get("normalized") == Some(&Json::Bool(true));
        let mut numbers = Vec::with_capacity(many * each);
        for k in 0..many {
            let begin = begin.checked_add(k.checked_mul(stride)?)?;
            for number in bytes
                .get(begin..begin.checked_add(long)?)?
                .chunks_exact(wide)
            {
                let (number, most) = match (kind, number) {
                    (BYTE, &[a]) => (f64::from(a as i8), 127.0),
                    (UNSIGNED_BYTE, &[a]) => (f64::from(a), 255.0),
                    (SHORT, &[a, b]) => (f64::from(i16::from_le_bytes([a, b])), 32767.0),
                    (UNSIGNED_SHORT, &[a, b]) => (f64::from(u16::from_le_bytes([a, b])), 65535.0),
                    (UNSIGNED_INT, &[a, b, c, d]) => {
                        (f64::from(u32::from_le_bytes([a, b, c, d])), 4294967295.0)
                    }
                    (_, &[a, b, c, d]) => (f64::from(f32::from_le_bytes([a, b, c, d])), 1.0),
                    _ => return None,
                };
                let is_shared = is_shared && kind != FLOAT;
                numbers.push(if is_shared {
                    (number / most).max(-1.0)
                } else {
                    number
                });
            }
        }
        Some(numbers)
    }

    fn column(&self, number: &Json) -> Result<Rc<Column>, String> {
        let place = count(number).ok_or(BROKEN)?;
        if let Some(column) = self.columns.borrow().get(&place) {
            return Ok(Rc::clone(column));
        }
        let accessor = self.of("accessors").get(place).ok_or(BROKEN)?;
        let column = Rc::new(self.found(accessor).ok_or(BROKEN)?);
        let left = self.left.get().checked_sub(column.numbers.len());
        self.left
            .set(left.ok_or("it has more numbers than the engine reads")?);
        self.columns.borrow_mut().insert(place, Rc::clone(&column));
        Ok(column)
    }

    fn found(&self, accessor: &Json) -> Option<Column> {
        let many = count(accessor.get("count")?)?;
        let kind = count(accessor.get("componentType")?)?;
        let each = match accessor.get("type")?.text()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => return None,
        };
        let mut numbers = match accessor.get("bufferView") {
            Some(view) => self.elements(accessor, view, many, each, kind)?,
            None if many <= MOST => vec![0.0; many * each],
            None => return None,
        };
        if let Some(sparse) = accessor.get("sparse") {
            let changed = count(sparse.get("count")?)?;
            let (places, values) = (sparse.get("indices")?, sparse.get("values")?);
            let of_places = count(places.get("componentType")?)?;
            let places = self.elements(places, places.get("bufferView")?, changed, 1, of_places)?;
            let values = self.elements(values, values.get("bufferView")?, changed, each, kind)?;
            for (place, value) in places.iter().zip(values.chunks_exact(each)) {
                let place = *place as usize * each;
                numbers.get_mut(place..place + each)?.copy_from_slice(value);
            }
        }
        Some(Column { numbers, each })
    }

    fn scene(&self) -> Result<Scene<'static>, String> {
        let nodes = self.of("nodes");
        let scenes = self.of("scenes");
        let scene = self.json.get("scene").map_or(Some(0), count);
        let scene = scene.and_then(|scene| scenes.get(scene));
        if scene.is_none() && !scenes.is_empty() {
            return Err("the scene that it names is missing".to_string());
        }
        // The nodes in their order, each with the one above it, and where each came to stand.
        let mut order: Vec<(usize, Option<usize>)> = Vec::new();
        let mut places = vec![None; nodes.len()];
        let named = |of: &Json, name| -> Option<Vec<usize>> {
            items(of, name).iter().rev().map(count).collect()
        };
        let missing = || "a node that it names is missing".to_string();
        let top = scene.map_or(Some(Vec::new()), |scene| named(scene, "nodes"));
        let mut waits: Vec<_> = top
            .ok_or_else(missing)?
            .into_iter()
            .map(|node| (node, None))
            .collect();
        while let Some((node, parent)) = waits.pop() {
            let place = places.get_mut(node).ok_or_else(missing)?;
            if place.is_some() {
                return Err("a node in it hangs at two others".to_string());
            }
            *place = Some(order.len());
            let below = named(&nodes[node], "children").ok_or_else(missing)?;
            waits.extend(below.into_iter().map(|below| (below, Some(order.len()))));
            order.push((node, parent));
        }
        let (motions, grows) = self.motions(&places)?;
        let knots = order.iter().map(|&(node, parent)| {
            let name = nodes[node]
                .get("name")
                .and_then(Json::text)
                .unwrap_or_default();
            Some(Knot {
                name: name.to_string(),
                parent,
                rest: rest(&nodes[node])?,
                has_keys: grows[node],
            })
        });
        let knots: Option<Vec<Knot>> = knots.collect();
        let mut nets = Vec::new();
        let mut left = MOST / 3;
        for (knot, &(node, _)) in order.iter().enumerate() {
            if let Some(mesh) = nodes[node].get("mesh") {
                nets.push(self.net(&nodes[node], mesh, knot, &places, &mut left)?);
            }
        }
        Ok(Scene {
            knots: knots.ok_or("a node in it stands nowhere")?,
            motions,
            nets,
            materials: self
                .of("materials")
                .iter()
                .map(|of| self.material(of))
                .collect(),
            pictures: self.pictures(),
            missed: Vec::new(),
        })
    }

    /// The motions, and for each node whether one of them has keys for how large it is.
    fn motions(
        &self,
        places: &[Option<usize>],
    ) -> Result<(Vec<Moves<'static>>, Vec<bool>), String> {
        let mut grows = vec![false; places.len()];
        let mut motions = Vec::new();
        for animation in self.of("animations") {
            let samplers = items(animation, "samplers");
            let mut span = (f64::INFINITY, f64::NEG_INFINITY);
            // For each node its curves for the place, the rotation and the scales.
            let mut moved: Vec<(usize, [Option<Curve>; 3])> = Vec::new();
            for channel in items(animation, "channels") {
                let sampler = channel.get("sampler").and_then(count);
                let sampler = sampler.and_then(|of| samplers.get(of)).ok_or(BROKEN)?;
                let keys = self.column(sampler.get("input").ok_or(BROKEN)?)?;
                if let (Some(&first), Some(&last)) = (keys.numbers.first(), keys.numbers.last()) {
                    span = (span.0.min(first), span.1.max(last));
                }
                let target = channel.get("target").ok_or(BROKEN)?;
                let path = target.get("path").and_then(Json::text);
                let what = ["translation", "rotation", "scale"];
                let what = what.iter().position(|&what| Some(what) == path);
                let node = target.get("node").and_then(count);
                // What changes a mesh does not move a node, and a node may stand in another scene.
                let (Some(what), Some(node)) = (what, node) else {
                    continue;
                };
                let Some(knot) = places.get(node).copied().flatten() else {
                    continue;
                };
                let goes = match sampler.get("interpolation").and_then(Json::text) {
                    None | Some("LINEAR") => Goes::Straight,
                    Some("STEP") => Goes::InSteps,
                    Some("CUBICSPLINE") => Goes::Smoothly,
                    Some(other) => return Err(format!("a motion in it goes {other}")),
                };
                let values = self.column(sampler.get("output").ok_or(BROKEN)?)?;
                let each = if goes == Goes::Smoothly { 3 } else { 1 };
                let is_whole =
                    values.each == [3, 4, 3][what] && values.len() == keys.numbers.len() * each;
                if !is_whole || !keys.numbers.is_sorted() {
                    return Err(BROKEN.to_string());
                }
                if keys.numbers.is_empty() {
                    continue;
                }
                grows[node] |= what == 2;
                let curve = Curve { keys, values, goes };
                let place = moved.iter().position(|of| of.0 == knot);
                let place = place.unwrap_or_else(|| {
                    moved.push((knot, [None, None, None]));
                    moved.len() - 1
                });
                moved[place].1[what] = Some(curve);
            }
            if span.0 > span.1 {
                continue;
            }
            let of_knots = self.rests(places);
            let moved = moved.into_iter().map(|(knot, [pos, rot, scales])| {
                let rest = of_knots[knot];
                let at = move |time: f64| Stands {
                    pos: pos.as_ref().map_or(rest.pos, |of| of.at(time)),
                    rot: rot.as_ref().map_or(rest.rot, |of| {
                        let [x, y, z, w] = of.at(time);
                        [w, x, y, z]
                    }),
                    scales: scales.as_ref().map_or(rest.scales, |of| of.at(time)),
                };
                (knot, Box::new(at) as Path<'static>)
            });
            let name = animation
                .get("name")
                .and_then(Json::text)
                .unwrap_or_default();
            motions.push(Moves {
                name: name.to_string(),
                span,
                moved: moved.collect(),
            });
        }
        Ok((motions, grows))
    }

    /// Where each node of the scene stands without a motion, by its place.
    fn rests(&self, places: &[Option<usize>]) -> Rc<[Stands]> {
        let mut rests = vec![Stands::STILL; places.iter().flatten().count()];
        for (node, place) in self.of("nodes").iter().zip(places) {
            if let (Some(place), Some(rest)) = (place, rest(node)) {
                rests[*place] = rest;
            }
        }
        rests.into()
    }

    fn net(
        &self,
        node: &Json,
        mesh: &Json,
        knot: usize,
        places: &[Option<usize>],
        left: &mut usize,
    ) -> Result<Net, String> {
        let mesh = count(mesh).and_then(|mesh| self.of("meshes").get(mesh));
        let mesh = mesh.ok_or("a mesh that it names is missing")?;
        let skin = node
            .get("skin")
            .map(|skin| self.skin(skin, places))
            .transpose()?;
        let mut triangles = Vec::new();
        for primitive in items(mesh, "primitives") {
            self.adds(primitive, skin.as_deref(), knot, left, &mut triangles)?;
        }
        Ok(Net {
            knot,
            skin,
            triangles,
        })
    }

    /// The joints of a skin, each with what brings a corner into its space.
    fn skin(&self, skin: &Json, places: &[Option<usize>]) -> Result<Vec<(usize, Matrix)>, String> {
        let skin = count(skin).and_then(|skin| self.of("skins").get(skin));
        let skin = skin.ok_or("a skin that it names is missing")?;
        let binds = skin
            .get("inverseBindMatrices")
            .map(|binds| self.column(binds))
            .transpose()?;
        let joints = items(skin, "joints").iter().enumerate().map(|(k, joint)| {
            let place = count(joint).and_then(|joint| places.get(joint).copied().flatten());
            let place = place.ok_or("a joint that its skin names is missing")?;
            let bind = match &binds {
                Some(binds) => by_columns(&binds.at::<16>(k).ok_or(BROKEN)?),
                None => solid::UNMOVED,
            };
            Ok((place, bind))
        });
        joints.collect()
    }

    /// Adds the triangles of a part of a mesh.
    fn adds(
        &self,
        primitive: &Json,
        skin: Option<&[(usize, Matrix)]>,
        knot: usize,
        left: &mut usize,
        triangles: &mut Vec<([Corner; 3], Option<usize>)>,
    ) -> Result<(), String> {
        let mode = primitive.get("mode").map_or(Some(TRIANGLES), count);
        let Some(mode @ TRIANGLES..=FAN) = mode else {
            return Ok(()); // points and lines have no area
        };
        let attributes = primitive.get("attributes").ok_or(BROKEN)?;
        let column = |name: &str| attributes.get(name).map(|of| self.column(of)).transpose();
        let Some(positions) = column("POSITION")? else {
            return Ok(());
        };
        let material = primitive.get("material").and_then(count);
        let material = material.filter(|&of| of < self.of("materials").len());
        let shows = self.shows(material);
        let normals = column("NORMAL")?;
        let uvs = column(&format!("TEXCOORD_{}", shows.set))?;
        let mut pulls = Vec::new();
        for k in 0.. {
            let (joints, weights) = (
                column(&format!("JOINTS_{k}"))?,
                column(&format!("WEIGHTS_{k}"))?,
            );
            let (Some(joints), Some(weights), Some(_)) = (joints, weights, skin) else {
                break;
            };
            pulls.push((joints, weights));
        }
        let corner = |k: usize| -> Option<Corner> {
            let mut pulling = Vec::new();
            for (joints, weights) in &pulls {
                let (joints, weights) = (joints.at::<4>(k)?, weights.at::<4>(k)?);
                for (joint, weight) in joints.into_iter().zip(weights) {
                    // One that does not pull may name what is not there.
                    if weight != 0.0 {
                        pulling.push((skin?.get(joint as usize)?.0, weight));
                    }
                }
            }
            let (joints, weights) = pulled(pulling, knot);
            let normal = match &normals {
                Some(normals) => normal_of(normals.at::<3>(k)?),
                None => NOWHERE,
            };
            Some(Corner {
                pos: positions.at::<3>(k)?.map(|of| of as f32),
                normal,
                uv: match &uvs {
                    Some(uvs) => shows.uv(uvs.at(k)?),
                    None => [0.0; 2],
                },
                joints,
                weights,
            })
        };
        let indices = primitive.get("indices").map(|of| self.column(of));
        let indices = indices.transpose()?;
        let many = indices
            .as_ref()
            .map_or(positions.len(), |of| of.numbers.len());
        let of_three = match mode {
            TRIANGLES => many / 3,
            _ => many.saturating_sub(2),
        };
        *left = left
            .checked_sub(of_three)
            .ok_or("it has more triangles than the engine reads")?;
        for k in 0..of_three {
            let three = match mode {
                TRIANGLES => [3 * k, 3 * k + 1, 3 * k + 2],
                // Every second one of a strip runs the other way.
                STRIP if k % 2 == 1 => [k + 1, k, k + 2],
                STRIP => [k, k + 1, k + 2],
                _ => [k + 1, k + 2, 0],
            };
            let [Some(a), Some(b), Some(c)] = three.map(|k| {
                let place = indices.as_ref().map_or(k, |of| of.numbers[k] as usize);
                corner(place)
            }) else {
                return Err(BROKEN.to_string());
            };
            let mut three = [a, b, c];
            if normals.is_none() {
                faceted(&mut three);
            }
            triangles.push((three, material));
        }
        Ok(())
    }

    /// The colours of a material, and what else its picture says.
    fn colours(&self, material: usize) -> Option<&Json> {
        self.of("materials")
            .get(material)?
            .get("pbrMetallicRoughness")
    }

    fn shows(&self, material: Option<usize>) -> Shows {
        let picture = material.and_then(|of| self.colours(of)?.get("baseColorTexture"));
        let moves = picture.and_then(|of| of.get("extensions")?.get(TRANSFORM));
        let of = |name: &str| moves.and_then(|moves| moves.get(name));
        let set = of("texCoord").or(picture.and_then(|of| of.get("texCoord")));
        Shows {
            set: set.and_then(count).unwrap_or(0),
            offset: of("offset").and_then(numbers).unwrap_or([0.0; 2]),
            turn: of("rotation").and_then(number).unwrap_or(0.0),
            scale: of("scale").and_then(numbers).unwrap_or([1.0; 2]),
        }
    }

    fn material(&self, material: &Json) -> Material {
        let colours = material.get("pbrMetallicRoughness");
        let color = colours.and_then(|of| numbers::<4>(of.get("baseColorFactor")?));
        let [r, g, b, a] = color.unwrap_or([1.0; 4]);
        // Without another word nothing shines through.
        let is_clear = material.get("alphaMode").and_then(Json::text) == Some("BLEND");
        let a = if is_clear { a } else { 1.0 };
        let texture = colours.and_then(|of| count(of.get("baseColorTexture")?.get("index")?));
        let texture = texture.and_then(|of| self.of("textures").get(of));
        let picture = texture.and_then(|of| {
            let as_webp = of
                .get("extensions")
                .and_then(|of| of.get(WEBP)?.get("source"));
            count(as_webp.or(of.get("source"))?)
        });
        let color = [r * a, g * a, b * a, a].map(|of| of as f32);
        Material {
            color,
            beneath: color,
            picture: picture.filter(|&of| of < self.of("images").len()),
        }
    }

    fn pictures(&self) -> Vec<Named> {
        let pictures = self.of("images").iter().enumerate().map(|(k, image)| {
            let uri = image.get("uri").and_then(Json::text);
            let file = uri.filter(|uri| !uri.starts_with("data:")).map(unescaped);
            let name = image.get("name").and_then(Json::text).map(str::to_string);
            let bytes = match (uri, image.get("bufferView")) {
                (Some(uri), _) if file.is_none() => data(uri),
                (_, Some(view)) => self.view(view).map(|(bytes, _)| bytes.to_vec()),
                _ => None,
            };
            let bytes = match &file {
                Some(file) => beside(self.lies, file),
                None => bytes.ok_or(BROKEN.to_string()),
            };
            Named {
                name: file.or(name).unwrap_or(format!("picture {k}")),
                bytes,
            }
        });
        pictures.collect()
    }
}

/// Where a node stands in the one above it.
fn rest(node: &Json) -> Option<Stands> {
    if let Some(matrix) = node.get("matrix") {
        return Some(Stands::of(&by_columns(&numbers::<16>(matrix)?)));
    }
    let still = Stands::STILL;
    Some(Stands {
        pos: node.get("translation").map_or(Some(still.pos), numbers)?,
        rot: match node.get("rotation") {
            Some(rotation) => {
                let [x, y, z, w] = numbers(rotation)?;
                [w, x, y, z]
            }
            None => still.rot,
        },
        scales: node.get("scale").map_or(Some(still.scales), numbers)?,
    })
}

/// A matrix whose columns stand one after the other.
fn by_columns(of: &[f64; 16]) -> Matrix {
    [0, 1, 2].map(|row| [0, 1, 2, 3].map(|k| of[4 * k + row]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_stands_in_a_name() {
        assert_eq!(unescaped("fell%20neu%C3%A4.png"), "fell neuä.png");
        assert_eq!(unescaped("100%.png%2"), "100%.png%2");
        assert_eq!(
            data("data:image/png;base64,AAEC/w=="),
            Some(vec![0, 1, 2, 255])
        );
        assert_eq!(data("data:;base64,"), Some(Vec::new()));
        assert_eq!(data("data:image/png,AAEC"), None);
        assert_eq!(data("data:;base64,A*"), None);
    }

    #[test]
    fn a_rotation_goes_the_shorter_way_at_an_even_speed() {
        let quarter = std::f64::consts::FRAC_1_SQRT_2;
        let (a, b) = ([0.0, 0.0, 0.0, 1.0], [0.0, 0.0, -quarter, -quarter]);
        for t in [0.0, 0.25, 0.5, 1.0] {
            let [x, y, z, w] = around(a, b, t);
            let angle = t * std::f64::consts::FRAC_PI_4;
            assert!((z - angle.sin()).abs() < 1e-12 && (w - angle.cos()).abs() < 1e-12);
            assert_eq!([x, y], [0.0; 2]);
        }
        // Two that are the same have no way between them.
        assert_eq!(around(a, a, 0.5), a);
    }
}
