mod ray; //declare ray.rs is a module (this is the module not the struct)
mod camera;
mod film;
mod render;
mod sphere;
mod plane;
mod shape;
mod scene;
mod material;
mod polymesh;
mod obj;

use std::{println, vec};
use std::fs;

use ray::{Ray/*, Point*/};
use glam::{Vec3, Mat4};
use crate::camera::Camera;
use crate::sphere::{Sphere};
use crate::film::{Color};
use crate::render::{render, render_with_samples};
use crate::plane::{Plane};
use crate::shape::{Hit, Transform};
use crate::scene::{Scene, Light};
use crate::material::{Material};
use crate::polymesh::{Polymesh};
use crate::polymesh::{
    edge_map,
    vertex_map,
    neighbours
};
use crate::obj::{load_obj};




// fn make_smooth_test_mesh() -> Polymesh {
//     use std::f32::consts::PI;

//     let segments: usize = 16;
//     let radius = 3.0;
//     let height = 2.0;

//     let mut vertices = Vec::new();
//     let mut triangles = Vec::new();

//     // Create two rows of vertices along a curved arc
//     for i in 0..=segments {
//         let fraction = i as f32 / segments as f32;
//         let theta = -PI / 3.0 + (2.0 * PI / 3.0) * fraction;

//         let x = radius * theta.sin();
//         let z = radius * theta.cos();

//         vertices.push(Vec3::new(x, -height / 2.0, z));
//         vertices.push(Vec3::new(x,  height / 2.0, z));
//     }

//     // Connect neighboring vertices into triangles
//     for i in 0..segments {
//         let bottom_left = (2 * i) as u32;
//         let top_left = bottom_left + 1;
//         let bottom_right = bottom_left + 2;
//         let top_right = bottom_left + 3;

//         triangles.push([bottom_left, bottom_right, top_right]);
//         triangles.push([bottom_left, top_right, top_left]);
//     }

//     let color = Color::new(0.2, 0.5, 1.0, 1.0);

//     // Empty normals causes Polymesh::new to calculate them automatically
//     Polymesh::new(
//         vertices,
//         triangles,
//         Vec::new(),
//         color,
//         Transform::new(
//             Vec3::ZERO,
//             Vec3::ZERO,
//             Vec3::ONE,
//         ),
//         Material::new(
//             color,
//             Color::new(1.0, 1.0, 1.0, 1.0),
//             32.0,
//         ),
//     )
// }


// fn make_large_pyramid() -> Polymesh {
//     let color = Color::new(0.9, 0.25, 0.05, 1.0);

//     let vertices = vec![
//     // Front face
//     Vec3::new(-4.0, 0.0, -4.0),
//     Vec3::new( 0.0, 8.0,  0.0),
//     Vec3::new( 4.0, 0.0, -4.0),

//     // Right face
//     Vec3::new( 4.0, 0.0, -4.0),
//     Vec3::new( 0.0, 8.0,  0.0),
//     Vec3::new( 4.0, 0.0,  4.0),

//     // Back face
//     Vec3::new( 4.0, 0.0,  4.0),
//     Vec3::new( 0.0, 8.0,  0.0),
//     Vec3::new(-4.0, 0.0,  4.0),

//     // Left face
//     Vec3::new(-4.0, 0.0,  4.0),
//     Vec3::new( 0.0, 8.0,  0.0),
//     Vec3::new(-4.0, 0.0, -4.0),

//     // Bottom triangle 1
//     Vec3::new(-4.0, 0.0, -4.0),
//     Vec3::new( 4.0, 0.0, -4.0),
//     Vec3::new( 4.0, 0.0,  4.0),

//     // Bottom triangle 2
//     Vec3::new(-4.0, 0.0, -4.0),
//     Vec3::new( 4.0, 0.0,  4.0),
//     Vec3::new(-4.0, 0.0,  4.0),
// ];

// let triangles = vec![
//     [0, 1, 2],       // front
//     [3, 4, 5],       // right
//     [6, 7, 8],       // back
//     [9, 10, 11],     // left
//     [12, 13, 14],    // bottom
//     [15, 16, 17],    // bottom
// ];

