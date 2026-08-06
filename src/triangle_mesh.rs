use crate::hittable_list::HittableList;
use crate::material::Material;
use crate::planar::Triangle;
use crate::vec3::Vec3;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Arc;
use std::time::Instant;

pub struct TriangleMesh;

impl TriangleMesh {
    pub fn load_from_obj(filename: &str, mat: Arc<dyn Material>, scale: f64) -> HittableList {
        println!("Loading mesh from {}", filename);
        let start = Instant::now();

        let file = File::open(filename).expect("Failed to open file");

        let reader: Box<dyn BufRead>;
        if filename.ends_with(".zst") {
            let decoder = zstd::Decoder::new(file).expect("Failed to create zstd decoder");
            reader = Box::new(BufReader::new(decoder));
        } else {
            reader = Box::new(BufReader::new(file));
        }

        let mut vertices: Vec<Vec3> = Vec::new();
        let mut faces: Vec<[usize; 3]> = Vec::new();

        for line in reader.lines() {
            let line = line.unwrap().trim().to_string();
            if !line.starts_with("v ") && !line.starts_with("f ") {
                if vertices.len() > 0 && faces.len() > 0 {
                    // processed both vertices and faces -> no need to parse more of the file
                    break;
                }
                continue;
            }

            let tokens = line.split(" ").collect::<Vec<&str>>();
            let data_type = tokens[0];
            let tokens = tokens[1..].to_vec();

            match data_type {
                // vertex
                "v" => {
                    let vertex = scale * Self::parse_vertex(tokens);

                    vertices.push(vertex);
                }
                // face
                "f" => {
                        let face = Self::parse_face(tokens);

                        faces.push(face);
                }
                // other
                _ => {}
            }
        }

        let mut hittable_list = HittableList::default();

        // transform faces to Triangles
        println!("Parsed in {:?}: vertices {}, faces {}", start.elapsed(), vertices.len(), faces.len());
        print!("Transforming faces to triangles...");
        for face in faces {
            let (a, b, c) = (vertices[face[0]], vertices[face[1]], vertices[face[2]]);

            let triangle = Triangle::from_points(a, b, c, mat.clone());
            hittable_list.add(triangle);
        }
        println!(" Done");

        hittable_list
    }

    fn parse_vertex(tokens: Vec<&str>) -> Vec3 {
        Vec3::new(
            tokens[0].parse::<f64>().unwrap(),
            tokens[1].parse::<f64>().unwrap(),
            tokens[2].parse::<f64>().unwrap(),
        )
    }

    fn parse_face(tokens: Vec<&str>) -> [usize; 3] {
        struct FaceVertex {
            vertex_index: usize,
            texture_index: Option<usize>,
            normal_index: Option<usize>,
        }

        let indices = tokens.iter()
            .map(|token| {
                let parts: Vec<&str> = token.split('/').collect();

                FaceVertex {
                    vertex_index: parts[0].parse::<usize>().unwrap(),
                    texture_index: if parts.len() > 1 && !parts[1].is_empty() {
                        Some(parts[1].parse::<usize>().unwrap())
                    } else {
                        None
                    },
                    normal_index: if parts.len() > 2 && !parts[2].is_empty() {
                        Some(parts[2].parse::<usize>().unwrap())
                    } else {
                        None
                    },
                }
            })
            .collect::<Vec<FaceVertex>>();

        // indices are 1-based in OBJ files, so we subtract 1 to convert to 0-based indexing
        [
            indices[0].vertex_index - 1,
            indices[1].vertex_index - 1,
            indices[2].vertex_index - 1,
        ]
    }
}