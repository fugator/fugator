//! Figures out of model files. Each file is written here, glTF as text with its numbers beside it and FBX as text.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use fugator::figure::{Figure, Lie};
use fugator_media::Files;

use super::{Folder, opens};

/// A figure, and what of its file does not arrive as it stands there.
type Read = (Arc<Figure>, Vec<(String, String)>);

fn read(path: &Path) -> Result<Read, String> {
    let opened = opens(&Files::default(), "Model", path, &[], None)?;
    let figure = opened.medium.inside_a_model().unwrap();
    Ok((Arc::clone(figure), opened.unreadable))
}

/// The numbers of a glTF, and what the file says of them.
#[derive(Default)]
struct Numbers {
    bytes: Vec<u8>,
    views: Vec<String>,
    columns: Vec<String>,
}

impl Numbers {
    /// Adds a column whose elements have so many numbers, and says its number.
    fn column(&mut self, kind: &str, each: usize, component: u32, bytes: Vec<u8>) -> usize {
        let size = if component == 5126 { 4 } else { 1 };
        let (at, long) = (self.bytes.len(), bytes.len());
        let view = self.views.len();
        self.bytes.extend(bytes);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self.views.push(format!(
            r#"{{"buffer":0,"byteOffset":{at},"byteLength":{long}}}"#
        ));
        let count = long / size / each;
        self.columns.push(format!(
            r#"{{"bufferView":{view},"componentType":{component},"count":{count},"type":"{kind}"}}"#
        ));
        self.columns.len() - 1
    }

    fn floats(&mut self, kind: &str, each: usize, of: &[f32]) -> usize {
        let bytes = of.iter().flat_map(|of| of.to_le_bytes()).collect();
        self.column(kind, each, 5126, bytes)
    }

    /// The text of a file with these numbers in the file that it names so.
    fn gltf(&self, buffer: &str, rest: &str) -> String {
        let (views, columns) = (self.views.join(","), self.columns.join(","));
        let long = self.bytes.len();
        format!(
            r#"{{"asset":{{"version":"2.0"}},"buffers":[{{{buffer}"byteLength":{long}}}],
               "bufferViews":[{views}],"accessors":[{columns}],{rest}}}"#
        )
    }

    fn written(&self, folder: &Folder, rest: &str) -> std::path::PathBuf {
        fs::write(folder.0.join("the numbers.bin"), &self.bytes).unwrap();
        let path = folder.0.join("a.gltf");
        fs::write(&path, self.gltf(r#""uri":"the%20numbers.bin","#, rest)).unwrap();
        path
    }
}

fn is_near(a: &[f32], b: &[f32]) {
    let is_near = a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
    assert!(is_near && a.len() == b.len(), "{a:?} is not {b:?}");
}

const TRIANGLE: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

#[test]
fn a_figure_has_the_joints_of_the_scene_that_the_file_names() {
    // MODEL-13, MODEL-15, MODEL-16, MODEL-18, MODEL-19.
    let folder = Folder::new();
    let path = Numbers::default().written(
        &folder,
        r#""scene":1,"scenes":[{"nodes":[0]},{"nodes":[4,1,5]}],"nodes":[
            {"name":"another"},
            {"name":"arm","children":[3,2],"translation":[1,2,3],"scale":[1,2,4]},
            {"name":"hand","rotation":[0,0,-0.6,-0.8]},
            {},
            {"name":"arm","scale":[3,2,1]},
            {"name":"hidden","scale":[0,0,0]}]"#,
    );
    let (figure, missed) = read(&path).unwrap();
    let names: Vec<_> = figure.joints.iter().map(|of| of.name.as_str()).collect();
    assert_eq!(names, ["arm", "arm", "", "hand", "hidden"]);
    let parents: Vec<_> = figure.joints.iter().map(|of| of.parent).collect();
    assert_eq!(parents, [-1, -1, 1, 1, -1]);
    is_near(&figure.joints[1].rest.pos, &[1.0, 2.0, 3.0]);
    is_near(&figure.joints[3].rest.rot, &[0.8, 0.0, 0.0, 0.6]);
    is_near(
        &[0, 1, 4].map(|k| figure.joints[k].rest.scale),
        &[1.0, 2.0, 0.0],
    );
    // What does not arrive as it stands in the file is told.
    assert_eq!(missed.len(), 1);
    assert_eq!(missed[0].0, "arm");
}

