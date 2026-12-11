use glam::{Vec3, Vec2};
use crate::film::Color;
use crate::material::Material;

/// ## Hit struct to get point of intersection where t is the distance, p is the actual point, n is the surface normal
pub struct Hit {
    pub t: f32, // ray parameter at the hit
    pub p: Vec3, // hit point = e + t * d
    pub n: Vec3, // unit surface normal at p
    pub uv: Option<Vec2> //added uv for map assignment
}

impl Hit {
    /// gets distance at which it intersects
    pub fn get_t(&self) -> f32{
        self.t
    }

    ///get normal vector
    pub fn get_n(&self) -> Vec3{
        self.n
    }

    ///get point of intersec
    pub fn get_p(&self) -> Vec3{
        self.p
    }
}


#[derive(Clone, Copy, Debug, PartialEq)]
///The basic shape structure should support a transform (to store it's translate, rotation, scale).
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

///transform methods (constructor)
impl Transform {
    pub fn new(translation: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }
}

///trait Shape --> kinda like an interface
pub trait Shape {
    /// color getter method
    fn get_color(&self) -> Color;
    
    ///intersection method for sphere, returns hit
    ///The architecure should also support a hit method which can be implemented for each type of shape. 
    ///  The hit method should return an appropriate structure that includes the information that the shader needs (see lecture notes). 
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit>;

    fn get_material(&self) -> Material;

    //getter method to get transform
    fn transform(&self) -> Transform;

    fn get_color_at_p(&self, p:Vec3) -> Color;
}





#[cfg(test)]
mod tests {
    use super::{Hit, Shape, Transform};
    use crate::film::Color;
    use crate::material::Material;
    use glam::Vec3;

    struct TestShape {
        transform: Transform,
        color: Color,
        material: Material,
    }

    impl Shape for TestShape {
        fn transform(&self) -> Transform {
            self.transform
        }

        fn get_color(&self) -> Color {
            self.color
        }

        fn get_material(&self) -> Material {
            self.material
        }

        fn hit(
            &self,
            _e: Vec3,
            _d: Vec3,
            _t_min: f32,
            _t_max: f32,
        ) -> Option<Hit> {
            None
        }

        fn get_color_at_p(&self, p:Vec3) -> Color {
            self.get_color()
        }
    }

    fn test_material() -> Material {
        Material::new(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            32.0,
        )
    }

    fn identity_transform() -> Transform {
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        )
    }

    fn test_color() -> Color {
        Color::new(1.0, 0.0, 0.0, 1.0)
    }

    #[test]
    fn transform_stores_translation_rotation_and_scale() {
        let translation = Vec3::new(1.0, 2.0, 3.0);
        let rotation = Vec3::new(0.1, 0.2, 0.3);
        let scale = Vec3::new(2.0, 3.0, 4.0);

        let transform = Transform::new(
            translation,
            rotation,
            scale,
        );

        assert_eq!(transform.translation, translation);
        assert_eq!(transform.rotation, rotation);
        assert_eq!(transform.scale, scale);
    }

    #[test]
    fn shape_trait_provides_transform() {
        let transform = identity_transform();

        let shape = TestShape {
            transform,
            color: test_color(),
            material: test_material(),
        };

        let shape_trait_object: &dyn Shape = &shape;

        assert_eq!(shape_trait_object.transform(), transform);
    }

    #[test]
    fn shape_trait_provides_color() {
        let color = test_color();

        let shape = TestShape {
            transform: identity_transform(),
            color,
            material: test_material(),
        };

        let shape_trait_object: &dyn Shape = &shape;

        assert_eq!(shape_trait_object.get_color(), color);
    }

    #[test]
    fn shape_trait_provides_material() {
        let material = test_material();

        let shape = TestShape {
            transform: identity_transform(),
            color: test_color(),
            material,
        };

        let shape_trait_object: &dyn Shape = &shape;

        assert_eq!(shape_trait_object.get_material(), material);
    }

    #[test]
    fn hit_can_return_no_intersection() {
        let shape = TestShape {
            transform: identity_transform(),
            color: test_color(),
            material: test_material(),
        };

        let result = shape.hit(
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            0.0,
            f32::INFINITY,
        );

        assert!(result.is_none());
    }

    #[test]
    fn hit_stores_and_returns_distance() {
        let hit = Hit {
            t: 2.5,
            p: Vec3::new(1.0, 2.0, 3.0),
            n: Vec3::Y,
            uv: None
        };

        assert_eq!(hit.get_t(), 2.5);
    }
}