//     Polymesh::new(
//         vertices,
//         triangles,
//         Vec::new(), // automatically calculate normals
//         color,
//         Transform::new(
//             Vec3::ZERO,
//             Vec3::ZERO,
//             Vec3::ONE,
//         ),
//         Material::new(
//             color,
//             Color::new(1.0, 1.0, 1.0, 1.0),
//             32.0,
//         ),
//     )
// }


fn main() {
    // let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    // println!("{}", r);
    // let o = r.get_origin();
    // println!("Origin Point: ({}, {}, {})", o.x, o.y, o.z);
    // let d = r.get_direction();
    // println!("Direction Vector: {}", d);
    // let p = r.evaluate_point(4.0); 
    // println!("Point when t=4.0: ({}, {}, {})", p.x, p.y, p.z);
    // let n = r.transform(  Mat4::from_translation( Vec3::new(4.0, 2.0, 3.0))   );
    // println!("Transformed:\n{}", n);
    
    //set up a scene wiith 3 spheres (diff colors)
    let width = 1024;
    let height = 768;
    let aspect = width as f32/height as f32;

    let background = Color::new(0.4, 0.9, 1.0, 1.0);

    //create 3 diff spheres
    let sphere1 = Sphere::new(
        Vec3::new(-3.0, 4.0, 50.0), 
        10.0, 
        Color::new(1.0, 0.0, 0.0, 1.0), 
        Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), 
        Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 100.0)
    );
    let sphere2 = Sphere::new(
        Vec3::new(-4.0,  20.0, 70.0), 
        10.0, 
        Color::new(0.0, 1.0, 0.0, 1.0), 
        Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        Material::new(Color::new(0.0, 1.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 100.0)
    );
    let sphere3 = Sphere::new(
        Vec3::new(5.0, -3.0, 30.0), 
        10.0, 
        Color::new(0.0, 0.0, 1.0, 1.0), 
        Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        Material::new(Color::new(0.0, 0.0, 1.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 100.0)
    );
    let sphere4 = Sphere::new(
        Vec3::new(-15.0, -3.0, 40.0), 
        5.0, 
        Color::new(0.0, 0.7, 0.5, 1.0), 
        Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        Material::new(Color::new(0.0, 0.7, 0.50, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 100.0)
    );


    let plane1 = Plane::new(
        Vec3::new(0.0, -13.0, 0.0), // point on the plane
        Vec3::new(0.0, 1.0, 0.0),   // points upward
        Color::new(0.5, 0.5, 0.5, 1.0),
        Transform::new(
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
        ),
        Material::new(
            Color::new(0.5, 0.5, 0.5, 1.0), // diffuse gray
            Color::new(0.2, 0.2, 0.2, 1.0), // small specular highlight
            32.0,
        ),
    );

    let lights = vec![
    Light::new(
        Vec3::new(-20.0, 40.0, 25.0),
        0.6,
    ),
    Light::new(
        Vec3::new(20.0, 40.0, 25.0),
        0.6,
    ),
    ];

    let ambient = Color::new(
        0.1,
        0.1,
        0.1,
        1.0,
    );

    let mut scene = Scene::new();
    scene.add_shape(sphere1);
    scene.add_shape(sphere2);
    scene.add_shape(sphere3);
    scene.add_shape(sphere4);
    scene.add_shape(plane1);


    let final_quality = true;

// Quick preview first, then change this to true for the poster image.
let (hero_width, hero_height, pixel_samples, light_samples, filename) =
    if final_quality {
        (1024, 768, 32, 8, "hero_final.png")
    } else {
        (512, 384, 16, 4, "hero_quick.png")
    };

let hero_lights = vec![
    Light::area(
        Vec3::new(0.0, 40.0, 25.0),
        Vec3::new(4.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 4.0),
        1.2,
        light_samples,
    ),
];

let hero_camera = Camera::new(
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.0, 0.0, 50.0),
    Vec3::new(0.0, 1.0, 0.0),
    60.0,
    hero_width as f32 / hero_height as f32,
)
.with_depth_of_field(
    0.35, // lens radius
    70.0, // focus distance near the green sphere
);

let hero_film = render_with_samples(
    hero_camera,
    &scene,
    hero_width,
    hero_height,
    background,
    &hero_lights,
    ambient,
    pixel_samples,
);

hero_film.save(filename).unwrap();
println!("Saved {}", filename);

    
    let sample_counts = [1, 2, 4, 8];

    for samples_per_side in sample_counts {
        let strip_lights = vec![
            Light::area(
                Vec3::new(0.0, 40.0, 25.0), // same center
                Vec3::new(4.0, 0.0, 0.0),   // same width
                Vec3::new(0.0, 0.0, 4.0),   // same height
                1.2,                        // same intensity
                samples_per_side,
            ),
        ];

        let strip_camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 50.0),
            Vec3::new(0.0, 1.0, 0.0),
            60.0,
            aspect,
        );

        // Use the regular renderer so we isolate
        // area-light sampling from camera sampling.
        let strip_film = render(
            strip_camera,
            &scene,
            width,
            height,
            background,
            &strip_lights,
            ambient,
        );

        let filename = format!(
            "soft_shadow_{}x{}.png",
            samples_per_side,
            samples_per_side
        );

        strip_film.save(&filename).unwrap();
    }


    let camera1 = Camera::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 50.0), Vec3::new(0.0, 1.0, 0.0), 60.0, aspect);
    let film1 = render(camera1, &scene, width, height, background, &lights, ambient);
    film1.save("image1.png").unwrap();

    

    let camera1_aa = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    );

    let film1_aa = render_with_samples(
        camera1_aa,
        &scene,
        width,
        height,
        background,
        &lights,
        ambient,
        16,
    );

    film1_aa.save("spheres_4.png").unwrap();


    //rect area light testing
    let soft_lights = vec![
        Light::area(
            Vec3::new(-20.0, 40.0, 25.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            0.6,
            8,
        ),
        Light::area(
            Vec3::new(20.0, 40.0, 25.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            0.6,
            8,
        ),
    ];

    let ambient = Color::new(
        0.1,
        0.1,
        0.1,
        1.0,
    );



    // Soft-shadow version
    let camera_soft = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    );

    let soft_film = render(
        camera_soft,
        &scene,
        width,
        height,
        background,
        &soft_lights,
        ambient,
    );

    soft_film
        .save("spheres_soft_shadows.png")
        .unwrap();   


        
    //depth of field stuff

    let lights = vec![
    Light::new(
        Vec3::new(-20.0, 40.0, 25.0),
        0.6,
    ),
    Light::new(
        Vec3::new(20.0, 40.0, 25.0),
        0.6,
    ),
    ];

    let ambient = Color::new(
        0.1,
        0.1,
        0.1,
        1.0,
    );


    let camera_dof = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    ).with_depth_of_field(
        0.4,  // lens radius
        50.0, // focus distance
    );

    let film_dof = render_with_samples(
        camera_dof,
        &scene,
        width,
        height,
        background,
        &lights,
        ambient,
        64,
    );

    film_dof
        .save("spheres_dof_1.png")
        .unwrap();



    let camera_dof = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    ).with_depth_of_field(
        0.4,  // lens radius
        30.0, // focus distance
    );

    let film_dof = render_with_samples(
        camera_dof,
        &scene,
        width,
        height,
        background,
        &lights,
        ambient,
        64,
    );

    film_dof
        .save("spheres_dof_2.png")
        .unwrap();


    let camera_dof = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    ).with_depth_of_field(
        0.4,  // lens radius
        70.0, // focus distance
    );

    let film_dof = render_with_samples(
        camera_dof,
        &scene,
        width,
        height,
        background,
        &lights,
        ambient,
        64,
    );

    film_dof
        .save("spheres_dof_3.png")
        .unwrap();



    let width = 1024;
    let height = 768;
    let aspect = width as f32 / height as f32;

    // false = quick preview
    // true  = final-quality hero image
    let final_quality = false;

    let (
        width,
        height,
        pixel_samples,
        light_samples_per_side,
        output_file,
    ) = if final_quality {
        (
            1024u32,
            768u32,
            64u32, // camera/lens samples per pixel
            8u32,  // 8 x 8 area-light samples
            "hero_final.png",
        )
    } else {
        (
            512u32,
            384u32,
            16u32, // faster preview
            4u32,  // 4 x 4 area-light samples
            "hero_quick.png",
        )
    };

    let aspect = width as f32 / height as f32;

    scene.add_shape(plane1);

    let hero_lights = vec![
        Light::area(
            Vec3::new(0.0, 40.0, 25.0), // light center
            Vec3::new(4.0, 0.0, 0.0),   // half-width
            Vec3::new(0.0, 0.0, 4.0),   // half-height
            1.2,                         // intensity
            light_samples_per_side,
        ),
    ];

    let hero_camera = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 50.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect,
    )
    .with_depth_of_field(
        0.35, // lens radius
        70.0, // focus distance; focuses on the green sphere
    );

    let hero_film = render_with_samples(
        hero_camera,
        &scene,
        width,
        height,
        background,
        &hero_lights,
        ambient,
        pixel_samples,
    );

    hero_film.save(output_file).unwrap();

    println!("Saved {}", output_file);

    return;




















