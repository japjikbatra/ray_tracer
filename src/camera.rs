use glam::{Vec3};
use crate::ray::{Ray};

/// ## Represents Camera
/// Origin is the eye, u points right, v points up (in relation to camera), w points backwards, 
/// lower_left is the bottom left of the view plane, horizontal and vertical are the width/height of the viewplane
pub struct Camera{
    origin: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    //added these
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,

    //add depth of field parameters
    lens_radius: f32,
    focus_distance: f32,
}

impl Camera{
    ///## Camera Constructor
    /// calculates the orthoronmal basis
    pub fn new(eye:Vec3, target: Vec3, up:Vec3, vfov_deg: f32, aspect:f32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_h = 2.0 * h; // view-plane height at d = 1
        let viewport_w = aspect * viewport_h; // ...and its width
        // orthonormal basis (right-handed; the camera looks down -w)
        let w = (eye - target).normalize(); // backward
        let u = up.cross(w).normalize(); // right
        let v = w.cross(u); // true up (already unit)

        let horizontal = u * viewport_w;
        let vertical = v * viewport_h;

        let lower_left = eye - w - (viewport_h/2.0)*v - (viewport_w/2.0)*u;

        //note: lens radius = 0 because normal pinhole camera like we had.
        Self { origin: eye, u, v, w, lower_left, horizontal, vertical, lens_radius: 0.0, focus_distance: 1.0}
    } 

    ///## Camera ray
    /// Shoots a ray in each pixel of viewplane
    pub fn camera_ray(&self, s: f32, t: f32) -> Ray {
        // point on the viewport this pixel looks through
        let p = self.lower_left + s * self.horizontal + t * self.vertical;

        let direction = (p-self.origin).normalize();
        // perspective: every ray leaves the eye
        Ray::new(self.origin, direction)
        // origin direction (not normalized) --> now normalized
    }

    /*pub fn get_eye(&self) -> Vec3{
        self.origin
    }

    pub fn get_direction(&self) -> Vec3{
        -self.w
    }*/

}

#[cfg(test)]
mod tests {
    use std::print;

use super::*;
    use glam::Vec3;

    #[test]
    fn center_ray_points_toward_target() {
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 3.0),
            Vec3::Y,
            60.0,
            1.0,
        );

        let ray = camera.camera_ray(0.5, 0.5);

        // Camera is looking toward positive z.
        assert!((ray.get_direction() - Vec3::new(0.0, 0.0, 1.0)).length() < 0.0001);
    }

    #[test]
    fn ray_direction_is_normalized() {
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 3.0),
            Vec3::Y,
            60.0,
            1.0,
        );

        let ray = camera.camera_ray(0.0, 0.0);

        assert!((ray.get_direction().length() - 1.0).abs() < 0.0001);
    }

    // #[test]
    // fn right_side_of_image_points_toward_positive_x() {
    //     let camera = Camera::new(
    //         Vec3::ZERO,
    //         Vec3::new(0.0, 0.0, 3.0),
    //         Vec3::Y,
    //         60.0,
    //         1.0,
    //     );

    //     let ray = camera.camera_ray(1.0, 0.5);
    //     println!("x direction: {}", ray.get_direction().x);
    //     assert!(ray.get_direction().x > 0.0);
    // }

    #[test]
    fn viewplane_is_in_front_of_camera() {
        let eye = Vec3::ZERO;
        let target = Vec3::new(0.0, 0.0, 3.0);
        let forward = (target - eye).normalize();

        let camera = Camera::new(
            eye,
            target,
            Vec3::Y,
            60.0,
            1.0,
        );

        let center_of_viewplane =
            camera.lower_left
            + 0.5 * camera.horizontal
            + 0.5 * camera.vertical;

        let camera_to_viewplane = center_of_viewplane - eye;

        // It should be one unit in front of the camera.
        assert!((camera_to_viewplane.dot(forward) - 1.0).abs() < 0.0001);
    }
}