#[test]
fn a_motion_has_sixty_postures_a_second() {
    // MODEL-20 to MODEL-26.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let times = of.floats("SCALAR", 1, &[1.0, 1.5, 2.0]);
    let places = of.floats("VEC3", 3, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 4.0, 0.0]);
    let early = of.floats("SCALAR", 1, &[1.25, 1.5]);
    let sizes = of.floats("VEC3", 3, &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0]);
    let turned = of.floats(
        "VEC4",
        4,
        &[0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    );
    let path = of.written(
        &folder,
        &format!(
            r#""scenes":[{{"nodes":[0,1,2]}}],"nodes":[{{"name":"a"}},{{"name":"b","translation":[5,5,5]}},{{"name":"c"}}],
            "animations":[{{"name":"none","channels":[],"samplers":[]}},{{"name":"goes",
              "samplers":[{{"input":{times},"output":{places}}},{{"input":{early},"output":{sizes},"interpolation":"STEP"}},
                          {{"input":{times},"output":{turned}}}],
              "channels":[{{"sampler":0,"target":{{"node":0,"path":"translation"}}}},
                          {{"sampler":1,"target":{{"node":0,"path":"scale"}}}},
                          {{"sampler":2,"target":{{"node":2,"path":"rotation"}}}}]}}]"#
        ),
    );
    let (figure, _) = read(&path).unwrap();
    let [motion] = &figure.motions[..] else {
        panic!("{} motions", figure.motions.len())
    };
    assert_eq!(motion.name, "goes");
    let postures: Vec<&[Lie]> = motion.poses.chunks(3).collect();
    assert_eq!(postures.len(), 61);
    is_near(&postures[0][0].pos, &[0.0; 3]);
    is_near(&postures[15][0].pos, &[0.5, 0.0, 0.0]);
    is_near(&postures[45][0].pos, &[1.0, 2.0, 0.0]);
    is_near(&postures[60][0].pos, &[1.0, 4.0, 0.0]);
    let sizes = [0, 29, 30, 60].map(|n| postures[n][0].scale);
    is_near(&sizes, &[1.0, 1.0, 2.0, 2.0]);
    let before = std::iter::once(&figure.joints[2].rest).chain(postures.iter().map(|of| &of[2]));
    for (a, b) in before.zip(postures.iter().map(|of| &of[2])) {
        let along: f32 = a.rot.iter().zip(b.rot).map(|(a, b)| a * b).sum();
        assert!(along >= 0.0);
        is_near(&[b.rot.iter().map(|of| of * of).sum()], &[1.0]);
    }
    assert!(postures.iter().all(|of| of[1] == figure.joints[1].rest));
}

#[test]
fn a_part_is_what_has_one_material_at_one_node() {
    // MODEL-14, MODEL-27, MODEL-29, MODEL-30, MODEL-32, MODEL-37, MODEL-38.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &TRIANGLE);
    let uvs = of.floats("VEC2", 2, &[0.0, 0.0, 1.0, 0.0, 0.25, 0.75]);
    let normals = of.floats("VEC3", 3, &[0.0, 3.0, 0.0, 0.0, 3.0, 0.0, 0.0, 3.0, 0.0]);
    image::RgbImage::from_pixel(3, 2, image::Rgb([255, 0, 0]))
        .save(folder.0.join("red.png"))
        .unwrap();
    let path = of.written(
        &folder,
        &format!(
            r#""scenes":[{{"nodes":[0,1]}}],"nodes":[{{}},{{"mesh":0}}],
            "images":[{{"uri":"missing.png"}},{{"uri":"unused.png"}},{{"uri":"red.png"}}],
            "textures":[{{"source":0}},{{"source":1}},{{"source":2}}],
            "materials":[{{"pbrMetallicRoughness":{{"baseColorFactor":[0.5,0.25,1,1],"baseColorTexture":{{"index":2}}}}}},
                         {{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}},"normalTexture":{{"index":1}}}}],
            "meshes":[{{"primitives":[
               {{"attributes":{{"POSITION":{corners},"TEXCOORD_0":{uvs}}},"material":0}},
               {{"attributes":{{"POSITION":{corners}}},"material":1}},
               {{"attributes":{{"POSITION":{corners},"NORMAL":{normals}}},"material":0}},
               {{"attributes":{{"POSITION":{corners}}}}}]}}]"#
        ),
    );
    let (figure, missed) = read(&path).unwrap();
    let counts: Vec<_> = figure.parts.iter().map(|part| part.corners.len()).collect();
    assert_eq!(counts, [6, 3, 3]);
    assert_eq!(figure.images.len(), 1);
    assert_eq!(figure.images[0].size(), [3, 2]);
    let shown: Vec<_> = figure.parts.iter().map(|part| part.image).collect();
    assert_eq!(shown, [0, -1, -1]);
    is_near(&figure.parts[0].color, &[0.5, 0.25, 1.0, 1.0]);
    is_near(&figure.parts[2].color, &[1.0; 4]);
    let corners = &figure.parts[0].corners;
    is_near(&corners[2].uv, &[0.25, 0.75]);
    is_near(&corners[5].uv, &[0.0; 2]);
    is_near(&corners[0].normal, &[0.0, 0.0, 1.0]);
    is_near(&corners[3].normal, &[0.0, 1.0, 0.0]);
    assert!(
        corners
            .iter()
            .all(|of| of.joints[0] == 1 && of.weights == [1.0, 0.0, 0.0, 0.0])
    );
    assert_eq!(missed.len(), 1, "{missed:?}");
    assert_eq!(missed[0].0, "missing.png");
}

