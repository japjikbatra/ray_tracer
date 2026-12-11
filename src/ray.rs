use glam::{Mat4, Vec3};
use std::{fmt, ops::Add};

/*#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point(pub f32, pub f32, pub f32);

impl Point{
    pub fn add(&self, vector: Vec3) -> Point{
        let p = Point(self.0 + vector.x, self.1 + vector.y, self.2 + vector.z);
        p
    }
}*/

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Ray {
    //origin: Point, //at this time, origin point is a 3d tuple
    origin: Vec3,
    direction: Vec3, //direction unit vector is a 3d vector
}

//create an impl block to associate things with the Ray type
impl Ray{
    //implement a constructor new (does it take args --> yeah)
    pub fn new(origin: Vec3/*Point*/, direction: Vec3) -> Ray {
        Ray { 
            origin: origin, 
            direction: direction,
        }
    }

    //accessor methods
    pub fn get_origin(&self) -> Vec3 /*Point*/{
        self.origin
    }

    pub fn get_direction(&self) -> Vec3{
        self.direction
    }

    //evaluate a point of the ray given float t
    //meaning: given a ray and a magnitude (t), find the cartesian coodinates of that point
    //p(t) = o + td
    pub fn evaluate_point(&self, t: f32) -> Vec3 /*Point*/{
        //let p = (self.get_origin()).add(t*self.get_direction());
        let p = self.get_origin().add(t*self.get_direction());
        p
    }

    //tranform Ray using a 4x4 matrix
    pub fn transform(&self, matrix: Mat4) -> Ray{
        //convert ray origin and direction vector --> 
        //multiply with transformation vector separately --> 
        //convert output vectors back to ray
        /*
        let d = Vec4::new(self.direction.x, self.direction.y, self.direction.z, 0.0);
        let o: Vec4 = Vec4::new(self.origin.0, self.origin.1, self.origin.2, 1.0);
        let new_d = matrix * d;
        let new_o = matrix * o;
        let new_origin = Point(new_o.x, new_o.y, new_o.z);
        let new_direction = Vec3::new(new_d.x, new_d.y, new_d.z);
        */
        //let new_origin = matrix.transform_point3(Vec3::new(self.origin.0, self.origin.1, self.origin.2));
        let new_origin = matrix.transform_point3(self.origin);
        let new_direction = matrix.transform_vector3(self.direction);
        let r = Ray{
            //origin: Point(new_origin.x, new_origin.y, new_origin.z),
            origin: new_origin,
            direction: new_direction
        };
        r
    }
}

impl fmt::Display for Ray{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result{
        //let o1 = self.origin.0;
        //let o2 = self.origin.1;
        //let o3 = self.origin.2;
        let o1 = self.origin.x;
        let o2 = self.origin.y;
        let o3 = self.origin.z;

        let v1 = self.direction.x;
        let v2 = self.direction.y;
        let v3 = self.direction.z;

        write!(f, "The origin is: ({:.1}, {:.1}, {:.1})\n", o1, o2, o3)?;
        write!(f, "The vector is: <{:.1}, {:.1}, {:.1}>", v1, v2, v3)?;

        //not completely sure why it works after the Ok(())
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, println};

use super::*;

    #[test]
    fn get_ray_origin() {
        //let p = Point(0.0, 0.0, 0.0);
        let p = Vec3::new(0.0, 0.0, 0.0);
        let d = Vec3::new(1.0, 1.0, 1.0);
        let r = Ray{
            origin: p, 
            direction: d
        };
        assert_eq!(r.get_origin(), p);
    }

    #[test]
    fn get_ray_direction() {
        //let p = Point(0.0, 0.0, 0.0);
        let p = Vec3::new(0.0, 0.0, 0.0);
        let d = Vec3::new(1.0, 1.0, 1.0);
        let r = Ray::new(p, d);
        assert_eq!(r.get_direction(), d);
    }

    #[test]
    fn evaluate_point_check() {
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let t: f32 = 3.0;
        let p = r.evaluate_point(t); 
        assert_eq!(p, Vec3::new(3.0, 3.0, 3.0));
    }

    #[test]
    fn transform_test() {
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let m = Mat4::from_translation(Vec3::new(4.0, 2.0, 3.0));
        assert_eq!(r.transform(m), Ray::new(Vec3::new(4.0, 2.0, 3.0), Vec3::new(1.0, 1.0, 1.0)));
    }

    #[test]
    fn display_check() {
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        println!("{}", r);
        let text = format!("{}", r);
        assert_eq!(text, "The origin is: (0.0, 0.0, 0.0)\nThe vector is: <1.0, 1.0, 1.0>");
    }    
}