//     let lights = vec![
//     Light::new(
//         Vec3::new(-20.0, 40.0, 25.0),
//         0.7,
//     ),
//     Light::new(
//         Vec3::new(20.0, 10.0, 25.0),
//         0.6,
//     ),
//     ];

//     let camera2 = Camera::new(Vec3::new(10.0, 4.0, -6.0), Vec3::new(0.0, 0.0, 50.0), Vec3::new(0.0, 1.0, 0.0), 60.0, aspect);
//     let film2 = render(camera2, &scene, width, height, background, &lights, ambient);
//     film2.save("image2.png").unwrap();


//     let lights = vec![
//     Light::new(
//         Vec3::new(-20.0, 40.0, 25.0),
//         0.6,
//     ),
//     Light::new(
//         Vec3::new(20.0, 40.0, 25.0),
//         0.6,
//     ),
//     ];

//     //create 3 diff spheres
//     let sphere1 = Sphere::new(
//         Vec3::new(-3.0, 4.0, 50.0), 
//         10.0, 
//         Color::new(1.0, 0.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), 
//         Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(0.0, 0.0, 0.0, 0.0), 0.0)
//     );
//     let sphere2 = Sphere::new(
//         Vec3::new(-4.0,  20.0, 70.0), 
//         10.0, 
//         Color::new(0.0, 1.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(0.0, 1.0, 0.0, 1.0), Color::new(0.0, 0.0, 0.0, 0.0), 0.0)
//     );
//     let sphere3 = Sphere::new(
//         Vec3::new(5.0, -3.0, 30.0), 
//         10.0, 
//         Color::new(0.0, 0.0, 1.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(0.0, 0.0, 1.0, 1.0), Color::new(0.0, 0.0, 0.0, 0.0), 0.0)
//     );
//     let sphere4 = Sphere::new(
//         Vec3::new(-15.0, -3.0, 40.0), 
//         5.0, 
//         Color::new(0.0, 0.7, 0.5, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(0.0, 0.7, 0.50, 1.0), Color::new(0.0, 0.0, 0.0, 0.0), 0.0)
//     );


