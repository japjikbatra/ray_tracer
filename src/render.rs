
use crate::camera::{Camera};
use crate::ray::{Ray};
use crate::film::{Film, Color};
use crate::sphere::{Sphere};
use crate::shape::{Transform, Shape, Hit};
use crate::scene::{Light, Scene};
use crate::material::{Material};
use glam::Vec3;
use image::metadata::Orientation;
use rand::random;


/// # Render loop
/// Goes through every pixel and shoots ray and returns the rearest intersecting pixel
pub fn render(camera: Camera, scene: &Scene, width: u32, height: u32, background: Color, lights: &Vec<Light>, ambient: Color) -> Film{    
    let mut film = Film::new(width, height);

    for row in 0..height{
        for column in 0..width{
            //for every pixel shoot a ray
            let s = column as f32/width as f32;
            let t = 1.0 - (row as f32/height as f32);

            // let ray = camera.camera_ray(s, t);
            let ray = camera.camera_ray_with_dof(s, t);

            let mut nearest_p = f32::INFINITY;
            let mut p_color = background;

            for shape in &scene.shapes{
                //don't need to check if the point is closer bc the max depth allowed is the closest point to date
                if let Some(some_hit) = shape.hit(ray.get_origin(), ray.get_direction(), 0.01, nearest_p){ 
                    nearest_p = some_hit.get_t();

                    //texture stuff per pixel
                    //store original material
                    let orig_mat = shape.get_material();
                    //compute diffuse color at the point
                    let diffuse_col = shape.get_color_at_p(some_hit.get_p());
                    //construct new material strcut for the shade_pixel (note: textured_material might just be the original material)
                    let textured_material = Material::new(diffuse_col, orig_mat.get_specular(), orig_mat.get_shininess());

                    p_color = shade_pixel(textured_material, ray, some_hit, lights, background, ambient, scene);
                    // =  Color::new(shading.red + shape.get_color().red, shading.green + shape.get_color().green, shading.blue + shape.get_color().blue, shading.alpha + shape.get_color().alpha);
                    //p_color = shape.get_color();
                }
            }

            film.set_pixel(column, row, p_color);
        }
    }

    film
}

///render with samples
pub fn render_with_samples(camera: Camera, scene: &Scene, width: u32, height: u32, background: Color, lights: &Vec<Light>, ambient: Color, samples_per_pixel: u32,) -> Film {
    //take the sqrt of samples per pixel to make a grid (other option, ask for the dimensions?)
    let grid_size = (samples_per_pixel as f32).sqrt() as u32;

    let mut film = Film::new(width, height);

    for row in 0..height {
        for column in 0..width {
            let mut pixel_color = Color::new(
                0.0,
                0.0,
                0.0,
                0.0,
            );

            //for each subpiexl in grid --> we have a grid because we don't want all samples to accidentally cluster into 1 area --> guarantees coverage
            for i in 0..grid_size {
                for j in 0..grid_size {
                    //compute the offset (within the subpixel?) --> need to change up that pattern so that the color is not deterministic
                    //the offset is the offset within the pixel 0-1.  s.t. a number btwn [0.0-0.25] would refer to somewhere in column 1 out of 4 total
                    let j_offset = (j as f32 + rand::random::<f32>()) / grid_size as f32;
                    let i_offset = (i as f32 + rand::random::<f32>()) / grid_size as f32;

                    //add the offest to s and t
                    let s = (column as f32 + j_offset) / width as f32;
                    let t = 1.0 - (row as f32 + i_offset) / height as f32;

                    //get ray
                    // let ray = camera.camera_ray(s, t);
                    //camera ray using depth of field
                    let ray = camera.camera_ray_with_dof(s, t);

                    //basically same stuff
                    let mut nearest_p = f32::INFINITY;
                    let mut sample_color = background;

                    for shape in &scene.shapes {
                        if let Some(hit) = shape.hit(ray.get_origin(), ray.get_direction(), 0.01, nearest_p) {
                            nearest_p = hit.get_t();

                            let original_material = shape.get_material();
                            let diffuse_color = shape.get_color_at_p(hit.get_p());

                            let textured_material = Material::new(diffuse_color, original_material.get_specular(), original_material.get_shininess());

                            sample_color = shade_pixel(textured_material, ray, hit, lights, background, ambient, scene);
                        }
                    }

                    //aggreagate the color by channels
                    pixel_color.red += sample_color.red;
                    pixel_color.green += sample_color.green;
                    pixel_color.blue += sample_color.blue;
                    pixel_color.alpha += sample_color.alpha;
                }
            }

            let sample_count = samples_per_pixel as f32;

            //normalize color values
            pixel_color.red /= sample_count;
            pixel_color.green /= sample_count;
            pixel_color.blue /= sample_count;
            pixel_color.alpha /= sample_count;

            film.set_pixel(column, row, pixel_color);
        }
    }

    film
}


