//! FBX, which ufbx reads. One is a centimetre in most of its files, and which way points up each says itself: ufbx turns
//! and measures them anew (MODEL-33 to MODEL-35).

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use fugator::figure::Corner;
use fugator::media::Lies;
use ufbx::{
    AllocatorOpts, AnimOpts, AnimRoot, AnimStack, CoordinateAxes, FileFormat, InheritModeHandling,
    ListOpt, LoadOpts, Matrix as Rows, Mesh, Node, PropOverrideDesc, SpaceConversion, StringOpt,
    Transform, Vec2, Vec3, Vec4,
};

use super::solid::{self, Matrix, Point, Stands};
use super::{
    Built, Knot, MOST, Material, Moves, NOWHERE, Named, Net, Path, Scene, beside, built, faceted,
    normal_of, pulled,
};

/// Only what the keys say, whatever a curve is to do beside them (MODEL-23): `TransformFlags::NO_EXTRAPOLATION`, as a number,
/// for the crate takes one and does not give the one of its own.
const BETWEEN_THE_KEYS: u32 = 0x80;
/// What moves a node.
const PLACE: &str = "Lcl Translation";
const TURN: &str = "Lcl Rotation";
const SIZE: &str = "Lcl Scaling";
/// How much memory ufbx takes at most for a file, and beside it while it reads.
const MOST_BYTES: usize = 1 << 32;

pub(super) fn read(bytes: &[u8], lies: &dyn Lies) -> Built {
    let limited = || AllocatorOpts {
        memory_limit: MOST_BYTES,
        ..Default::default()
    };
    let opts = LoadOpts {
        temp_allocator: limited(),
        result_allocator: limited(),
        file_format: FileFormat::Fbx,
        target_axes: CoordinateAxes::right_handed_y_up(),
        target_unit_meters: 1.0,
        space_conversion: SpaceConversion::ModifyGeometry,
        // A left-handed file does not arrive as its mirror image (MODEL-34).
        handedness_conversion_axis: ufbx::MirrorAxis::X,
        // A node is in the file or it is not (MODEL-13).
        inherit_mode_handling: InheritModeHandling::CompensateNoFallback,
        ..Default::default()
    };
    let scene = ufbx::load_memory(bytes, opts).map_err(|error| error.description.to_string())?;
    // The one at the top is none of the file.
    let mut order: Vec<(&Node, Option<usize>)> = Vec::new();
    let mut places = HashMap::new();
    let below = |node: &'_ Node| node.children.len();
    let mut waits: Vec<(&Node, Option<usize>)> = Vec::new();
    waits.extend(
        (0..below(&scene.root_node))
            .rev()
            .map(|k| (&scene.root_node.children[k], None)),
    );
    while let Some((node, parent)) = waits.pop() {
        let place = order.len();
        places.insert(node.element.typed_id, place);
        order.push((node, parent));
        waits.extend(
            (0..below(node))
                .rev()
                .map(|k| (&node.children[k], Some(place))),
        );
    }
    let mut grows = BTreeSet::new();
    let mut motions = Vec::new();
    for stack in &scene.anim_stacks {
        motions.extend(moves(&scene, stack, &order, &places, &mut grows)?);
    }
    let knots = order
        .iter()
        .enumerate()
        .map(|(place, (node, parent))| Knot {
            name: node.element.name.to_string(),
            parent: *parent,
            rest: stands(&node.local_transform),
            has_keys: grows.contains(&place),
        });
    let knots = knots.collect();
    let count: usize = order
        .iter()
        .filter_map(|of| of.0.mesh.as_ref())
        .map(|mesh| mesh.num_triangles)
        .sum();
    if count > MOST / 3 {
        return Err(format!("{count} triangles are more than the engine reads"));
    }
    let nets = order
        .iter()
        .enumerate()
        .filter_map(|(knot, (node, _))| net(node, knot, &places))
        .collect();
    let materials = scene.materials.iter().map(|material| {
        let (map, factor) = (&material.pbr.base_color, &material.pbr.base_factor);
        let picture = map.texture.as_ref().filter(|_| map.texture_enabled);
        let picture = picture.and_then(|texture| shown(texture));
        let [r, g, b] = match map.has_value {
            true => [map.value_vec4.x, map.value_vec4.y, map.value_vec4.z],
            false => [1.0; 3],
        };
        let factor = if factor.has_value {
            factor.value_vec4.x
        } else {
            1.0
        };
        Material {
            color: [r * factor, g * factor, b * factor, 1.0].map(|of| of as f32),
            // A picture takes the place of the colour.
            beneath: [factor, factor, factor, 1.0].map(|of| of as f32),
            picture: picture.map(|texture| texture.file_index as usize),
        }
    });
    let materials = materials.collect();
    let pictures = scene.texture_files.iter().map(|file| {
        let name = match file.relative_filename.is_empty() {
            true => file.filename.replace('\\', "/"),
            false => file.relative_filename.replace('\\', "/"),
        };
        let bytes = match file.content.is_empty() {
            false => Ok(file.content.to_vec()),
            // Where whoever made it had the picture seldom is where it lies now: then it lies beside the model.
            true => beside(lies, &name)
                .or_else(|_| beside(lies, name.rsplit('/').next().unwrap_or(&name))),
        };
        Named { name, bytes }
    });
    built(Scene {
        knots,
        motions,
        nets,
        materials,
        pictures: pictures.collect(),
        missed: Vec::new(),
    })
}