//     let mut scene = Scene::new();
//     scene.add_shape(sphere1);
//     scene.add_shape(sphere2);
//     scene.add_shape(sphere3);
//     scene.add_shape(sphere4);
//     scene.add_shape(plane1);

//     let camera3 = Camera::new(Vec3::new(-10.0, -3.0, -2.0), Vec3::new(0.0, 0.0, 50.0), Vec3::new(0.0, 1.0, 0.0), 60.0, aspect);
//     let film3 = render(camera3, &scene, width, height, background, &lights, ambient);
//     film3.save("image3.png").unwrap();



//     //create 3 diff spheres
//     let sphere1 = Sphere::new(
//         Vec3::new(-3.0, 4.0, 50.0), 
//         10.0, 
//         Color::new(1.0, 0.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), 
//         Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 30.0)
//     );
//     let sphere2 = Sphere::new(
//         Vec3::new(-4.0,  20.0, 70.0), 
//         10.0, 
//         Color::new(1.0, 0.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 70.0)
//     );
//     let sphere3 = Sphere::new(
//         Vec3::new(5.0, -3.0, 30.0), 
//         10.0, 
//         Color::new(1.0, 0.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 200.0)
//     );
//     let sphere4 = Sphere::new(
//         Vec3::new(-15.0, -3.0, 40.0), 
//         5.0, 
//         Color::new(1.0, 0.0, 0.0, 1.0), 
//         Transform::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
//         Material::new(Color::new(1.0, 0.0, 0.0, 1.0), Color::new(1.0, 1.0, 1.0, 1.0), 1000.0)
//     );


