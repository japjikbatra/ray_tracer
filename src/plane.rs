/* 1) Design an architecture for supporting different types of shapes.  
The basic shape structure should support a transform (to store it's translate, rotation, scale).  
The architecure should also support a hit method which can be implemented for each type of shape. 
 The hit method should return an appropriate structure that includes the information that the shader needs (see lecture notes). 
  When ray tracing, you will iterate through a scene and do hit testing on each shape stored in the scene.  
  (scene.rs, shape.rs, sphere.rs, plane.rs and any other additional source files you may need).

 */

use glam::{Vec3};
use crate::material::Material;
use crate::{film::Color};
use crate::{shape::Hit, shape::Shape, shape::Transform};


#[derive(Debug, PartialEq, Clone, Copy)]
///created a plane struct
pub struct Plane { 
    pub a: Vec3,
    pub n: Vec3, 
    pub color: Color,
    pub transform: Transform,
    pub material: Material,
} // point on it, unit normal

impl Plane{
    ///constructor
    pub fn new(a: Vec3, n: Vec3, color: Color, transform: Transform, material: Material) -> Self{
        Self{
            a: a,
            n: n,
            color: color,
            transform: transform,
            material: material,
        }
    }
}

///implementing all trait functions
impl Shape for Plane {

    fn transform(&self) -> Transform {
        self.transform
    }

    fn get_color(&self) -> Color {
        self.color
    }

    fn get_material(&self) -> Material {
        self.material
    }
    
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let denom = d.dot(self.n);
        if denom.abs() < 1e-6 { 
            return None; 
        } // parallel to the plane
        let t = (self.a - e).dot(self.n) / denom; // the whole solution
        if t < t_min || t > t_max { 
            return None; 
        } // behind us, or too far
        let n = if denom < 0.0 { self.n } else { -self.n }; // face the ray
        Some(Hit { t, p: e + t * d, n, uv: None })
    }

    fn get_color_at_p(&self, p:Vec3) -> Color {
        self.get_color()
    }
}

#[cfg(test)]
mod tests {
    use super::Plane;
    use crate::film::Color;
    use crate::material::Material;
    use crate::shape::{Shape, Transform};
    use glam::Vec3;

    const EPSILON: f32 = 0.00001;

    fn assert_float_near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < EPSILON,
            "expected {}, got {}",
            expected,
            actual
        );
    }

    fn assert_vec3_near(actual: Vec3, expected: Vec3) {
        assert!(
            (actual - expected).length() < EPSILON,
            "expected {:?}, got {:?}",
            expected,
            actual
        );
    }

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

    fn make_plane() -> Plane {
        Plane {
            a: Vec3::ZERO,
            n: Vec3::Y,
            color: Color::new(1.0, 0.0, 0.0, 1.0),
            transform: identity_transform(),
            material: test_material(),
        }
    }

    #[test]
    fn plane_exposes_transform_through_shape_trait() {
        let plane = make_plane();
        let shape: &dyn Shape = &plane;

        assert_eq!(shape.transform(), plane.transform);
    }

    #[test]
    fn plane_exposes_color_through_shape_trait() {
        let plane = make_plane();
        let shape: &dyn Shape = &plane;

        assert_eq!(shape.get_color(), plane.color);
    }

    #[test]
    fn ray_from_above_hits_plane() {
        let plane = make_plane();

        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(0.0, -1.0, 0.0);

        let hit = plane
            .hit(origin, direction, 0.0, f32::INFINITY)
            .expect("ray should hit plane");

        assert_float_near(hit.t, 1.0);
        assert_vec3_near(hit.p, Vec3::new(0.0, 0.0, 0.0));
        assert_vec3_near(hit.n, Vec3::Y);
    }

    #[test]
    fn ray_from_below_hits_plane() {
        let plane = make_plane();

        let origin = Vec3::new(0.0, -1.0, 0.0);
        let direction = Vec3::new(0.0, 1.0, 0.0);

        let hit = plane
            .hit(origin, direction, 0.0, f32::INFINITY)
            .expect("ray should hit plane");

        assert_float_near(hit.t, 1.0);
        assert_vec3_near(hit.p, Vec3::new(0.0, 0.0, 0.0));
        assert_vec3_near(hit.n, -Vec3::Y);
    }

    #[test]
    fn parallel_ray_misses_plane() {
        let plane = make_plane();

        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);

        let hit = plane.hit(origin, direction, 0.0, f32::INFINITY);

        assert!(hit.is_none());
    }

    #[test]
    fn coplanar_ray_misses_plane() {
        let plane = make_plane();

        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);

        let hit = plane.hit(origin, direction, 0.0, f32::INFINITY);

        assert!(hit.is_none());
    }

    #[test]
    fn hit_outside_t_range_is_rejected() {
        let plane = make_plane();

        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(0.0, -1.0, 0.0);

        let hit = plane.hit(origin, direction, 2.0, f32::INFINITY);

        assert!(hit.is_none());
    }
}
