use glam::{Vec3, Mat3};
use crate::{film::Color, ray::Ray};
use crate::{shape::Hit, shape::Shape, shape::Transform};
use crate::{material::Material};
use std::collections::HashMap;


/*
1) Design a new PolyMesh structure (a shape) that stores vertices and triangles using the indexed method we covered in the lectures.  
Add to this structure an array to store vertex normals.  
Each triangle can have 3 vertex normals.  
One vertex may have more than one normal.  
Make sure you have the ability to iterate through the array of triangles to fetch vertices (and normals) for each triangle.

2) The PolyMesh structure must also have a "hit" function which does an intersection test on the whole mesh which must in turn call a "hit" function on each triangle.  The intersection point is calculated using the method discussed in class. The face normal is going to be a interpolated based on the weighted average of the vertex normals (will be covered in lectures).   For this assignment, the hit test on each triangle will be by linear search. 
3)  Test your PolyMesh rendering first by hardcoding a simple mesh (a pyramid for hard edges and several connected tirangles for smooth edges would be adequate for a first test.
*/

///struct for poly mesh (uses trait shape)
pub struct Polymesh {
    //does this use the indexed method?
    pub vertices: Vec<Vec3>, //array of vertices
    pub triangles: Vec<[u32; 3]>, //array of triangles
    pub normals: Vec<Vec3>, //each triangle can have 3 vertex normals

    pub color: Color,
    pub transform: Transform,
    pub material: Material,
}

impl Polymesh{
    /// constructor for polymesh
    pub fn new(vertices: Vec<Vec3>, triangles: Vec<[u32; 3]>, normals: Vec<Vec3>, color: Color, transform: Transform, material: Material) -> Self{
        let mut mesh = Polymesh { 
            vertices: vertices,
            triangles: triangles,
            normals: normals,
            color: color,
            transform: transform, 
            material: material, 
        }; 
        // If no normals were supplied, calculate them automatically.
        if mesh.normals.is_empty() {
            mesh.compute_vertex_normals();
        }
        mesh
    }

    ///corner method
    pub fn corners(&self, t: usize) -> [Vec3; 3] { // the three points of triangle t
        let [i, j, k] = self.triangles[t];
        [self.vertices[i as usize], self.vertices[j as usize], self.vertices[k as usize]]
    }

    ///get the face normal
    fn face_normal(&self, t: usize) -> Vec3 {
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize() // CCW (a, b, c) -> points out
    }

    ///compute vertex normals
    fn compute_vertex_normals(&mut self) {
        let mut n = vec![Vec3::ZERO; self.vertices.len()];
        for (t, tri) in self.triangles.iter().enumerate() {
            let [a, b, c] = self.corners(t);
            let fnorm = (b - a).cross(c - a); // NOT normalized: length = 2 x area
            for &vertex_index in tri {
                n[vertex_index as usize] += fnorm;
            }
        }
        self.normals = n.iter().map(|v| v.normalize()).collect();
    }
}

///public hit triangle function that actually calculates a hit in a triangle using barycentric coordinates
pub fn hit_triangle(a: Vec3, b: Vec3, c: Vec3, e: Vec3, d: Vec3, t_min: f32, t_max: f32)-> Option<(f32, f32, f32)> {
        let e1 = b - a; // the two edge vectors
        let e2 = c - a;
        let p = d.cross(e2);
        let det = e1.dot(p); // = the determinant of the 3x3 system
        if det.abs() < 1e-8 { return None; } // ray parallel to the plane
        let inv = 1.0 / det;
        let s = e - a;
        let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time ...
        if beta < 0.0 || beta > 1.0 { return None; }
        let q = s.cross(e1);
        let gamma = d.dot(q) * inv; // ... bailing out as soon as one fails
        if gamma < 0.0 || beta + gamma > 1.0 { return None; }
        let t = e2.dot(q) * inv;
        if t < t_min || t > t_max { return None; }
        Some((t, beta, gamma))
}


///edge key function
pub fn edge_key(i: u32, j: u32) -> (u32, u32) { // undirected: (1,3) and (3,1) are the same edge
    if i < j { (i, j) } else { (j, i) }
}
/// edge -> the triangles that use it
pub fn edge_map(mesh: &Polymesh) -> HashMap<(u32, u32), Vec<usize>> {
    let mut map: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (t, &[i, j, k]) in mesh.triangles.iter().enumerate() {
        for (a, b) in [(i, j), (j, k), (k, i)] { // the three edges of triangle t
            map.entry(edge_key(a, b)).or_default().push(t);
        }
    }
    map
}

/// vertex -> the triangles that touch it
pub fn vertex_map(mesh: &Polymesh) -> Vec<Vec<usize>> {
    let mut map = vec![Vec::new(); mesh.vertices.len()];
    for (t, tri) in mesh.triangles.iter().enumerate() {
    for &v in tri { map[v as usize].push(t); }
    }
    map
}
   
/// the triangles across the three edges of triangle t
pub fn neighbours(mesh: &Polymesh, edges: &HashMap<(u32, u32), Vec<usize>>, t: usize) -> Vec<usize> {
    let [i, j, k] = mesh.triangles[t];
    [(i, j), (j, k), (k, i)].iter()
    .flat_map(|&(a, b)| edges[&edge_key(a, b)].iter().copied())
    .filter(|&other| other != t)
    .collect()
}



/// actually implement shape methods
impl Shape for Polymesh {
    /// color getter method
    fn get_color(&self) -> Color{
        self.color
    }

