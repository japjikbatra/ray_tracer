/*  When ray tracing, you will iterate through a scene and do hit testing on each shape stored in the scene.  
 */

use crate::{shape::Shape};
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light{
    pos: Vec3,
    intensity: f32,

    //adding vectors from center to rect edges
    u_axis: Vec3,
    v_axis: Vec3,

    //number of light samples
    samples_dimension: u32,
}

impl Light{
    pub fn new(pos: Vec3, intensity: f32) -> Self{
        Self { 
            pos: pos, 
            intensity: intensity,
            u_axis: Vec3::ZERO,
            v_axis: Vec3::ZERO,
            samples_dimension: 1,
        }
    }

    //rect area light constructor
    pub fn area(center: Vec3, half_width: Vec3, half_height: Vec3, intensity: f32, samples_dimension: u32) -> Self {
        Self {
            pos: center,
            intensity,
            u_axis: half_width,
            v_axis: half_height,
            samples_dimension,
        }
    }

    pub fn get_pos(&self) -> Vec3{
        self.pos
    }

    pub fn get_intensity(&self) -> f32{
        self.intensity
    }

    //add method to sample points in the rect area light
    pub fn sample_points(&self) -> Vec<Vec3> {
        //if it is a point light, just sample once in its position
        if self.samples_dimension == 1 || (self.u_axis == Vec3::ZERO && self.v_axis == Vec3::ZERO){
            return vec![self.pos];
        }

        //if not, get dimension
        let n = self.samples_dimension;
        let mut points = Vec::new();

        //for the grid
        for j in 0..n {
            for i in 0..n {
                //get random u, v (random position within the current grid cell 0.0-1.0)
                let random_u = rand::random::<f32>();
                let random_v = rand::random::<f32>();

                //convert coordiante to range -1 to 1 (b/c image the center being the "point light") --> could also do [0,1]
                //normalize, scale by 2, and shift down
                let u = 2.0 * ((i as f32 + random_u) / n as f32) - 1.0; //horizontally
                let v = 2.0 * ((j as f32 + random_v) / n as f32) - 1.0; //vertically

                //then sample the point --> make it into a point on the rect light to "point light" from
                let sample_point = self.pos + u * self.u_axis + v * self.v_axis;

                //add it to the points list/collection/vector
                points.push(sample_point);
            }
        }
        //return the points
        points
    }
}



//used ai for this

///create a collection of shapes that is dynamic
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
}

impl Scene {
    ///constructor
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
        }
    }

    ///add shape method
    pub fn add_shape<S>(&mut self, shape: S)
    where
        S: Shape + 'static,
    {
        self.shapes.push(Box::new(shape));
    }
}


#[cfg(test)]
mod tests {
    use super::Scene;
    use crate::film::Color;
    use crate::material::Material;
    use crate::plane::Plane;
    use crate::shape::{Shape, Transform};
    use crate::sphere::Sphere;
    use glam::Vec3;

    fn identity_transform() -> Transform {
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        )
    }

    fn test_material() -> Material {
        Material::new(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        )
    }

    fn make_plane(color: Color) -> Plane {
        Plane {
            a: Vec3::ZERO,
            n: Vec3::Y,
            color,
            transform: identity_transform(),
            material: test_material(),
        }
    }

    #[test]
    fn new_scene_starts_empty() {
        let scene = Scene::new();

        assert!(scene.shapes.is_empty());
    }

    #[test]
    fn scene_can_store_one_sphere() {
        let mut scene = Scene::new();

        let red = Color::new(1.0, 0.0, 0.0, 1.0);

        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, 3.0),
            1.0,
            red,
            identity_transform(),
            test_material(),
        );

        scene.add_shape(sphere);

        assert_eq!(scene.shapes.len(), 1);
        assert_eq!(scene.shapes[0].get_color(), red);
    }

    #[test]
    fn scene_can_store_different_shape_types() {
        let mut scene = Scene::new();

        let red = Color::new(1.0, 0.0, 0.0, 1.0);
        let green = Color::new(0.0, 1.0, 0.0, 1.0);

        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, 3.0),
            1.0,
            red,
            identity_transform(),
            test_material(),
        );

        let plane = make_plane(green);

        scene.add_shape(sphere);
        scene.add_shape(plane);

        assert_eq!(scene.shapes.len(), 2);
        assert_eq!(scene.shapes[0].get_color(), red);
        assert_eq!(scene.shapes[1].get_color(), green);
    }

    #[test]
    fn scene_preserves_shape_order() {
        let mut scene = Scene::new();

        let red = Color::new(1.0, 0.0, 0.0, 1.0);
        let blue = Color::new(0.0, 0.0, 1.0, 1.0);

        scene.add_shape(make_plane(red));
        scene.add_shape(make_plane(blue));

        assert_eq!(scene.shapes[0].get_color(), red);
        assert_eq!(scene.shapes[1].get_color(), blue);
    }

    #[test]
    fn scene_preserves_shape_transform() {
        let mut scene = Scene::new();

        let transform = Transform::new(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.5, 0.0),
            Vec3::new(2.0, 2.0, 2.0),
        );

        let plane = Plane {
            a: Vec3::ZERO,
            n: Vec3::Y,
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            transform,
            material: test_material(),
        };

        scene.add_shape(plane);

        assert_eq!(scene.shapes[0].transform(), transform);
    }
}


