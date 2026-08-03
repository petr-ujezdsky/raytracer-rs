use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Arc;
use regex::Regex;
use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::hittable_list::HittableList;
use crate::interval::Interval;
use crate::material::Material;
use crate::planar::Triangle;
use crate::random::Random;
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct TriangleMesh {
    // pub vertices: Vec<Vec3>,
    // pub faces: Vec<[usize; 3]>, // Each triangle is represented by 3 indices into the vertices array
    // pub bounding_box: Aabb,
}

impl TriangleMesh {
    // pub fn new(vertices: Vec<Vec3>, indices: Vec<[usize; 3]>) -> Self {
    //     Self { vertices, indices }
    // }

    pub fn load_from_obj(filename: &str, mat: Arc<dyn Material>, scale: f64) -> HittableList {
        let file = File::open(filename).expect("Failed to open file");
        let reader = BufReader::new(file);

        let r_vertex = Regex::new(r"^v ([-\d]+\.[\d]+) ([-\d]+\.[\d]+) ([-\d]+\.[\d]+)").unwrap();
        let r_face = Regex::new(r"^f ([\d]+)/([\d]+)/([\d]+) ([\d]+)/([\d]+)/([\d]+) ([\d]+)/([\d]+)/([\d]+)").unwrap();

        let mut vertices: Vec<Vec3> = Vec::new();
        let mut faces: Vec<[usize; 3]> = Vec::new();
        let mut v_min = Vec3::new(f64::MAX, f64::MAX, f64::MAX);
        let mut v_max = Vec3::new(f64::MIN, f64::MIN, f64::MIN);

        for line in reader.lines() {
            let line = line.unwrap();

            if let Some(cap) = r_vertex.captures(&line) {
                let vertex = scale * Vec3::new(
                    cap[1].parse::<f64>().unwrap(),
                    cap[2].parse::<f64>().unwrap(),
                    cap[3].parse::<f64>().unwrap(),
                );

                vertices.push(vertex);

                v_min = Vec3::min(v_min, vertex);
                v_max = Vec3::max(v_max, vertex);
            } else if let Some(cap) = r_face.captures(&line) {
                let face = [
                    cap[1].parse::<usize>().unwrap() - 1,
                    cap[4].parse::<usize>().unwrap() - 1,
                    cap[7].parse::<usize>().unwrap() - 1,
                ];
                faces.push(face);
            }
        }

        let mut hittable_list = HittableList::default();

        // transform faces to Triangles
        for face in faces {
            let (a, b, c) = (vertices[face[0]], vertices[face[1]], vertices[face[2]]);

            let triangle = Triangle::from_points(a, b, c, mat.clone());
            hittable_list.add(triangle);
        }

        hittable_list
    }
}
//
// impl Hittable for PolygonMesh {
//     fn hit(&self, r: Ray, ray_t: Interval, rng: &mut Random) -> Option<HitRecord<'_>> {
//         todo!()
//     }
//
//     fn bounding_box(&self) -> &Aabb {
//         &self.bounding_box
//     }
// }