# Final Project

Project D: distributed ray tracing, soft shadows, depth of field

Japji Batra

12/10/2026

## Running Instructions

`cargo test`
`cargo run`

** Disclaimer: the code takes a while to run

## Files with the edits
render.rs: 
 - added a new function render_with_samples to take care of distributed ray tracing (using jittered supersampling)
 - edited shade pixel function (lights for loop to take into account all the samples in the rect area light when shadowing and shading etc.)


scene.rs: added rectanglear area light to light struct


camera.rs: 
 - added depth of fielld and focus distance to camera struct.  
 - added a camera_ray_with_dof method to calculate the multiple rays shooting out of camera lens a random angles to the same focus point


 main.rs
 - testing of code and producing images

## Lectures this project builds off of: 
Refraction, Shadows, Mesh Rendering, Ray Tracing

## Video link:
https://youtu.be/BKWlRo6kWR4   


## 3 academic references:
1. Cook, Porter and Carpenter, "Distributed ray tracing", SIGGRAPH 1984. 
2. Cook, "Stochastic sampling in computer graphics", ACM TOG 5(1), 1986. Mitchell, "Generating antialiased images at low sampling densities", SIGGRAPH 1987. 
3. Pharr, Jakob and Humphreys, Physically Based Rendering, 4th ed., chapters 5 and 8.

The references were inspiration for code implementation. Cook, Porter, and Carpenter motivated sampling light and lens positions to create soft shadows and depth of field. Reference 2 suggested using jittered sampling for antialiasing and using different sample counts. The last reference motivated the quality-versus-noise analysis.


## Experimental Info:

Resolution: 1024 × 768

Camera samples: 32 × 32 jittered samples per pixel

Area-light samples: 8 × 8 samples, or 64 light positions

Scene geometry: 4 analytic spheres and 1 plane

Triangle count: 0 in the hero scene because spheres and the plane are analytic primitives

Renderer threads: 1

Hardware: Used M2 MacOS

Render time: 10+ min