//     let mut scene = Scene::new();
//     scene.add_shape(sphere1);
//     scene.add_shape(sphere2);
//     scene.add_shape(sphere3);
//     scene.add_shape(sphere4);
//     scene.add_shape(plane1);


//     let camera4 = Camera::new(Vec3::new(-10.0, 10.0, -2.0), Vec3::new(0.0, 0.0, 50.0), Vec3::new(0.0, 1.0, 0.0), 60.0, aspect);
//     let film4 = render(camera4, &scene, width, height, background, &lights, ambient);
//     film4.save("image4.png").unwrap();



//     let vertices = vec![
//         Vec3::new(0.0, 0.0, 0.0),
//         Vec3::new(2.0, 0.0, 0.0),
//         Vec3::new(4.0, 0.0, 0.0),
//         Vec3::new(1.0, 1.8, 0.0),
//         Vec3::new(3.0, 1.8, 0.0),
//         Vec3::new(2.0, 3.6, 0.0),
//     ];

//     let normals = vec![Vec3::Z; 6];

//     let triangles = [
//         [0, 1, 3],
//         [1, 4, 3],
//         [1, 2, 4],
//         [3, 4, 5],
//     ];

//     let colors = [
//         Color::new(1.0, 0.0, 0.0, 1.0),
//         Color::new(0.0, 1.0, 0.0, 1.0),
//         Color::new(0.0, 0.0, 1.0, 1.0),
//         Color::new(1.0, 1.0, 0.0, 1.0),
//     ];

//     let mut scene = Scene::new();

//     for i in 0..4 {
//         let mesh = Polymesh::new(
//             vertices.clone(),
//             vec![triangles[i]],
//             normals.clone(),
//             colors[i],
//             Transform::new(
//                 Vec3::ZERO,
//                 Vec3::ZERO,
//                 Vec3::ONE,
//             ),
//             Material::new(
//                 colors[i],
//                 Color::new(1.0, 1.0, 1.0, 1.0),
//                 0.1,
//             ),
//         );

//         scene.add_shape(mesh);
//     }

//     // let mut scene = Scene::new();
//     // scene.add_shape(mesh);
//     scene.add_shape(plane1);

//     let camera5 = Camera::new(Vec3::new(2.0, 1.8, -10.0), Vec3::new(2.0, 1.8, 0.0), Vec3::new(0.0, 1.0, 0.0), 60.0, aspect);
//     let film5 = render(camera5, &scene, width, height, background, &lights, ambient);
//     film5.save("image5.png").unwrap();


// let pyramid = make_large_pyramid();

// let mut pyramid_scene = Scene::new();
// pyramid_scene.add_shape(pyramid);

// let pyramid_camera = Camera::new(
//     Vec3::new(12.0, 8.0, 14.0),
//     Vec3::new(0.0, 3.0, 0.0),
//     Vec3::Y,
//     60.0,
//     aspect,
// );

