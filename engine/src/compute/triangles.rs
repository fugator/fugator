//! What `draw` draws (`77-draw`): the triangles of a mesh, once for each instance (DRAW-26, DRAW-29).

use super::fragment::{Hits, Learns};
use super::vertex::{between, components_of, numbers, places};
use crate::column::Data;
use crate::draw::{self, Band, Hit, Rays, Shape, Triangle};
use crate::drawing::Corners;
use crate::scope::Says;

/// The slots, in the order in which one needs what the others give; last that of a pixel.
pub(super) const SLOTS: [Says; 3] = [Says::Order, Says::Vertex, Says::Fragment];

/// The corners and the instances of some hits.
type OfHits = (Vec<(usize, [f32; 3])>, Vec<usize>);

/// So many triangles are worth a thread.
const FOR_A_THREAD: usize = 256;

#[derive(Clone)]
pub(super) struct Triangles {
    /// The instances in the order in which they are drawn, and how many they are.
    instances: Data,
    count: usize,
    /// The vertices of the mesh, and after `:vertex` those of one instance after the other.
    vertices: Data,
    of_each: usize,
    /// Those of the mesh on the CPU, where a device has them, too.
    mesh: Option<Data>,
    /// Whether a device has the corners, or shall compute them: then these triangles have no shapes.
    are_there: bool,
}

/// For each hit of a band the first corner of its triangle with the shares of the three, and the instance, each of which
/// has so many vertices.
fn hits(band: &Band, (shapes, of_each): (&[Shape], usize), rays: &Rays) -> OfHits {
    let of = |hit: &Hit| {
        let shape = hit.shape as usize;
        let Shape::Triangle(triangle) = &shapes[shape] else {
            unreachable!("draw draws triangles")
        };
        let (instance, triangle_there) = (shape / (of_each / 3), shape % (of_each / 3));
        let first = instance * of_each + 3 * triangle_there;
        ((first, triangle.shares(band.texel(hit), rays)), instance)
    };
    band.hits.iter().map(of).unzip()
}

impl Triangles {
    pub(super) fn new(instances: Data, count: usize, vertices: Data, of_each: usize) -> Triangles {
        Triangles {
            instances,
            count,
            vertices,
            of_each,
            mesh: None,
            are_there: false,
        }
    }

    /// The same for a device that computes their corners. It may have the vertices of the mesh.
    pub(super) fn there(self, vertices: Option<Data>) -> Triangles {
        let (vertices, mesh) = match vertices {
            Some(there) => (there, Some(self.vertices)),
            None => (self.vertices, None),
        };
        Triangles {
            vertices,
            mesh,
            are_there: true,
            ..self
        }
    }

    pub(super) fn are_there(&self) -> bool {
        self.are_there
    }

    /// The vertices of the mesh and the instances before `:vertex`.
    pub(super) fn given(&self) -> [&Data; 2] {
        [&self.vertices, &self.instances]
    }

    /// How many plain values there are of what lies on a device, and how many the shapes take beside them.
    pub(super) fn values_there(&self) -> [usize; 2] {
        // The vertices of the mesh itself lie here.
        let vertices = self.mesh.as_ref().unwrap_or(&self.vertices);
        let of = [&self.instances, vertices].map(|of| match of.lies_there() {
            true => of.len().saturating_mul(of.size()),
            false => 0,
        });
        let shapes = (self.vertices() / 3).saturating_mul(draw::TRIANGLE);
        [of[0].saturating_add(of[1]), shapes]
    }

