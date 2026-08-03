use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};
use std::sync::Arc;
use crate::hittable_list::HittableList;
use crate::random::Random;
use crate::utils;

#[derive(Clone)]
pub struct Planar<S: PlanarShape> {
    pub q: Point3,
    pub u: Vec3,
    pub v: Vec3,
    pub mat: Arc<dyn Material>,
    pub aabb: Aabb,
    pub normal: Vec3,
    pub d: f64,
    pub w: Vec3,
    pub area: f64,
    pub shape: S,
}

pub trait PlanarShape {
    fn interior_uv_coords(&self, a: f64, b: f64) -> Option<(f64, f64)>;
    fn compute_bounding_box(&self, q: Point3, u: Vec3, v: Vec3) -> Aabb;
    fn area(&self, u_cross_v: Vec3) -> f64;
}

impl<S: PlanarShape + Clone + Send + Sync> Hittable for Planar<S> {
    fn hit(&self, r: Ray, ray_t: Interval, _rng: &mut Random) -> Option<HitRecord<'_>> {
        let denom = self.normal.dot(r.direction);

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        }

        // Return false if the hit point parameter t is outside the ray interval.
        let t = (self.d - self.normal.dot(r.origin)) / denom;
        if !ray_t.contains(t) {
            return None;
        }

        // Determine if the hit point lies within the planar shape using its plane coordinates.
        let intersection = r.at(t);

        let planar_hitpt_vector = intersection - self.q;
        let alpha = self.w.dot(planar_hitpt_vector.cross(self.v));
        let beta = self.w.dot(self.u.cross(planar_hitpt_vector));

        let (u, v) = self.shape.interior_uv_coords(alpha, beta)?;

        // Ray hits the 2D shape; set the rest of the hit record and return true.
        Some(HitRecord::new(intersection, self.normal, t, r, self.mat.as_ref(), u, v))
    }

    fn bounding_box(&self) -> &Aabb {
        &self.aabb
    }

    fn pdf_value(&self, origin: Point3, direction: Vec3, rng: &mut Random) -> f64 {
        if let Some(rec) = self.hit(Ray::new(origin, direction, 0.0), Interval::new(0.001, utils::INFINITY), rng) {
            let distance_squared = rec.t * rec.t * direction.length_squared();
            let cosine = f64::abs(Vec3::dot(direction, rec.normal) / direction.length());

            return distance_squared / (cosine * self.area);
        }

        0.0
    }

    fn random(&self, origin: Point3, rng: &mut Random) -> Vec3 {
        let p = self.q + rng.f64() * self.u + rng.f64() * self.v;

        p - origin
    }
}

impl<S: PlanarShape + Clone + Send + Sync> Planar<S> {
    pub fn from_shape(q: Point3, u: Vec3, v: Vec3, mat: Arc<dyn Material>, shape: S) -> Planar<S> {
        let n = u.cross(v);
        let normal = n.unit_vector();
        let d = normal.dot(q);
        let w = n / n.dot(n);

        Planar {
            q,
            u,
            v,
            mat,
            aabb: shape.compute_bounding_box(q, u, v),
            normal,
            d,
            w,
            area: shape.area(n),
            shape,
        }
    }

    /// Returns the 3D box (six sides) that contains the two opposite vertices a & b.
    pub fn create_box(a: Point3, b: Point3, mat: Arc<dyn Material>) -> HittableList {
        let mut sides = HittableList::default();

        // Construct the two opposite vertices with the minimum and maximum coordinates.
        let min = Point3::new(f64::min(a.x, b.x), f64::min(a.y, b.y), f64::min(a.z, b.z));
        let max = Point3::new(f64::max(a.x, b.x), f64::max(a.y, b.y), f64::max(a.z, b.z));

        let dx = Vec3::new(max.x - min.x, 0.0, 0.0);
        let dy = Vec3::new(0.0, max.y - min.y, 0.0);
        let dz = Vec3::new(0.0, 0.0, max.z - min.z);

        sides.add(Quad::new(Point3::new(min.x, min.y, max.z),  dx,  dy, mat.clone())); // front
        sides.add(Quad::new(Point3::new(max.x, min.y, max.z), -dz,  dy, mat.clone())); // right
        sides.add(Quad::new(Point3::new(max.x, min.y, min.z), -dx,  dy, mat.clone())); // back
        sides.add(Quad::new(Point3::new(min.x, min.y, min.z),  dz,  dy, mat.clone())); // left
        sides.add(Quad::new(Point3::new(min.x, max.y, max.z),  dx, -dz, mat.clone())); // top
        sides.add(Quad::new(Point3::new(min.x, min.y, min.z),  dx,  dz, mat.clone())); // bottom

        sides
    }