#[test]
fn the_four_that_pull_most_move_a_corner() {
    // MODEL-28, MODEL-31, MODEL-36.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &TRIANGLE);
    let first = of.column("VEC4", 4, 5121, vec![0, 1, 2, 3, 1, 1, 0, 0, 0, 0, 0, 0]);
    let second = of.column("VEC4", 4, 5121, vec![4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let weights = of.floats(
        "VEC4",
        4,
        &[
            0.1, 0.3, 0.05, 0.3, 0.5, 0.25, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0,
        ],
    );
    let more = of.floats(
        "VEC4",
        4,
        &[0.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    // Each stands 1 lower than the one before, and the last is not named.
    let undone = (0..5).flat_map(|k| {
        let mut matrix = [0.0; 16];
        [matrix[0], matrix[5], matrix[10], matrix[15]] = [1.0; 4];
        matrix[13] = k as f32;
        matrix
    });
    let binds = of.floats("MAT4", 16, &undone.collect::<Vec<f32>>());
    let nodes = (0..6).map(|k| format!(r#"{{"translation":[0,{},0]}}"#, -k));
    let nodes = nodes.collect::<Vec<_>>().join(",");
    let path = of.written(
        &folder,
        &format!(
            r#""scenes":[{{"nodes":[0,1,2,3,4,5,6]}}],"nodes":[{nodes},{{"mesh":0,"skin":0,"translation":[9,9,9]}}],
            "skins":[{{"joints":[0,1,2,3,4],"inverseBindMatrices":{binds}}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":{corners},"JOINTS_0":{first},"WEIGHTS_0":{weights},
                "JOINTS_1":{second},"WEIGHTS_1":{more}}}}}]}}]"#
        ),
    );
    let (figure, _) = read(&path).unwrap();
    let [part] = &figure.parts[..] else {
        panic!("{} parts", figure.parts.len())
    };
    assert_eq!(part.bind.len(), 7);
    is_near(&part.bind[3].pos, &[0.0, 3.0, 0.0]);
    assert_eq!([part.bind[5], part.bind[6]], [Lie::NONE; 2]);
    assert_eq!(part.corners[0].joints, [1, 3, 4, 0]);
    is_near(
        &part.corners[0].weights,
        &[0.3, 0.3, 0.25, 0.1].map(|of| of / 0.95),
    );
    assert_eq!(part.corners[1].joints, [1, 0, 0, 0]);
    is_near(&part.corners[1].weights, &[0.75, 0.25, 0.0, 0.0]);
    assert_eq!(part.corners[2].joints[0], 6);
    // At rest each stands where the file has it.
    for corner in &part.corners[..2] {
        let mut y = 0.0;
        for (&joint, weight) in corner.joints.iter().zip(corner.weights) {
            let up = figure.joints[joint as usize].rest.pos[1] + part.bind[joint as usize].pos[1];
            y += weight * (up + corner.pos[1]);
        }
        is_near(&[y], &corner.pos[1..2]);
    }
}

#[test]
fn both_ways_to_write_a_gltf_give_the_same() {
    // MODEL-02.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &TRIANGLE);
    let rest = format!(
        r#""scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{corners}}}}}]}}]"#
    );
    let (one, _) = read(&of.written(&folder, &rest)).unwrap();
    let mut text = of.gltf("", &rest).into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut bytes = b"glTF\x02\0\0\0".to_vec();
    bytes.extend((28 + text.len() as u32 + of.bytes.len() as u32).to_le_bytes());
    for (kind, chunk) in [(b"JSON", &text), (b"BIN\0", &of.bytes)] {
        bytes.extend((chunk.len() as u32).to_le_bytes());
        bytes.extend(kind);
        bytes.extend(chunk);
    }
    let path = folder.0.join("A.GLB");
    fs::write(&path, &bytes).unwrap();
    assert!(*read(&path).unwrap().0 == *one);
    // However much of it is missing, it says so and breaks off nowhere.
    for long in 0..bytes.len() {
        fs::write(&path, &bytes[..long]).unwrap();
        assert!(read(&path).is_err(), "{long} bytes");
    }
}