    /// Brings what lies on a device to the CPU.
    pub(super) fn come_here(&mut self) -> Result<(), &'static str> {
        if let Some(mesh) = self.mesh.take() {
            self.vertices = mesh;
        }
        for of in [&mut self.instances, &mut self.vertices] {
            if of.lies_there() {
                of.bring()?;
                *of = of.part(0..of.len());
            }
        }
        self.are_there = false;
        Ok(())
    }

    /// The corners for the device on which they lie, with their colours where no `:fragment` says what is in a texel.
    pub(super) fn corners(&self, has_a_slot: bool, rays: &Rays) -> Corners<'_> {
        let numbers = |of| components_of(of).iter().map(Data::slice).collect();
        let place = self.vertices.field("pos").unwrap_or(&self.vertices);
        let color = self.vertices.field("color").filter(|_| !has_a_slot);
        let mut view = vec![rays.aspect().to_bits()];
        view.extend(rays.bits_of_the_view());
        Corners {
            places: numbers(place),
            colors: color.map(numbers).unwrap_or_default(),
            of_each: self.of_each,
            count: self.count,
            view,
            can_come: false,
        }
    }

    /// How many vertices all instances have together.
    pub(super) fn vertices(&self) -> usize {
        self.count.saturating_mul(self.of_each)
    }

    /// How many plain values arise before this slot computes and of what it gives, beside that itself.
    pub(super) fn makes(&self, says: Says) -> usize {
        if self.are_there {
            return 0;
        }
        let of_an_instance = self.instances.size();
        let (many, size) = match says {
            Says::Vertex => (self.vertices(), self.vertices.size() + of_an_instance),
            Says::Fragment => (self.vertices() / 3, draw::TRIANGLE),
            _ => (self.count, of_an_instance),
        };
        many.saturating_mul(size)
    }

    /// How many plain values `:fragment` gets for each hit.
    pub(super) fn of_a_hit(&self) -> usize {
        self.vertices.size() + self.instances.size()
    }

    /// What a slot gets, and in how many lanes.
    pub(super) fn asks(&self, says: Says) -> (Vec<Data>, usize) {
        match says {
            Says::Order => (vec![self.instances.clone()], self.count),
            // Only the walk needs them once for each lane ([`Self::one_by_one`]).
            Says::Vertex => (Vec::new(), self.vertices()),
            _ => unreachable!("draw has no other slot"),
        }
    }

    /// What `:vertex` gets, in a lane for each vertex of each instance: that vertex and the instance.
    pub(super) fn one_by_one(&self) -> Vec<Data> {
        let instances = (0..self.count).flat_map(|instance| vec![instance; self.of_each]);
        let instances = self.instances.pick(&instances.collect::<Vec<_>>());
        vec![self.of_all_instances(), instances]
    }

    /// How many vertices the mesh has and how many instances there are.
    pub(super) fn sides(&self) -> [usize; 2] {
        [self.of_each, self.count]
    }

    /// The vertices of the mesh once for each instance.
    fn of_all_instances(&self) -> Data {
        let vertices = (0..self.count).flat_map(|_| 0..self.of_each);
        self.vertices.pick(&vertices.collect::<Vec<_>>())
    }

    /// Draws nothing, as the order has no value: it is there before the first instance is drawn (DRAW-27).
    pub(super) fn ends_before(&mut self, says: Says) {
        assert_eq!(says, Says::Order, "no other slot is on the CPU");
        self.instances = self.instances.part(0..0);
        self.count = 0;
    }

    /// Goes on with what a slot gives, or without it.
    pub(super) fn answered(&mut self, says: Says, answer: Option<Data>) {
        match (says, answer) {
            (Says::Order, Some(numbers)) => {
                self.instances = self.instances.pick(&super::draw::ascending(&numbers));
            }
            (Says::Vertex, Some(vertices)) => {
                self.vertices = vertices;
                self.mesh = None;
            }
            // Of one instance they are those of the mesh.
            (Says::Vertex, None) if self.count != 1 => self.vertices = self.of_all_instances(),
            _ => {}
        }
    }

    /// The triangles of each instance, one instance after the other: a vertex or two that are left belong to
    /// none (DRAW-20).
    pub(super) fn shapes(&self, rays: &Rays, threads: usize) -> Vec<Shape> {
        if self.vertices() == 0 || self.are_there {
            return Vec::new();
        }
        let places = places(&self.vertices);
        let instances = places.chunks(self.of_each);
        let triangles: Vec<_> = instances.flat_map(|of| of.as_chunks::<3>().0).collect();
        let turns = triangles.chunks(FOR_A_THREAD).collect();
        let threads = threads.min(triangles.len() / FOR_A_THREAD + 1);
        let shapes = |of: &[&[_; 3]]| -> Option<Vec<Shape>> {
            let shape = |of: &&[_; 3]| Shape::Triangle(Triangle::new(**of, rays));
            Some(of.iter().map(shape).collect())
        };
        let shapes = draw::each(turns, threads, shapes).expect("each has its shapes");
        shapes.into_iter().flatten().collect()
    }

    /// What `:fragment` gets for the texels of these bands: the vertex there and the instance (DRAW-34, DRAW-35). So many
    /// threads share them.
    pub(super) fn fragments(
        &self,
        bands: &[&Band],
        shapes: &[Shape],
        rays: &Rays,
        threads: usize,
    ) -> Vec<Data> {
        let (corners, elements) = self.hits_of_all(bands, shapes, rays, threads);
        vec![
            between(&self.vertices, &corners, threads),
            self.instances.pick(&elements),
        ]
    }

    /// The values of the texels of these bands without `:fragment` (DRAW-39). So many threads share them.
    pub(super) fn without_a_slot(
        &self,
        bands: &[&Band],
        shapes: &[Shape],
        rays: &Rays,
        threads: usize,
    ) -> Data {
        let color = self.vertices.field("color");
        let color = color.expect("the checker sees it (DRAW-39)");
        let (corners, _) = self.hits_of_all(bands, shapes, rays, threads);
        between(color, &corners, threads)
    }

    fn hits_of_all(
        &self,
        bands: &[&Band],
        shapes: &[Shape],
        rays: &Rays,
        threads: usize,
    ) -> OfHits {
        let shapes = (shapes, self.of_each);
        let hits = draw::each(bands.to_vec(), threads, |band| {
            Some(hits(band, shapes, rays))
        });
        let hits = hits.expect("each has its hits");
        let (corners, elements): (Vec<_>, Vec<_>) = hits.into_iter().unzip();
        (corners.concat(), elements.concat())
    }

    /// The vertices from which a device computes that, how many each instance has, and the instances.
    pub(super) fn for_a_device(&self) -> (Learns<'_>, usize, &Data) {
        (
            Learns::AVertex(&self.vertices),
            self.of_each,
            &self.instances,
        )
    }

    pub(super) fn hits(&self, band: &Band, shapes: &[Shape], rays: &Rays) -> Hits {
        let (corners, elements) = hits(band, (shapes, self.of_each), rays);
        Hits {
            corners,
            points: Vec::new(),
            elements,
        }
    }

    /// For each triangle in their order the colours of its corners, which mix to that of a texel without `:fragment`
    /// (DRAW-39).
    pub(super) fn colors_of_the_corners(&self) -> Vec<[[f32; 4]; 3]> {
        if self.count == 0 || self.of_each == 0 {
            // What has no vertex has no colours either.
            return Vec::new();
        }
        let colors = self.vertices.field("color").and_then(numbers);
        let colors = colors.expect("the checker sees it (DRAW-39)");
        let color = |vertex: usize| std::array::from_fn(|part| colors[part][vertex]);
        let instances = (0..self.count).map(|instance| instance * self.of_each);
        let first = |begin| (0..self.of_each / 3).map(move |triangle| begin + 3 * triangle);
        let corners = |first| [first, first + 1, first + 2].map(color);
        instances.flat_map(first).map(corners).collect()
    }
}