// let pyramid_film = render(
//     pyramid_camera,
//     &pyramid_scene,
//     width,
//     height,
//     background,
//     &lights,
//     ambient,
// );

// pyramid_film.save("large_pyramid.png").unwrap();

// let test_lights = vec![
//     Light::new(Vec3::new(-8.0, 4.0, 8.0), 1.5),
//     Light::new(Vec3::new(8.0, 1.0, 3.0), 0.4),
// ];


// let smooth_mesh = make_smooth_test_mesh();

// let mut smooth_scene = Scene::new();
// smooth_scene.add_shape(smooth_mesh);

// let smooth_camera = Camera::new(
//     Vec3::new(6.0, 2.0, 8.0),
//     Vec3::new(0.0, 0.0, 2.5),
//     Vec3::Y,
//     60.0,
//     aspect,
// );

// let smooth_film = render(
//     smooth_camera,
//     &smooth_scene,
//     width,
//     height,
//     background,
//     &test_lights,
//     ambient,
// );

// smooth_film.save("smooth_test.png").unwrap();


// // println!("Reading OBJ...");

// // let obj_text = std::fs::read_to_string("vase_on_table.obj")
// //     .expect("Could not read OBJ file");

// // let mtl_text = std::fs::read_to_string("vase_on_table.mtl").unwrap();

// // let start = std::time::Instant::now();
// // let obj_mesh = load_obj(&obj_text, &mtl_text);

// // let obj_lights = vec![
// //     Light::new(Vec3::new(-0.0, 15.0, -10.0), 1.5),
// //     Light::new(Vec3::new(-8.0, 8.0, -5.0), 0.8),
// // ];

// // println!("OBJ loaded in {:?}", start.elapsed());
// // println!("Starting render...");


// // let mut obj_scene = Scene::new();

// // for (name, mesh) in obj_mesh {
// //     println!("Adding {}", name);
// //     obj_scene.add_shape(mesh);
// // }


// // // let obj_camera = Camera::new(
// // //     Vec3::new(10.0, 7.0, 0.0), // camera in front
// // //     Vec3::new(0.0, 3.0, 0.0),   // look toward vase/table
// // //     Vec3::Y,
// // //     45.0,
// // //     aspect,
// // // );

// // let target = Vec3::new(0.0, 3.0, 0.0);

// // let camera_front = Camera::new(
// //     Vec3::new(10.0, 7.0, 0.0),
// //     target,
// //     Vec3::Y,
// //     45.0,
// //     aspect,
// // );

// // let camera_left = Camera::new(
// //     Vec3::new(7.0, 7.0, 7.0),
// //     target,
// //     Vec3::Y,
// //     45.0,
// //     aspect,
// // );

// // let camera_right = Camera::new(
// //     Vec3::new(7.0, 7.0, -7.0),
// //     target,
// //     Vec3::Y,
// //     45.0,
// //     aspect,
// // );


// // for (index, camera) in [
// //     camera_front,
// //     camera_left,
// //     camera_right,
// // ]
// // .into_iter()
// // .enumerate()
// // {
// //     let film = render(
// //         camera,
// //         &obj_scene,
// //         640,
// //         480,
// //         background,
// //         &obj_lights,
// //         Color::new(0.25, 0.25 ,0.25, 1.0)
// //     );

// //     let filename = format!("vase_angle_{}.png", index + 1);
// //     film.save(&filename).unwrap();
// //     println!("Rendered an image");
// // }


// // println!("Render finished");

// // // obj_film.save("obj_test.png").unwrap();

// let width = 1024;
// let height = 768;
// let aspect = width as f32 / height as f32;

// let background = Color::new(
//     0.0, 0.0, 0.0, 1.0
// );

// // Load the Earth texture
// let earth_image = image::open("earth-map.jpg")
//     .expect("Could not open earth-map.jpg")
//     .to_rgb8();

// // White base color so the texture colors show correctly
// let earth_material = Material::new(
//     Color::new(1.0, 1.0, 1.0, 1.0),
//     Color::new(0.1, 0.1, 0.1, 1.0),
//     64.0,
// );