///calculates the color of the pixel at the intersection point based on Material using blinn phong shading + shading arithmetic
pub fn shade_pixel(material: Material, ray: Ray, hit: Hit, lights: &Vec<Light>, background: Color, ambient: Color, scene: &Scene) -> Color{
    //if there was a hit
    if let h = hit{
        //From the hit, get the point p, the unit normal n
        let p = h.get_p();
        let n = h.get_n();

        //Get the material: ka, kd, ks, p

        let alph = ambient.alpha;

        let diffuse_col = material.get_diffuse();
        let k_d = Vec3::new(diffuse_col.red, diffuse_col.green, diffuse_col.blue);

        let k_a = k_d;
        let i_a = Vec3::new(ambient.red, ambient.green, ambient.blue);


        let spec_col = material.get_specular();
        let k_s = Vec3::new(spec_col.red, spec_col.green, spec_col.blue);
        let phong = material.get_shininess();

        //compute v --> unit vector from p toward eye
        let eye = ray.get_origin();
        let v = (eye - p).normalize();

        //Compute ambient term: L = ka * Ia
        let ambient = k_a * i_a;

        let mut shading = ambient;

        //old light code
        // //given the global positions of all lights
        // for light in lights{
        //     //compute the light vector (given the shading point, and light point)
        //     let l = (light.get_pos() - p).normalize();

        //     //shadowss
        //     let light_distance = (light.get_pos() - p).length();
        //     let shadow_origin = p + n * 0.001;


            
        //     //used ai to help with generating syntax for this
        //     let in_shadow = scene.shapes.iter().any(|other_shape| {
        //         other_shape
        //             .hit(
        //                 shadow_origin,
        //                 l,
        //                 0.001,
        //                 light_distance,
        //             )
        //             .is_some()
        //     });

        //     if in_shadow {
        //         continue;
        //     }



        //     //compute h = norm(v + l)
        //     let h = (v+l).normalize();


        //     //ADD DIFFUSE TERM: kd I max(0, n · l)
        //     //max(0, n.dot(l))
        //     let mut temp = n.dot(l);
        //     if(temp<0.0){
        //         temp = 0.0;
        //     }
        //     //5. For each light in the scene: add kd I max(0, n · l) to L
        //     shading = shading + k_d * light.get_intensity() * temp;

        //     //ADD SPECULAR TERM: ks I max(0, n · h)p 
        //     let mut temp2 = n.dot(h);
        //     if(temp2<0.0){
        //         temp2 = 0.0;
        //     }
        //     shading = shading + k_s * light.get_intensity() * temp2.powf(phong);

        // }


        for light in lights {
            //get all the samples points for the light (will be 1 if point light)
            let light_samples = light.sample_points();
            //store number of samples
            let sample_count = light_samples.len() as f32;

            //create a light_shading vector that accumulates the light from all the samples
            let mut light_shading = Vec3::ZERO;

            //for each light sample --> similar logic
            for light_position in light_samples {
                //compute the light vector given the shadind point and light point
                let to_light = light_position - p;
                //normalize
                let l = to_light.normalize();

                //shadowss
                let light_distance = to_light.length();
                //move slightly away from the surface (epsilon)
                let shadow_origin = p + n * 0.001;

                //used ai for this
                // Cast a shadow ray toward this particular light sample
                let in_shadow = scene.shapes.iter().any(|other_shape| {
                    other_shape
                        .hit(
                            shadow_origin,
                            l,
                            0.001,
                            light_distance,
                        )
                        .is_some()
                });

                // This light sample is blocked
                if in_shadow {
                    continue;
                }

                //compute h = norm(v + l) --> blinn phone half vector
                let h = (v + l).normalize();


                //ADD DIFFUSE TERM: kd I max(0, n · l)
                let diffuse_amount = n.dot(l).max(0.0); //
                light_shading += k_d * light.get_intensity() * diffuse_amount;

                //ADD SPECULAR TERM: ks I max(0, n · h)p 
                let specular_amount = n.dot(h).max(0.0).powf(phong);
                light_shading += k_s * light.get_intensity() * specular_amount;
            }

            //average the contributions from all light samples to get final shading value --> its like some samples might be blocked but not all will causing soft shadows??
            shading += light_shading / sample_count;
        }


        //○ 6. Clamp L to [0, 1] and store it in the pixel
        let lam = shading.clamp(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        return Color::new(lam.x, lam.y, lam.z, alph)
        
    } 
    //if no hit, return background color
    background

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::film::Color;
    use crate::material::Material;
    use crate::ray::Ray;
    use crate::scene::{Light, Scene};
    use crate::shape::{Hit, Transform};
    use crate::sphere::Sphere;
    use glam::Vec3;

    fn test_hit() -> Hit {
        Hit {
            t: 1.0,
            p: Vec3::ZERO,
            n: Vec3::Y,
            uv: None
        }
    }

    fn test_material(diffuse: Color, specular: Color) -> Material {
        Material::new(diffuse, specular, 32.0)
    }

    fn empty_scene() -> Scene {
        Scene::new()
    }

    #[test]
    fn ambient_light_colors_the_surface() {
        let scene = empty_scene();

        let result = shade_pixel(
            test_material(
                Color::new(1.0, 0.0, 0.0, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
            ),
            Ray::new(Vec3::new(0.0, 1.0, 0.0), -Vec3::Y),
            test_hit(),
            &vec![],
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            &scene,
        );

        assert_eq!(result, Color::new(1.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn diffuse_light_illuminates_front_of_surface() {
        let scene = empty_scene();

        let light = Light::new(
            Vec3::new(0.0, 1.0, 0.0),
            1.0,
        );

        let result = shade_pixel(
            test_material(
                Color::new(1.0, 1.0, 1.0, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
            ),
            Ray::new(Vec3::new(0.0, 1.0, 0.0), -Vec3::Y),
            test_hit(),
            &vec![light],
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(0.0, 0.0, 0.0, 1.0),
            &scene,
        );

        assert_eq!(result, Color::new(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn light_behind_surface_produces_no_diffuse_light() {
        let scene = empty_scene();

        let light = Light::new(
            Vec3::new(0.0, -1.0, 0.0),
            1.0,
        );

        let result = shade_pixel(
            test_material(
                Color::new(1.0, 1.0, 1.0, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
            ),
            Ray::new(Vec3::new(0.0, 1.0, 0.0), -Vec3::Y),
            test_hit(),
            &vec![light],
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(0.0, 0.0, 0.0, 1.0),
            &scene,
        );

        assert_eq!(result, Color::new(0.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn specular_highlight_is_added() {
        let scene = empty_scene();

        let light = Light::new(
            Vec3::new(0.0, 1.0, 0.0),
            1.0,
        );

        let result = shade_pixel(
            test_material(
                Color::new(0.0, 0.0, 0.0, 1.0),
                Color::new(1.0, 1.0, 1.0, 1.0),
            ),
            Ray::new(Vec3::new(0.0, 1.0, 0.0), -Vec3::Y),
            test_hit(),
            &vec![light],
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(0.0, 0.0, 0.0, 1.0),
            &scene,
        );

        assert_eq!(result, Color::new(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn object_blocks_light_and_creates_shadow() {
        let mut scene = Scene::new();

        let blocker = Sphere::new(
            Vec3::new(0.0, 0.5, 0.0),
            0.2,
            Color::new(1.0, 1.0, 1.0, 1.0),
            Transform::new(
                Vec3::ZERO,
                Vec3::ZERO,
                Vec3::ONE,
            ),
            test_material(
                Color::new(1.0, 1.0, 1.0, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
            ),
        );

        scene.add_shape(blocker);

        let light = Light::new(
            Vec3::new(0.0, 1.0, 0.0),
            1.0,
        );

        let result = shade_pixel(
            test_material(
                Color::new(1.0, 1.0, 1.0, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
            ),
            Ray::new(Vec3::new(0.0, 1.0, 0.0), -Vec3::Y),
            test_hit(),
            &vec![light],
            Color::new(0.0, 0.0, 0.0, 1.0),
            Color::new(0.0, 0.0, 0.0, 1.0),
            &scene,
        );

        assert_eq!(result, Color::new(0.0, 0.0, 0.0, 1.0));
    }
}