    // /// Compute the bounding box of all four vertices.
    // fn compute_bounding_box(q: Point3, u: Vec3, v: Vec3) -> Aabb {
    //     let bbox_diagonal1 = Aabb::from_points(q, q + u + v);
    //     let bbox_diagonal2 = Aabb::from_points(q + u, q + v);
    //     Aabb::from_aabbs(&bbox_diagonal1, &bbox_diagonal2)
    // }
}

#[derive(Clone)]
pub struct QuadShape;

impl PlanarShape for QuadShape {
    fn interior_uv_coords(&self, a: f64, b: f64) -> Option<(f64, f64)> {
        let unit_interval = Interval::new(0.0, 1.0);
        // Given the hit point in plane coordinates, return false if it is outside the
        // primitive, otherwise set the hit record UV coordinates and return true.
        if !unit_interval.contains(a) || !unit_interval.contains(b) {
            return None;
        }

        Some((a, b))
    }

    /// Compute the bounding box of all four vertices.
    fn compute_bounding_box(&self, q: Point3, u: Vec3, v: Vec3) -> Aabb {
        let bbox_diagonal1 = Aabb::from_points(q, q + u + v);
        let bbox_diagonal2 = Aabb::from_points(q + u, q + v);
        Aabb::from_aabbs(&bbox_diagonal1, &bbox_diagonal2)
    }

    fn area(&self, u_cross_v: Vec3) -> f64 {
        u_cross_v.length()
    }
}

pub type Quad = Planar<QuadShape>;

impl Quad {
    pub fn new(q: Point3, u: Vec3, v: Vec3, mat: Arc<dyn Material>) -> Quad {
        Planar::from_shape(q, u, v, mat, QuadShape)
    }
}

#[derive(Clone)]
pub struct TriangleShape;

impl PlanarShape for TriangleShape {
    fn interior_uv_coords(&self, a: f64, b: f64) -> Option<(f64, f64)> {
        // Given the hit point in plane coordinates, return false if it is outside the
        // primitive, otherwise set the hit record UV coordinates and return true.
        if a < 0.0 || b < 0.0 || a + b > 1.0 {
            return None;
        }

        Some((a, b))
    }

    /// Compute the bounding box of all three vertices.
    fn compute_bounding_box(&self, q: Point3, u: Vec3, v: Vec3) -> Aabb {
        let (a, b, c) = (q, q + u, q + v);

        let v_min = a.min(b).min(c);
        let v_max = a.max(b).max(c);

        Aabb::from_points(v_min, v_max)
    }

    fn area(&self, u_cross_v: Vec3) -> f64 {
        // half the quad
        u_cross_v.length() / 2.0
    }
}

pub type Triangle = Planar<TriangleShape>;

impl Triangle {
    pub fn new(q: Point3, u: Vec3, v: Vec3, mat: Arc<dyn Material>) -> Triangle {
        Planar::from_shape(q, u, v, mat, TriangleShape)
    }

    pub fn from_points(a: Point3, b: Point3, c: Point3, mat: Arc<dyn Material>) -> Triangle {
        let u = b - a;
        let v = c - a;
        Planar::from_shape(a, u, v, mat, TriangleShape)
    }
}