    ///get material method
    fn get_material(&self) -> Material {
        self.material
    }
    
    /// An intersection test on the whole mesh which must in turn call a "hit" function on each triangle.  
    /// The intersection point is calculated using the method discussed in class. 
    /// The face normal is going to be a interpolated based on the weighted average of the vertex normals (will be covered in lectures).   
    /// For this assignment, the hit test on each triangle will be by linear search. 
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        let mut closest = t_max;
        for t in 0..self.triangles.len() {
            let [a, b, c] = self.corners(t);
            if let Some((th, beta, gamma)) = hit_triangle(a, b, c, e, d, t_min, closest) {
                closest = th; // only nearer hits from now on

                //calculate normal: interpolated: n = normalize(α na + β nb + γ nc)
                let alpha = 1.0 - beta - gamma;
                let [i0, i1, i2] = self.triangles[t];
                let n0 = self.normals[i0 as usize];
                let n1 = self.normals[i1 as usize];
                let n2 = self.normals[i2 as usize];
                
                let mut normal = (alpha * n0 + beta * n1 + gamma * n2).normalize();

                if normal.dot(-d) < 0.0 {
                    normal = -normal;
                }

                best = Some(Hit { t: th, p: e + th * d, n: normal, uv: None});
            }
        }
        best
    }

    ///get transform method
    fn transform(&self) -> Transform {
        self.transform
    }

    fn get_color_at_p(&self, p:Vec3) -> Color {
        self.get_color()
    }
}







#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    const EPS: f32 = 0.00001;

    fn assert_vec3_close(actual: Vec3, expected: Vec3) {
        assert!((actual.x - expected.x).abs() < EPS);
        assert!((actual.y - expected.y).abs() < EPS);
        assert!((actual.z - expected.z).abs() < EPS);
    }

    // Put your #[test] functions here



fn smooth_test_mesh() -> Polymesh {
    Polymesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0), // center
            Vec3::new(-3.0, -3.0, 2.0),
            Vec3::new(3.0, -3.0, 2.0),
            Vec3::new(3.0, 3.0, 2.0),
            Vec3::new(-3.0, 3.0, 2.0),
        ],
        vec![
            [0, 1, 2],
            [0, 2, 3],
            [0, 3, 4],
            [0, 4, 1],
        ],
        Vec::new(), // calculate normals automatically
        Color::new(0.2, 0.5, 1.0, 1.0),
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        ),
        Material::new(
            Color::new(0.2, 0.5, 1.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        ),
    )
}

#[test]
fn constructor_computes_normals_automatically() {
    let mesh = Polymesh::new(
        vec![
            Vec3::ZERO,
            Vec3::X,
            Vec3::Y,
        ],
        vec![[0, 1, 2]],
        Vec::new(),
        Color::new(1.0, 0.0, 0.0, 1.0),
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        ),
        Material::new(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        ),
    );

    assert_eq!(mesh.normals.len(), 3);

    for normal in mesh.normals {
        assert_vec3_close(normal, Vec3::Z);
    }
}

#[test]
fn smooth_mesh_has_shared_vertices() {
    let mesh = smooth_test_mesh();

    assert_eq!(mesh.vertices.len(), 5);
    assert_eq!(mesh.triangles.len(), 4);
    assert_eq!(mesh.normals.len(), 5);

    // Every vertex should have a valid computed normal.
    for normal in mesh.normals {
        assert!(normal.length() > 0.99);
    }
}

#[test]
fn smooth_mesh_center_normal_points_forward() {
    let mesh = smooth_test_mesh();

    // The center normal should point mostly in the positive z direction.
    assert!(mesh.normals[0].z > 0.9);
}

#[test]
fn hit_interpolates_vertex_normals() {
    let mesh = Polymesh::new(
        vec![
            Vec3::ZERO,
            Vec3::X,
            Vec3::Y,
        ],
        vec![[0, 1, 2]],
        vec![
            Vec3::Z,
            Vec3::X,
            Vec3::Y,
        ],
        Color::new(1.0, 1.0, 1.0, 1.0),
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        ),
        Material::new(
            Color::new(1.0, 1.0, 1.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        ),
    );

    let hit = mesh
        .hit(
            Vec3::new(0.25, 0.25, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
            0.0,
            f32::INFINITY,
        )
        .expect("Ray should hit triangle");

    let expected =
        (0.5 * Vec3::Z + 0.25 * Vec3::X + 0.25 * Vec3::Y)
            .normalize();

    assert_vec3_close(hit.n, expected);
}

#[test]
fn adjacency_functions_find_neighbors() {
    let mesh = Polymesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(1.0, 1.8, 0.0),
            Vec3::new(3.0, 1.8, 0.0),
            Vec3::new(2.0, 3.6, 0.0),
        ],
        vec![
            [0, 1, 3],
            [1, 4, 3],
            [1, 2, 4],
            [3, 4, 5],
        ],
        vec![Vec3::Z; 6],
        Color::new(1.0, 1.0, 1.0, 1.0),
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        ),
        Material::new(
            Color::new(1.0, 1.0, 1.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        ),
    );

    let edges = edge_map(&mesh);

    // Triangle 1 touches triangles 0, 2, and 3.
    let mut neighbors = neighbours(&mesh, &edges, 1);
    neighbors.sort_unstable();

    assert_eq!(neighbors, vec![0, 2, 3]);

    let vertex_connections = vertex_map(&mesh);

    // Vertex 1 belongs to triangles 0, 1, and 2.
    assert_eq!(vertex_connections[1], vec![0, 1, 2]);
}

}