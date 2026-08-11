use std::sync::Arc;
use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::random::Random;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// List of hittable objects.
#[derive(Default)]
pub struct HittableList {
    pub objects: Vec<Arc<dyn Hittable>>,
    bbox: Aabb,
}

impl HittableList {
    pub fn new<T: Hittable + 'static>(object: T) -> HittableList {
        let bbox = *object.bounding_box();
        HittableList { objects: vec![Arc::new(object)], bbox }
    }

    pub fn empty_with_capacity<>(capacity: usize) -> HittableList {
        HittableList { objects: Vec::with_capacity(capacity), bbox: Aabb::empty() }
    }

    pub fn from_list(objects: Vec<Arc<dyn Hittable>>) -> HittableList {
        let mut bbox: Aabb = Aabb::empty();

        for object in objects.iter() {
            bbox = Aabb::from_aabbs(&bbox, object.bounding_box());
        }

        HittableList { objects, bbox }
    }

    pub fn add<T: Hittable + 'static>(&mut self, object: T) {
        self.add_arc(Arc::new(object));
    }

    pub fn add_arc(&mut self, object: Arc<dyn Hittable>) {
        let bbox = object.bounding_box();
        self.bbox = Aabb::from_aabbs(&self.bbox, bbox);

        self.objects.push(object);
    }

    pub fn clear(&mut self) {
        self.objects.clear();
        self.bbox = Aabb::empty();
    }
}

impl Hittable for HittableList {
    fn hit(&self, r: Ray, ray_t: Interval, rng: &mut Random) -> Option<HitRecord<'_>> {
        let mut search_range_t = ray_t;
        let mut result = None;

        for object in self.objects.iter() {
            if let Some(rec) = object.hit(r, search_range_t, rng) {
                search_range_t = Interval::new(ray_t.min, rec.t);
                result = Some(rec);
            }
        }

        result
    }

    fn bounding_box(&self) -> &Aabb { &self.bbox }

    fn pdf_value(&self, origin: Point3, direction: Vec3, rng: &mut Random) -> f64 {
        let weight = 1.0 / self.objects.len() as f64;
        let mut sum = 0.0;

        for object in self.objects.iter() {
            sum += weight * object.pdf_value(origin, direction, rng);
        }

        sum
    }

    fn random(&self, origin: Point3, rng: &mut Random) -> Vec3 {
        let int_size = self.objects.len();
        self.objects[rng.range(0..int_size)].random(origin, rng)
    }
}