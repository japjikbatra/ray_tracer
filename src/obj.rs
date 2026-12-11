use glam::Vec3;
use std::collections::HashMap;

use crate::{
    film::Color,
    material::Material,
    polymesh::Polymesh,
    shape::Transform,
};


///create a struct to retrieve mlt data (materials and colors)
#[derive(Clone, Copy)]
struct MtlData {
    diffuse: [f32; 3],  // Kd
    specular: [f32; 3], // Ks
    shininess: f32,     // Ns
}

///parse the actual mtl (used ai for this)
fn parse_mtl(text: &str) -> HashMap<String, MtlData> {
    let mut materials = HashMap::new();

    let mut current_name: Option<String> = None;
    let mut diffuse = [0.7, 0.7, 0.7];
    let mut specular = [0.5, 0.5, 0.5];
    let mut shininess = 32.0;

    for line in text.lines() {
        let mut words = line.split_whitespace();

        match words.next() {
            Some("newmtl") => {
                if let Some(name) = current_name.take() {
                    materials.insert(
                        name,
                        MtlData {
                            diffuse,
                            specular,
                            shininess,
                        },
                    );
                }

                current_name = words.next().map(String::from);

                diffuse = [0.7, 0.7, 0.7];
                specular = [0.5, 0.5, 0.5];
                shininess = 32.0;
            }

            Some("Kd") => {
                diffuse = [
                    words.next().unwrap().parse().unwrap(),
                    words.next().unwrap().parse().unwrap(),
                    words.next().unwrap().parse().unwrap(),
                ];
            }

            Some("Ks") => {
                specular = [
                    words.next().unwrap().parse().unwrap(),
                    words.next().unwrap().parse().unwrap(),
                    words.next().unwrap().parse().unwrap(),
                ];
            }

            Some("Ns") => {
                shininess = words.next().unwrap().parse().unwrap();
            }

            _ => {}
        }
    }

    if let Some(name) = current_name {
        materials.insert(
            name,
            MtlData {
                diffuse,
                specular,
                shininess,
            },
        );
    }

    materials
}

type Section = (String, String, Vec<[u32; 3]>);

fn save_section(
    sections: &mut Vec<Section>,
    object_name: &str,
    material_name: &str,
    triangles: &mut Vec<[u32; 3]>,
) {
    if !triangles.is_empty() {
        sections.push((
            object_name.to_string(),
            material_name.to_string(),
            std::mem::take(triangles),
        ));
    }
}