/// The picture that a texture shows, itself or as the first of those that it lays over one another; none where it names no
/// file.
fn shown(texture: &ufbx::Texture) -> Option<&ufbx::Texture> {
    let laid = texture.file_textures.iter().map(|of| &**of);
    std::iter::once(texture).chain(laid).find(|of| of.has_file)
}

/// A motion with its curves; none where it has no key.
fn moves<'s>(
    scene: &ufbx::Scene,
    stack: &'s AnimStack,
    order: &[(&'s Node, Option<usize>)],
    places: &HashMap<u32, usize>,
    grows: &mut BTreeSet<usize>,
) -> Result<Option<Moves<'s>>, String> {
    let by_element: HashMap<u32, usize> = order
        .iter()
        .map(|(node, _)| (node.element.element_id, places[&node.element.typed_id]))
        .collect();
    let mut span = (f64::INFINITY, f64::NEG_INFINITY);
    let mut moved = BTreeSet::new();
    let mut without_keys = BTreeSet::new();
    let mut with_keys = BTreeSet::new();
    for prop in stack
        .layers
        .iter()
        .flat_map(|layer| layer.anim_props.iter())
    {
        let curves = prop.anim_value.curves.iter().flatten();
        let mut has_keys = false;
        for curve in curves.filter(|curve| !curve.keyframes.is_empty()) {
            span = (span.0.min(curve.min_time), span.1.max(curve.max_time));
            has_keys = true;
        }
        let Some(&place) = by_element.get(&prop.element.element_id) else {
            continue;
        };
        let what = [PLACE, TURN, SIZE]
            .into_iter()
            .find(|&what| what == &*prop.prop_name);
        if has_keys {
            moved.insert(place);
            with_keys.extend(what.map(|what| (place, what)));
            if what == Some(SIZE) {
                grows.insert(place);
            }
        } else {
            without_keys.extend(what.map(|what| (place, what)));
        }
    }
    // What has no key stays as in the rest, also where the motion names a value for it without one.
    let stays = without_keys.difference(&with_keys).map(|&(place, what)| {
        let element = &order[place].0.element;
        let still = if what == SIZE { 1.0 } else { 0.0 };
        let [x, y, z] = element.props.find_prop(what).map_or([still; 3], |of| {
            [of.value_vec4.x, of.value_vec4.y, of.value_vec4.z]
        });
        PropOverrideDesc {
            element_id: element.element_id,
            prop_name: StringOpt::Ref(what),
            value: Vec4 { x, y, z, w: 0.0 },
            ..Default::default()
        }
    });
    let stays: Vec<_> = stays.collect();
    let anim: Option<Rc<AnimRoot>> = if stays.is_empty() {
        None
    } else {
        let layers: Vec<u32> = stack
            .layers
            .iter()
            .map(|layer| layer.element.typed_id)
            .collect();
        let opts = AnimOpts {
            layer_ids: ListOpt::Ref(&layers),
            prop_overrides: ListOpt::Ref(&stays),
            ..Default::default()
        };
        let anim = ufbx::create_anim(scene, opts);
        Some(Rc::new(
            anim.map_err(|error| error.description.to_string())?,
        ))
    };
    let moved = moved.into_iter().map(|place| {
        let node = order[place].0;
        let anim = anim.clone();
        let at = move |time| {
            stands(&ufbx::evaluate_transform_flags(
                anim.as_deref().map_or(&stack.anim, |of| of),
                node,
                time,
                BETWEEN_THE_KEYS,
            ))
        };
        (place, Box::new(at) as Path<'s>)
    });
    Ok((span.0 <= span.1).then(|| Moves {
        name: stack.element.name.to_string(),
        span,
        moved: moved.collect(),
    }))
}

/// The mesh of a node.
fn net(node: &Node, knot: usize, places: &HashMap<u32, usize>) -> Option<Net> {
    let mesh = node.mesh.as_ref()?;
    // The corners stand in the space of the node, also those that a skin moves.
    let into_the_node = rows(&node.geometry_to_node);
    let out_of_it = solid::undone(&into_the_node);
    let skin = mesh.skin_deformers.iter().next();
    let joint = |bone: Option<&Node>| places.get(&bone?.element.typed_id).copied();
    let clusters: Vec<Option<usize>> = skin.map_or(Vec::new(), |skin| {
        skin.clusters
            .iter()
            .map(|cluster| joint(cluster.bone_node.as_deref()))
            .collect()
    });
    let binds = skin.map(|skin| {
        let binds = skin
            .clusters
            .iter()
            .zip(&clusters)
            .filter_map(|(cluster, joint)| {
                let bind = rows(&cluster.geometry_to_bone);
                Some(((*joint)?, solid::after(&bind, &out_of_it?)))
            });
        binds.collect()
    });
    let pulls = |vertex: usize| {
        let of = skin.and_then(|skin| skin.vertices.get(vertex).map(|of| (skin, of)));
        let range = of.map(|(skin, of)| {
            let begin = of.weight_begin as usize;
            skin.weights
                .iter()
                .skip(begin)
                .take(of.num_weights as usize)
        });
        let clusters = &clusters;
        let weights = range.into_iter().flatten();
        weights.filter_map(move |of| Some((clusters[of.cluster_index as usize]?, of.weight)))
    };
    let is_mirrored = solid::volume(&into_the_node) < 0.0;
    // Which corner of the picture each shows hangs on the material.
    let materials = if node.materials.is_empty() {
        &mesh.materials
    } else {
        &node.materials
    };
    let shows: Vec<Shows> = (0..materials.len())
        .map(|k| Shows::of(mesh, &materials[k]))
        .collect();
    let without = Shows::plain(mesh);
    let mut triangles = Vec::with_capacity(mesh.num_triangles);
    let mut places = vec![0; mesh.max_face_triangles * 3];
    for (k, &face) in mesh.faces.iter().enumerate() {
        let many = mesh.triangulate_face(&mut places, face) as usize;
        let material = mesh.face_material.get(k).map(|&of| of as usize);
        let material = material.filter(|&of| of < materials.len());
        let shows = material.map_or(&without, |of| &shows[of]);
        for three in places[..3 * many].as_chunks::<3>().0 {
            let corner = |&place: &u32| {
                let place = place as usize;
                let normal = mesh
                    .vertex_normal
                    .exists
                    .then(|| point(mesh.vertex_normal[place]));
                let (joints, weights) = pulled(pulls(mesh.vertex_indices[place] as usize), knot);
                Corner {
                    pos: solid::placed(&into_the_node, point(mesh.vertex_position[place]))
                        .map(|of| of as f32),
                    normal: normal
                        .map_or(NOWHERE, |of| normal_of(solid::turned(&into_the_node, of))),
                    uv: shows.uv(place),
                    joints,
                    weights,
                }
            };
            let mut three = three.map(|place| corner(&place));
            if is_mirrored {
                three.swap(1, 2);
            }
            if !mesh.vertex_normal.exists {
                faceted(&mut three);
            }
            triangles.push((
                three,
                material.map(|of| materials[of].element.typed_id as usize),
            ));
        }
    }
    Some(Net {
        knot,
        skin: binds,
        triangles,
    })
}

/// Where the corners of a mesh lie on the picture of a material.
struct Shows<'s> {
    uvs: Option<&'s ufbx::VertexVec2>,
    /// Where the material moves the picture.
    moves: Option<Matrix>,
}