#[test]
fn what_is_no_figure_says_why() {
    // MODEL-05, MODEL-06.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &[f32::NAN; 9]);
    let mesh = |column: usize| {
        format!(
            r#""scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{column}}}}}]}}]"#
        )
    };
    for rest in [
        mesh(corners),
        mesh(7),
        r#""scenes":[{"nodes":[3]}]"#.to_string(),
        r#""scenes":[{"nodes":[0]}],"nodes":[{"children":[0]}]"#.to_string(),
        r#""extensionsRequired":["KHR_nobody_knows"]"#.to_string(),
    ] {
        assert!(read(&of.written(&folder, &rest)).is_err(), "{rest}");
    }
    let path = of.written(&folder, r#""scenes":[]"#);
    fs::remove_file(folder.0.join("the numbers.bin")).unwrap();
    assert!(read(&path).is_err());
    for (name, bytes) in [
        ("a.gltf", "{}"),
        ("a.glb", ""),
        ("a.fbx", "nothing"),
        ("a.fbx", ""),
    ] {
        fs::write(folder.0.join(name), bytes).unwrap();
        assert!(read(&folder.0.join(name)).is_err(), "{name}");
    }
}

/// An FBX as text: a bone with another at it, a triangle that both move, and a motion of the first. These axes, each with
/// its sign, point to the right, up and to the front, and a unit has so many centimetres.
fn fbx([right, up, front]: [(usize, i8); 3], unit: f64) -> String {
    const SECOND: i64 = 46_186_158_000;
    let matrix = |x: f64, y: f64| format!("1,0,0,0,0,1,0,0,0,0,1,0,{x},{y},0,1");
    let model = |id: u32, name: &str, kind: &str, y: f64| {
        format!(
            "Model: {id}, \"Model::{name}\", \"{kind}\" {{ Version: 232\n Properties70: {{\n P: \"Lcl Translation\", \"Lcl Translation\", \"\", \"A\",0,{y},0\n }}\n }}\n"
        )
    };
    let cluster = |id: u32, corners: &str, weights: &str, y: f64| {
        let count = corners.split(',').count();
        let (moves, stands) = (matrix(0.0, -y), matrix(0.0, y));
        format!(
            "Deformer: {id}, \"SubDeformer::\", \"Cluster\" {{ Version: 100\n Indexes: *{count} {{ a: {corners} }}\n Weights: *{count} {{ a: {weights} }}\n Transform: *16 {{ a: {moves} }}\n TransformLink: *16 {{ a: {stands} }}\n }}\n"
        )
    };
    let models = [
        model(1, "hip", "LimbNode", 100.0),
        model(2, "knee", "LimbNode", -50.0),
        model(3, "skin", "Mesh", 0.0),
    ]
    .concat();
    let clusters = [
        cluster(11, "0,1", "1,0.25", 100.0),
        cluster(12, "1", "0.75", 50.0),
    ]
    .concat();
    let end = SECOND / 2;
    let axes = format!(
        "P: \"UpAxis\", \"int\", \"Integer\", \"\",{}\n P: \"UpAxisSign\", \"int\", \"Integer\", \"\",{}\n P: \"FrontAxis\", \"int\", \"Integer\", \"\",{}\n P: \"FrontAxisSign\", \"int\", \"Integer\", \"\",{}\n P: \"CoordAxis\", \"int\", \"Integer\", \"\",{}\n P: \"CoordAxisSign\", \"int\", \"Integer\", \"\",{}\n P: \"UnitScaleFactor\", \"double\", \"Number\", \"\",{unit}",
        up.0, up.1, front.0, front.1, right.0, right.1
    );
    let links: String = [
        "\"OO\",1,0",
        "\"OO\",2,1",
        "\"OO\",3,0",
        "\"OO\",4,3",
        "\"OO\",5,3",
        "\"OO\",10,4",
        "\"OO\",11,10",
        "\"OO\",12,10",
        "\"OO\",1,11",
        "\"OO\",2,12",
        "\"OO\",21,20",
        "\"OO\",22,21",
        "\"OP\",22,1, \"Lcl Translation\"",
        "\"OP\",23,22, \"d|X\"",
    ]
    .iter()
    .map(|link| format!(" C: {link}\n"))
    .collect();
    format!(
        "; FBX 7.4.0 project file
FBXHeaderExtension: {{ FBXHeaderVersion: 1003\n FBXVersion: 7400\n }}
GlobalSettings: {{ Version: 1000\n Properties70: {{\n {axes}\n }}\n }}
Objects: {{
{models}
Geometry: 4, \"Geometry::\", \"Mesh\" {{
 Vertices: *9 {{ a: 0,100,0,10,0,0,0,0,30 }}
 PolygonVertexIndex: *3 {{ a: 0,1,-3 }}
 LayerElementUV: 0 {{ Version: 101\n Name: \"map\"\n MappingInformationType: \"ByPolygonVertex\"\n ReferenceInformationType: \"Direct\"\n UV: *6 {{ a: 0,0,1,0.25,0,1 }}\n }}
 LayerElementMaterial: 0 {{ Version: 101\n Name: \"\"\n MappingInformationType: \"AllSame\"\n ReferenceInformationType: \"IndexToDirect\"\n Materials: *1 {{ a: 0 }}\n }}
 Layer: 0 {{ Version: 100\n LayerElement: {{ Type: \"LayerElementUV\"\n TypedIndex: 0\n }}\n LayerElement: {{ Type: \"LayerElementMaterial\"\n TypedIndex: 0\n }}\n }}
 }}
Material: 5, \"Material::red\", \"\" {{ Version: 102\n ShadingModel: \"lambert\"\n Properties70: {{\n P: \"DiffuseColor\", \"Color\", \"\", \"A\",0.8,0.2,0.1\n }}\n }}
Deformer: 10, \"Deformer::\", \"Skin\" {{ Version: 101\n }}
{clusters}
AnimationStack: 20, \"AnimStack::sways\", \"\" {{ }}
AnimationLayer: 21, \"AnimLayer::\", \"\" {{ }}
AnimationCurveNode: 22, \"AnimCurveNode::T\", \"\" {{ Properties70: {{\n P: \"d|X\", \"Number\", \"\", \"A\",0\n P: \"d|Y\", \"Number\", \"\", \"A\",100\n P: \"d|Z\", \"Number\", \"\", \"A\",0\n }}\n }}
AnimationCurve: 23, \"AnimCurve::\", \"\" {{ KeyVer: 4008\n KeyTime: *2 {{ a: 0,{end} }}\n KeyValueFloat: *2 {{ a: 0,20 }}\n KeyAttrFlags: *1 {{ a: 4 }}\n KeyAttrDataFloat: *4 {{ a: 0,0,0,0 }}\n KeyAttrRefCount: *1 {{ a: 2 }}\n }}
}}
Connections: {{
{links}}}
"
    )
}

/// Where the corners of the first part stand, and what each has there as the lies of the joints say it.
fn stand(figure: &Figure, lies: &[Lie]) -> Vec<[f32; 3]> {
    let place = |of: &Lie, pos: [f32; 3]| {
        let [w, x, y, z] = of.rot;
        let cross = |a: [f32; 3], b: [f32; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let pos = pos.map(|of_an_axis| of_an_axis * of.scale);
        let once = cross([x, y, z], pos);
        let twice = cross([x, y, z], once);
        std::array::from_fn(|k| pos[k] + 2.0 * (w * once[k] + twice[k]) + of.pos[k])
    };
    let part = &figure.parts[0];
    let corners = part.corners.iter().map(|corner| {
        let mut sum = [0.0; 3];
        for (&joint, weight) in corner.joints.iter().zip(corner.weights) {
            let mut at = place(&part.bind[joint as usize], corner.pos);
            let mut joint = joint;
            while joint >= 0 {
                at = place(&lies[joint as usize], at);
                joint = figure.joints[joint as usize].parent;
            }
            sum = std::array::from_fn(|k| sum[k] + weight * at[k]);
        }
        sum
    });
    corners.collect()
}

#[test]
fn an_fbx_arrives_in_metres_with_its_joints_and_its_motion() {
    // MODEL-13 to MODEL-17, MODEL-20 to MODEL-25, MODEL-27 to MODEL-29, MODEL-31, MODEL-33, MODEL-36 to MODEL-38.
    let folder = Folder::new();
    let path = folder.0.join("a.fbx");
    fs::write(&path, fbx([(0, 1), (1, 1), (2, 1)], 1.0)).unwrap();
    let (figure, missed) = read(&path).unwrap();
    assert_eq!(missed, []);
    let joints: Vec<_> = figure
        .joints
        .iter()
        .map(|of| (of.name.as_str(), of.parent))
        .collect();
    assert_eq!(joints, [("hip", -1), ("knee", 0), ("skin", -1)]);
    is_near(&figure.joints[0].rest.pos, &[0.0, 1.0, 0.0]);
    is_near(&figure.joints[1].rest.pos, &[0.0, -0.5, 0.0]);
    is_near(
        &figure
            .joints
            .iter()
            .map(|of| of.rest.scale)
            .collect::<Vec<_>>(),
        &[1.0; 3],
    );

    let part = &figure.parts[0];
    is_near(&part.color, &[0.8, 0.2, 0.1, 1.0]);
    assert_eq!(part.image, -1);
    is_near(&part.corners[1].uv, &[1.0, 0.75]);
    assert_eq!(part.corners[1].joints[..2], [1, 0]);
    is_near(&part.corners[1].weights, &[0.75, 0.25, 0.0, 0.0]);
    assert_eq!(part.corners[2].joints[0], 2);

    let rests: Vec<Lie> = figure.joints.iter().map(|of| of.rest).collect();
    let at_rest = stand(&figure, &rests);
    is_near(
        at_rest.as_flattened(),
        &[0.0, 1.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.3],
    );
    let motion = &figure.motions[0];
    assert_eq!(motion.name, "sways");
    let postures: Vec<&[Lie]> = motion.poses.chunks(3).collect();
    assert_eq!(postures.len(), 31);
    is_near(&postures[15][0].pos, &[0.1, 1.0, 0.0]);
    // What hangs at the joint goes with it, and what hangs at none stays.
    let moved = stand(&figure, postures[30]);
    is_near(
        moved.as_flattened(),
        &[0.2, 1.0, 0.0, 0.3, 0.0, 0.0, 0.0, 0.0, 0.3],
    );
}

#[test]
fn an_fbx_stands_upright_whatever_points_up_in_it() {
    // MODEL-33 to MODEL-35.
    let folder = Folder::new();
    let path = folder.0.join("a.fbx");
    // With z up the way to the front is -y.
    fs::write(&path, fbx([(0, 1), (2, 1), (1, -1)], 100.0)).unwrap();
    let (figure, _) = read(&path).unwrap();
    let rests: Vec<Lie> = figure.joints.iter().map(|of| of.rest).collect();
    let corners = stand(&figure, &rests);
    is_near(
        corners.as_flattened(),
        &[0.0, 0.0, -100.0, 10.0, 0.0, 0.0, 0.0, 30.0, 0.0],
    );
}

#[test]
fn an_fbx_stands_upright_and_faces_the_front_in_every_space() {
    // MODEL-34 and MODEL-35, right-handed and left-handed.
    let folder = Folder::new();
    let path = folder.0.join("a.fbx");
    let of_the_file = |motion: f32| {
        [
            [motion, 100.0, 0.0],
            [10.0 + motion, 0.0, 0.0],
            [0.0, 0.0, 30.0],
        ]
    };
    for axes in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for signs in 0..8 {
            let axes: [(usize, i8); 3] =
                std::array::from_fn(|k| (axes[k], if signs >> k & 1 == 0 { 1 } else { -1 }));
            fs::write(&path, fbx(axes, 100.0)).unwrap();
            let (figure, _) = read(&path).unwrap();
            let rests: Vec<Lie> = figure.joints.iter().map(|of| of.rest).collect();
            let last = figure.motions[0].poses.chunks(3).next_back().unwrap();
            for (lies, moved) in [(&rests[..], 0.0), (last, 20.0)] {
                let mut expected = of_the_file(moved)
                    .map(|corner| axes.map(|(axis, sign)| corner[axis] * f32::from(sign)));
                let mut stands: Vec<[f32; 3]> = stand(&figure, lies)
                    .iter()
                    .map(|corner| corner.map(|of| of.round() + 0.0))
                    .collect();
                // In a left-handed space the corners run the other way.
                stands.sort_by(|a, b| a.partial_cmp(b).unwrap());
                expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
                is_near(stands.as_flattened(), expected.as_flattened());
            }
        }
    }
}

#[test]
fn a_file_that_names_more_than_there_is_ends_nothing() {
    // MODEL-04 needs an answer, and what ends the program gives none.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &TRIANGLE);
    let nodes = |many: usize| {
        let all: Vec<String> = (0..many).map(|k| k.to_string()).collect();
        let mesh = vec![r#"{"mesh":0}"#; many].join(",");
        format!(
            r#""scenes":[{{"nodes":[{}]}}],"nodes":[{mesh}]"#,
            all.join(",")
        )
    };
    let meshes = |more: &str| {
        format!(r#""meshes":[{{"primitives":[{{"attributes":{{"POSITION":{corners}}}{more}}}]}}]"#)
    };
    let path = of.written(&folder, &format!("{},{}", nodes(1), meshes("")));
    assert!(read(&path).is_ok());
    let text = fs::read_to_string(&path).unwrap();
    for (was, is) in [
        (r#""count":3"#, r#""count":1000000000000"#),
        (r#""count":3"#, r#""count":600000000000000"#),
        (r#""byteLength":36}"#, r#""byteLength":36,"byteStride":0}"#),
        (r#""count":3"#, r#""count":300000000"#),
    ] {
        assert!(text.contains(was));
        fs::write(&path, text.replace(was, is)).unwrap();
        assert!(read(&path).is_err(), "{is}");
    }
    // Many nodes, each with a part and with a lie of every joint for it; and one mesh at many of them.
    let path = of.written(&folder, &format!("{},{}", nodes(3000), meshes("")));
    assert!(read(&path).is_err_and(|reason| reason.contains("parts")));
    let places = of.column("SCALAR", 1, 5121, [0, 1, 2].repeat(2000));
    let more = format!(r#","indices":{places}"#);
    let path = of.written(&folder, &format!("{},{}", nodes(2000), meshes(&more)));
    assert!(read(&path).is_err_and(|reason| reason.contains("triangles")));
}

#[test]
fn a_motion_whose_keys_change_no_size_leaves_it_in_the_corners() {
    // MODEL-18.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &TRIANGLE);
    let times = of.floats("SCALAR", 1, &[0.0, 0.1]);
    for (last, scale, right) in [(2.0, 1.0, 2.0), (4.0, 2.0f32.cbrt(), 1.0)] {
        let sizes = of.floats("VEC3", 3, &[2.0, 1.0, 1.0, last, 1.0, 1.0]);
        let path = of.written(
            &folder,
            &format!(
                r#""scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"scale":[2,1,1]}}],
                "meshes":[{{"primitives":[{{"attributes":{{"POSITION":{corners}}}}}]}}],
                "animations":[{{"samplers":[{{"input":{times},"output":{sizes}}}],
                  "channels":[{{"sampler":0,"target":{{"node":0,"path":"scale"}}}}]}}]"#
            ),
        );
        let (figure, _) = read(&path).unwrap();
        is_near(&[figure.joints[0].rest.scale], &[scale]);
        is_near(&[figure.motions[0].poses[0].scale], &[scale]);
        is_near(&figure.parts[0].corners[1].pos, &[right, 0.0, 0.0]);
    }
}

#[test]
fn a_motion_of_no_joint_has_its_postures() {
    // MODEL-13, MODEL-22.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let times = of.floats("SCALAR", 1, &[0.0, 1.0]);
    let places = of.floats("VEC3", 3, &[0.0; 6]);
    let path = of.written(
        &folder,
        &format!(
            r#""nodes":[{{}}],"animations":[{{"samplers":[{{"input":{times},"output":{places}}}],
              "channels":[{{"sampler":0,"target":{{"node":0,"path":"translation"}}}}]}}]"#
        ),
    );
    let (figure, _) = read(&path).unwrap();
    assert_eq!(figure.joints, []);
    assert_eq!(figure.motions[0].postures, 61);
}

#[test]
fn a_normal_survives_a_mirror_and_a_flat_size() {
    // MODEL-38, MODEL-42, MODEL-45.
    let folder = Folder::new();
    let mut of = Numbers::default();
    let corners = of.floats("VEC3", 3, &[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    let none = of.floats("VEC3", 3, &[0.0; 9]);
    let right = of.floats("VEC3", 3, &[1.0, 0.0, 0.0].repeat(3));
    for (normals, scale, expected) in [
        (none, "1,1,-1", [0.0, 0.0, 1.0]),
        (right, "0,1,1", [1.0, 0.0, 0.0]),
        (right, "1,1,-1", [1.0, 0.0, 0.0]),
        (right, "-1,1,1", [-1.0, 0.0, 0.0]),
    ] {
        let path = of.written(
            &folder,
            &format!(
                r#""scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"scale":[{scale}]}}],
                "meshes":[{{"primitives":[{{"attributes":{{"POSITION":{corners},"NORMAL":{normals}}}}}]}}]"#
            ),
        );
        let (figure, _) = read(&path).unwrap();
        for corner in &figure.parts[0].corners {
            is_near(&corner.normal, &expected);
        }
    }
}

/// The FBX of [`fbx`] with something in it changed.
fn changed(folder: &Folder, changes: &[(&str, &str)]) -> Read {
    let mut text = fbx([(0, 1), (1, 1), (2, 1)], 100.0);
    for (was, is) in changes {
        assert!(text.contains(was), "{was}");
        text = text.replacen(was, is, 1);
    }
    let path = folder.0.join("a.fbx");
    fs::write(&path, text).unwrap();
    read(&path).unwrap()
}

#[test]
fn an_fbx_moves_only_by_its_keys() {
    // MODEL-23: a curve that goes on behind its last key, and a value without a key.
    let folder = Folder::new();
    let (figure, _) = changed(
        &folder,
        &[
            // Another curve goes on for a second.
            (
                "KeyAttrRefCount: *1 { a: 2 }\n",
                "KeyAttrRefCount: *1 { a: 2 }\n Post-Extrapolation: {\n  Type: R\n  Repetition: -1\n }\n",
            ),
            (
                "Connections: {\n",
                "Connections: {\n C: \"OO\",24,21\n C: \"OP\",24,2, \"Lcl Translation\"\n C: \"OP\",25,24, \"d|X\"\n C: \"OO\",26,21\n C: \"OP\",26,1, \"Lcl Rotation\"\n",
            ),
            (
                "AnimationCurve: 23,",
                "AnimationCurveNode: 24, \"AnimCurveNode::T\", \"\" { }\nAnimationCurveNode: 26, \"AnimCurveNode::R\", \"\" { Properties70: {\n P: \"d|X\", \"Number\", \"\", \"A\",0\n P: \"d|Y\", \"Number\", \"\", \"A\",0\n P: \"d|Z\", \"Number\", \"\", \"A\",0\n }\n }\nAnimationCurve: 25, \"AnimCurve::\", \"\" { KeyVer: 4008\n KeyTime: *2 { a: 0,46186158000 }\n KeyValueFloat: *2 { a: 0,1 }\n KeyAttrFlags: *1 { a: 4 }\n KeyAttrDataFloat: *4 { a: 0,0,0,0 }\n KeyAttrRefCount: *1 { a: 2 }\n }\nAnimationCurve: 23,",
            ),
            (
                "\"A\",0,100,0\n",
                "\"A\",0,100,0\n P: \"Lcl Rotation\", \"Lcl Rotation\", \"\", \"A\",0,0,90\n",
            ),
        ],
    );
    let postures: Vec<&[Lie]> = figure.motions[0].poses.chunks(3).collect();
    assert_eq!(postures.len(), 61);
    let half = std::f32::consts::FRAC_1_SQRT_2;
    for (n, posture) in postures.iter().enumerate() {
        let x = 20.0 * (n as f32 / 30.0).min(1.0);
        assert!(
            (posture[0].pos[0] - x).abs() < 1e-3,
            "{n}: {:?}",
            posture[0]
        );
        is_near(&posture[0].rot, &[half, 0.0, 0.0, half]);
    }
}

#[test]
fn an_fbx_shows_its_colour_where_its_picture_is_missing() {
    // MODEL-29, MODEL-30.
    let folder = Folder::new();
    image::RgbImage::from_pixel(2, 2, image::Rgb([255, 0, 0]))
        .save(folder.0.join("there.png"))
        .unwrap();
    for (name, image, color, many) in [
        ("missing.png", -1, [0.8, 0.2, 0.1, 1.0], 1),
        ("there.png", 0, [1.0; 4], 0),
        ("", -1, [0.8, 0.2, 0.1, 1.0], 0),
    ] {
        let texture = format!(
            "Texture: 6, \"Texture::t\", \"\" {{ Type: \"TextureVideoClip\"\n Version: 202\n FileName: \"{name}\"\n RelativeFilename: \"{name}\"\n }}\nDeformer: 10,"
        );
        let (figure, missed) = changed(
            &folder,
            &[
                ("Deformer: 10,", &texture),
                (
                    "Connections: {\n",
                    "Connections: {\n C: \"OP\",6,5, \"DiffuseColor\"\n",
                ),
            ],
        );
        let part = &figure.parts[0];
        assert_eq!((part.image, missed.len()), (image, many), "{name}");
        is_near(&part.color, &color);
    }
}

#[test]
fn an_fbx_that_is_stretched_stays_so_where_its_keys_say_the_same() {
    // MODEL-18, and MODEL-45 in a mirror image.
    let folder = Folder::new();
    let skin = "\"Model::skin\", \"Mesh\" { Version: 232\n Properties70: {\n";
    let curves = |last: f64| {
        format!(
            "AnimationCurveNode: 24, \"AnimCurveNode::S\", \"\" {{ Properties70: {{\n P: \"d|X\", \"Number\", \"\", \"A\",-2\n P: \"d|Y\", \"Number\", \"\", \"A\",1\n P: \"d|Z\", \"Number\", \"\", \"A\",1\n }}\n }}\nAnimationCurve: 25, \"AnimCurve::\", \"\" {{ KeyVer: 4008\n KeyTime: *2 {{ a: 0,4618615800 }}\n KeyValueFloat: *2 {{ a: -2,{last} }}\n KeyAttrFlags: *1 {{ a: 4 }}\n KeyAttrDataFloat: *4 {{ a: 0,0,0,0 }}\n KeyAttrRefCount: *1 {{ a: 2 }}\n }}\nAnimationCurve: 23,"
        )
    };
    for (last, scale, right) in [(-2.0, 1.0, -20.0), (-4.0, 2.0f32.cbrt(), 10.0)] {
        let (figure, _) = changed(
            &folder,
            &[
                (
                    skin,
                    &format!("{skin} P: \"Lcl Scaling\", \"Lcl Scaling\", \"\", \"A\",-2,1,1\n"),
                ),
                ("AnimationCurve: 23,", &curves(last)),
                // Without the skin the part hangs at its node.
                (" C: \"OO\",10,4\n", ""),
                (
                    "Connections: {\n",
                    "Connections: {\n C: \"OO\",24,21\n C: \"OP\",24,3, \"Lcl Scaling\"\n C: \"OP\",25,24, \"d|X\"\n",
                ),
            ],
        );
        is_near(&[figure.joints[2].rest.scale], &[scale]);
        let corners = &figure.parts[0].corners;
        let place = corners.iter().position(|of| of.pos[0].abs() > 1.0);
        let place = place.unwrap();
        is_near(&corners[place].pos, &[right, 0.0, 0.0]);
        // The second of the file; in a mirror image the corners run the other way.
        assert_eq!(place, if last == -2.0 { 2 } else { 1 });
    }
}