///load obj file and parse it (and also the mtl file) --> asked ai for help
pub fn load_obj(obj_text: &str, mtl_text: &str) -> Vec<(String, Polymesh)> {
    let materials = parse_mtl(mtl_text);

    let mut vertices = Vec::new();
    let mut sections: Vec<Section> = Vec::new();

    let mut current_object = String::from("default");
    let mut current_material = String::from("default");
    let mut current_triangles = Vec::new();

    for line in obj_text.lines() {
        let mut words = line.split_whitespace();

        match words.next() {
            Some("v") => {
                let x: f32 = words.next().unwrap().parse().unwrap();
                let y: f32 = words.next().unwrap().parse().unwrap();
                let z: f32 = words.next().unwrap().parse().unwrap();

                vertices.push(Vec3::new(x, y, z));
            }

            Some("o") | Some("g") => {
                save_section(
                    &mut sections,
                    &current_object,
                    &current_material,
                    &mut current_triangles,
                );

                current_object = words.next().unwrap_or("unnamed").to_string();
            }

            Some("usemtl") => {
                save_section(
                    &mut sections,
                    &current_object,
                    &current_material,
                    &mut current_triangles,
                );

                current_material = words.next().unwrap_or("default").to_string();
            }

            Some("f") => {
                let indices: Vec<u32> = words
                    .map(|word| {
                        word.split('/')
                            .next()
                            .unwrap()
                            .parse::<u32>()
                            .unwrap()
                            - 1
                    })
                    .collect();

                if indices.len() >= 3 {
                    for i in 1..indices.len() - 1 {
                        current_triangles.push([
                            indices[0],
                            indices[i],
                            indices[i + 1],
                        ]);
                    }
                }
            }

            _ => {}
        }
    }

    save_section(
        &mut sections,
        &current_object,
        &current_material,
        &mut current_triangles,
    );

    sections
        .into_iter()
        .map(|(object_name, material_name, triangles)| {
            let mtl = materials.get(&material_name).copied().unwrap_or(MtlData {
                diffuse: [0.7, 0.7, 0.7],
                specular: [0.5, 0.5, 0.5],
                shininess: 32.0,
            });

            let color = Color::new(
                mtl.diffuse[0],
                mtl.diffuse[1],
                mtl.diffuse[2],
                1.0,
            );

            let specular = Color::new(
                mtl.specular[0],
                mtl.specular[1],
                mtl.specular[2],
                1.0,
            );

            let material = Material::new(
                color,
                specular,
                mtl.shininess,
            );

            let mesh = Polymesh::new(
                vertices.clone(),
                triangles,
                Vec::new(),
                color,
                Transform::new(
                    Vec3::ZERO,
                    Vec3::ZERO,
                    Vec3::ONE,
                ),
                material,
            );

            let name = format!("{} ({})", object_name, material_name);

            (name, mesh)
        })
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use crate::shape::Shape;

    const EPS: f32 = 0.0001;

    const TEST_MTL: &str = r#"
newmtl Material.001
Ns 250.0
Kd 0.2 0.6 0.8
Ks 0.5 0.5 0.5

newmtl Material.003
Ns 64.0
Kd 0.4 0.2 0.1
Ks 0.5 0.5 0.5
"#;

    #[test]
    fn parses_mtl_materials() {
        let materials = parse_mtl(TEST_MTL);

        assert_eq!(materials.len(), 2);

        let blue = materials.get("Material.001").unwrap();

        assert!((blue.diffuse[0] - 0.2).abs() < EPS);
        assert!((blue.diffuse[1] - 0.6).abs() < EPS);
        assert!((blue.diffuse[2] - 0.8).abs() < EPS);
        assert!((blue.shininess - 250.0).abs() < EPS);

        let brown = materials.get("Material.003").unwrap();

        assert!((brown.diffuse[0] - 0.4).abs() < EPS);
        assert!((brown.diffuse[1] - 0.2).abs() < EPS);
        assert!((brown.diffuse[2] - 0.1).abs() < EPS);
        assert!((brown.shininess - 64.0).abs() < EPS);
    }

    #[test]
    fn separates_obj_objects_and_materials() {
        let obj = r#"
v 0 0 0
v 1 0 0
v 0 1 0
v 1 1 0
v 2 0 0

o Table
usemtl Material.003
f 1 2 3

o Vase
usemtl Material.001
f 2 4 5 3
"#;

        let meshes = load_obj(obj, TEST_MTL);

        assert_eq!(meshes.len(), 2);

        assert_eq!(meshes[0].0, "Table (Material.003)");
        assert_eq!(meshes[1].0, "Vase (Material.001)");

        // Table has one triangle.
        assert_eq!(meshes[0].1.triangles.len(), 1);

        // Vase quad is converted into two triangles.
        assert_eq!(meshes[1].1.triangles.len(), 2);
    }

    #[test]
    fn reads_obj_face_with_texture_and_normal_indices() {
        let obj = r#"
v 0 0 0
v 1 0 0
v 0 1 0

vt 0 0
vt 1 0
vt 0 1

vn 0 0 1

o Triangle
usemtl Material.001
f 1/1/1 2/2/1 3/3/1
"#;

        let meshes = load_obj(obj, TEST_MTL);

        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].1.triangles.len(), 1);
    }

    #[test]
    fn loaded_mesh_can_be_hit() {
        let obj = r#"
v 0 0 0
v 1 0 0
v 0 1 0

o Triangle
usemtl Material.001
f 1 2 3
"#;

        let meshes = load_obj(obj, TEST_MTL);
        let mesh = &meshes[0].1;

        let hit = mesh.hit(
            Vec3::new(0.25, 0.25, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.001,
            100.0,
        );

        assert!(hit.is_some());

        let hit = hit.unwrap();
        assert!((hit.t - 1.0).abs() < EPS);
    }

    #[test]
    fn ray_misses_loaded_mesh() {
        let obj = r#"
v 0 0 0
v 1 0 0
v 0 1 0

o Triangle
usemtl Material.001
f 1 2 3
"#;

        let meshes = load_obj(obj, TEST_MTL);
        let mesh = &meshes[0].1;

        let hit = mesh.hit(
            Vec3::new(2.0, 2.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.001,
            100.0,
        );

        assert!(hit.is_none());
    }
}