impl<'s> Shows<'s> {
    fn plain(mesh: &'s Mesh) -> Shows<'s> {
        Shows {
            uvs: mesh.vertex_uv.exists.then_some(&mesh.vertex_uv),
            moves: None,
        }
    }

    fn of(mesh: &'s Mesh, material: &ufbx::Material) -> Shows<'s> {
        let plain = Shows::plain(mesh);
        let texture = material
            .pbr
            .base_color
            .texture
            .as_ref()
            .and_then(|of| shown(of));
        let Some(texture) = texture else {
            return plain;
        };
        let mut sets = mesh.uv_sets.iter();
        let set = sets.find(|set| !texture.uv_set.is_empty() && *set.name == *texture.uv_set);
        Shows {
            uvs: set.map(|set| &set.vertex_uv).or(plain.uvs),
            moves: texture
                .has_uv_transform
                .then(|| rows(&texture.uv_to_texture)),
        }
    }

    /// FBX counts v from below (MODEL-37).
    fn uv(&self, place: usize) -> [f32; 2] {
        let Some(uvs) = self.uvs else {
            return [0.0; 2];
        };
        let Vec2 { x, y } = uvs[place];
        let [u, v, _] = self
            .moves
            .map_or([x, y, 0.0], |of| solid::placed(&of, [x, y, 0.0]));
        [u as f32, (1.0 - v) as f32]
    }
}

fn point(of: Vec3) -> Point {
    [of.x, of.y, of.z]
}

fn stands(of: &Transform) -> Stands {
    Stands {
        pos: point(of.translation),
        rot: [of.rotation.w, of.rotation.x, of.rotation.y, of.rotation.z],
        scales: point(of.scale),
    }
}

fn rows(of: &Rows) -> Matrix {
    [
        [of.m00, of.m01, of.m02, of.m03],
        [of.m10, of.m11, of.m12, of.m13],
        [of.m20, of.m21, of.m22, of.m23],
    ]
}
