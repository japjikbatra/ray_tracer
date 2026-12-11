use glam::{Vec3, Vec2};
use std::f32::consts::{PI, TAU};
use crate::{film::Color, ray::Ray};
use crate::{shape::Hit, shape::Shape, shape::Transform};
use crate::{material::Material};
use image::RgbImage;

/// ## Sphere struct
/// c = center represented as vector.
/// r = radius represted as a f32 number because it is a distance.
/// color = Color from film struct
pub struct Sphere{
    c: Vec3,
    r: f32, //radius is a number bc its a distance
    color: Color,
    transform: Transform,
    material: Material,
    texture: Option<RgbImage>, //added texture option to sphere
}

// /// ## Hit struct to get point of intersection where t is the distance, p is the actual point, n is the surface normal
// pub struct Hit {
//     pub t: f32, // ray parameter at the hit
//     pub p: Vec3, // hit point = e + t * d
//     pub n: Vec3, // unit surface normal at p
// }

// impl Hit {
//     /// gets distance at which it intersects
//     pub fn get_t(&self) -> f32{
//         self.t
//     }
// }

impl Sphere { // center c, radius r
    /// constructor for sphere
    pub fn new(c: Vec3, r: f32, color: Color, transform: Transform, material: Material) -> Self{
         Sphere { 
            c: c, 
            r: r,
            color: color,
            transform: transform,
            material: material,
            texture: None,
        }
    }

    //takes in an rgb image and returns a new sphere object that has that texture info inside of it
    pub fn with_texture(mut self, image: RgbImage) -> Self {
        self.texture = Some(image);
        self
    }

}

// When a ray hits the surface, you turn the hit point (x, y, z) into two
// numbers (u, v), each between 0 and 1. Those two numbers tell you where to look in the picture. The pixel
// you find there becomes the diffuse color in your Phong shader.

// spherical; n = unit vector from the center to p
pub fn spherical_uv(n: Vec3) -> Vec2 { //takes in the hit point
    let phi = (-n.z).atan2(n.x).rem_euclid(TAU);
    let theta = n.y.clamp(-1.0, 1.0).acos(); // 0 at the north pole
    //spherical coordinates (one angle goes around sphere, other angle goes pole to pole)
    //converts to normalized values 0-1 --> (u, v)
    Vec2::new(phi / TAU, theta / PI)
}

impl Shape for Sphere{
    /// color getter method
    fn get_color(&self) -> Color{
        self.color
    }

    ///get material method
    fn get_material(&self) -> Material {
        self.material
    }
    
    ///intersection method for sphere, returns hit
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let ec = e - self.c; //distance to center from eye
        let a = d.dot(d); // A
        let b = 2.0 * d.dot(ec); // B
        let c = ec.dot(ec) - self.r * self.r; // C
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 { 
            return None; 
        } // the ray misses
        let sq = disc.sqrt();
        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // ...else the far root
            if t < t_min || t > t_max { 
                return None; 
            }
        }
        let p = e + t * d;

        let n = (p - self.c) / self.r;

        //added uv
        let uv = spherical_uv(n);

        Some(Hit { 
            t, 
            p, 
            n: (p - self.c) / self.r,
            uv: Some(uv)
            }
        )
    }

    ///get transform method
    fn transform(&self) -> Transform {
        self.transform
    }


    //gets the color at a point using the rgb image (used AI help for rgb image stuff)
    fn get_color_at_p(&self, p: Vec3) -> Color {
        //if texture is None --> return normal color each time
        let Some(image) = &self.texture else {
            return self.color;
        };

        //the normal
        let n = ((p - self.c) / self.r).normalize();
        //the uv
        let uv = spherical_uv(n);

        //the x in the image
        let x = (uv.x * (image.width() - 1) as f32) as u32;

        //the y in the image
        let y = (uv.y * (image.height() - 1) as f32) as u32;

        let pixel = image.get_pixel(x, y);

        Color::new(
            pixel[0] as f32 / 255.0,
            pixel[1] as f32 / 255.0,
            pixel[2] as f32 / 255.0,
            1.0,
        )
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;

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

    #[test]
    fn ray_hits_sphere() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, 5.0),
            1.0,
            Color::new(1.0, 0.0, 0.0, 1.0),
            identity_transform(),
            test_material(),
        );

        let hit = sphere
            .hit(
                Vec3::ZERO,
                Vec3::new(0.0, 0.0, 1.0),
                0.001,
                f32::INFINITY,
            )
            .expect("Ray should hit sphere");

        assert!((hit.get_t() - 4.0).abs() < 0.0001);
        assert!((hit.p - Vec3::new(0.0, 0.0, 4.0)).length() < 0.0001);
    }

    #[test]
    fn ray_misses_sphere() {
        let sphere = Sphere::new(
            Vec3::new(2.0, 0.0, 5.0),
            1.0,
            Color::new(1.0, 0.0, 0.0, 1.0),
            identity_transform(),
            test_material(),
        );

        let hit = sphere.hit(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 1.0),
            0.001,
            f32::INFINITY,
        );

        assert!(hit.is_none());
    }

    #[test]
    fn t_range_rejects_hit() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, 5.0),
            1.0,
            Color::new(1.0, 0.0, 0.0, 1.0),
            identity_transform(),
            test_material(),
        );

        let hit = sphere.hit(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 1.0),
            4.1,
            5.9,
        );

        assert!(hit.is_none());
    }

    #[test]
    fn ray_starting_inside_sphere_hits_far_side() {
        let sphere = Sphere::new(
            Vec3::ZERO,
            1.0,
            Color::new(1.0, 0.0, 0.0, 1.0),
            identity_transform(),
            test_material(),
        );

        let hit = sphere
            .hit(
                Vec3::ZERO,
                Vec3::new(1.0, 0.0, 0.0),
                0.001,
                f32::INFINITY,
            )
            .expect("Ray should hit sphere");

        assert!((hit.get_t() - 1.0).abs() < 0.0001);
    }
}