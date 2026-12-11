/*In Stage 1, you were only required to shade the pixel the color of the sphere.  
For this stage, you will create a Material structure that includes the diffuse, 
specular colors and "shininess" (the phong power, p in the blinn-phong shader equation.  
Each shape will have a material assigned to it.  Write a new function called "shade_pixel" 
that uses the Material values to calculate the color of the pixel at the intersection point 
based on the Material using Blinn-Phong Shading. */
use crate::film::Color;
use glam::Vec3;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Material{
    diffuse: Color, //the diffuse coefficient in lambert shading (per color channel?) --> essentailly a color?
    specular_color: Color, //the color of the specular highlight
    shininess: f32, //the phong power
}

impl Material{
    pub fn new(diffuse: Color, specular_color: Color, shininess: f32) -> Self{
        Self { 
            diffuse: diffuse, 
            specular_color: specular_color, 
            shininess: shininess, 
        }
    }
    
    pub fn get_diffuse(&self) -> Color{
        self.diffuse
    }

    pub fn get_specular(&self) -> Color{
        self.specular_color
    }

    pub fn get_shininess(&self) -> f32{
        self.shininess
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_stores_diffuse_specular_and_shininess() {
        let diffuse = Color::new(0.8, 0.1, 0.1, 1.0);
        let specular = Color::new(1.0, 1.0, 1.0, 1.0);
        let shininess = 32.0;

        let material = Material::new(
            diffuse,
            specular,
            shininess,
        );

        assert_eq!(material.diffuse, diffuse);
        assert_eq!(material.specular_color, specular);
        assert_eq!(material.shininess, shininess);
    }

    #[test]
    fn get_diffuse_returns_diffuse_color() {
        let diffuse = Color::new(0.2, 0.4, 0.6, 1.0);

        let material = Material::new(
            diffuse,
            Color::new(1.0, 1.0, 1.0, 1.0),
            16.0,
        );

        assert_eq!(material.get_diffuse(), diffuse);
    }
}