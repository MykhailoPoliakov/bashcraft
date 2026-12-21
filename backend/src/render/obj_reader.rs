use std::{fs::read_to_string, ops::Add};
use crate::render::raster::Ver3;


#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<Ver3>,        // from the "v" lines
    pub faces: Vec<[usize; 4]>,     // from the "f" lines
    pub texture_id: Vec<u8>,
}

pub fn read_obj(path: &str) -> Mesh {
    let text = read_obj_text(path);
    Mesh {
        vertices: read_vertices(&text),
        faces: read_faces(&text),
        texture_id: Vec::new(),
    }

}

pub fn read_obj_text(path: &str) -> String {
    let text: String = read_to_string(path).expect("could not read the obj file");
    return text
}

pub fn read_vertices(text: &str) -> Vec<Ver3> {
    let mut vertices: Vec<Ver3> = Vec::new();

    for line in text.lines() {
        let mut words = line.split_whitespace();

        if words.next() == Some("v") {
            let x: f32 = words.next().unwrap().parse().unwrap();
            let y: f32 = words.next().unwrap().parse().unwrap();
            let z: f32 = words.next().unwrap().parse().unwrap();
            vertices.push(Ver3::new(x, y, z));
        }
    }

    return vertices
}

pub fn read_faces(text: &str) -> Vec<[usize; 4]> {
    let mut faces: Vec<[usize; 4]> = Vec::new();

    for line in text.lines() {
        let mut words = line.split_whitespace();

        if words.next() == Some("f") {
            let v1 = parse_index(words.next().unwrap());
            let v2 = parse_index(words.next().unwrap());
            let v3 = parse_index(words.next().unwrap());
            let v4 = parse_index(words.next().unwrap());
            faces.push([v1, v2, v3, v4]);
        }
    }

    return faces
}

fn parse_index(word: &str) -> usize {
    let first_part = word.split('/').next().unwrap();
    let number: usize = first_part.parse().unwrap();
    return number - 1
}