// let earth = Sphere::new(
//     Vec3::ZERO,
//     5.0,
//     Color::new(1.0, 1.0, 1.0, 1.0),
//     Transform::new(
//         Vec3::ZERO,
//         Vec3::ZERO,
//         Vec3::ONE,
//     ),
//     earth_material,
// )
// .with_texture(earth_image);

// let mut earth_scene = Scene::new();
// earth_scene.add_shape(earth);

// // Your front axis is X
// let earth_camera = Camera::new(
//     Vec3::new(12.0, 4.0, 8.0),
//     Vec3::ZERO,
//     Vec3::Y,
//     50.0,
//     aspect,
// );

// let lights = vec![
//     Light::new(
//         Vec3::new(10.0, 10.0, 5.0),
//         1.5,
//     ),
// ];

// let ambient = Color::new(
//     0.15, 0.15, 0.15, 1.0
// );

// let lights = vec![
//     Light::new(Vec3::new(18.0, 8.0, 6.0), 1.4),
//     Light::new(Vec3::new(12.0, -4.0, -8.0), 0.4),
// ];


// let earth_film = render(
//     earth_camera,
//     &earth_scene,
//     width,
//     height,
//     background,
//     &lights,
//     ambient,
// );

// earth_film.save("earth_test.png").unwrap();





// // Your front axis is X
// let earth_camera = Camera::new(
//     Vec3::new(12.0, 0.0, 0.0),
//     Vec3::ZERO,
//     Vec3::Y,
//     50.0,
//     aspect,
// );


// let earth_image = image::open("earth-map.jpg")
//     .expect("Could not open earth-map.jpg")
//     .to_rgb8();

// let earth = Sphere::new(
//     Vec3::ZERO,
//     2.5,
//     Color::new(1.0, 1.0, 1.0, 1.0),
//     Transform::new(
//         Vec3::ZERO,
//         Vec3::ZERO,
//         Vec3::ONE,
//     ),
//     earth_material,
// )
// .with_texture(earth_image);

// //add starssss
// fn next_random(seed: &mut u32) -> f32 {
//     *seed = seed
//         .wrapping_mul(1_664_525)
//         .wrapping_add(1_013_904_223);

//     *seed as f32 / u32::MAX as f32
// }

// fn add_starfield(scene: &mut Scene) {
//     let mut seed = 12345;

//     let white = Color::new(1.0, 1.0, 1.0, 1.0);

//     let star_material = Material::new(
//         white,
//         white,
//         16.0,
//     );

//     for _ in 0..500 {
//         // Your camera is on the positive X side,
//         // so place stars behind the Earth at negative X.
//         let x = -100.0;

//         let y = next_random(&mut seed) * 240.0 - 120.0;
//         let z = next_random(&mut seed) * 320.0 - 160.0;

//         let radius = 0.20 + next_random(&mut seed) * 0.25;

//         let star = Sphere::new(
//             Vec3::new(x, y, z),
//             radius,
//             white,
//             Transform::new(
//                 Vec3::ZERO,
//                 Vec3::ZERO,
//                 Vec3::ONE,
//             ),
//             star_material,
//         );

//         scene.add_shape(star);
//     }
// }

// let mut earth_scene = Scene::new();

// earth_scene.add_shape(earth);
// add_starfield(&mut earth_scene);


// let background = Color::new(
//     0.0, 0.0, 0.0, 1.0
// );

// let ambient = Color::new(
//     0.3, 0.3, 0.3, 1.0
// );

// let lights = vec![
//     Light::new(Vec3::new(18.0, 8.0, 6.0), 1.4),
//     Light::new(Vec3::new(12.0, -4.0, -8.0), 0.4),
// ];


// let earth_film = render(
//     earth_camera,
//     &earth_scene,
//     width,
//     height,
//     background,
//     &lights,
//     ambient,
// );

// earth_film.save("earth_test_with_stars.png").unwrap();


}
