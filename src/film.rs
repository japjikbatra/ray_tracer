use image::{Rgb, RgbImage};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl Color {
    pub fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Self { /* all pixels black */ 
        Color { 
            red: red,
            green: green,
            blue: blue,
            alpha: alpha
        }
    }
}

pub struct Film {
    width: u32, // horizontal resolution, in pixels
    height: u32, // vertical resolution, in pixels
    pixels: Vec<Color>, // row-major; (0, 0) is the top-left pixel
}

impl Film {
    /// ## Film constructor
    /// sets all pixels to black
    pub fn new(width: u32, height: u32) -> Self { /* all pixels black */ 
        let total_pixels = (width*height) as usize;
        let temp_pixels = vec![
            Color {red: 0.0, green: 0.0, blue: 0.0, alpha: 1.0}; 
            total_pixels
        ];
        Film { 
            width: width,
            height: height,
            pixels: temp_pixels,
        }
    }

    /// ## Calculates aspect ratio
    pub fn aspect(&self) -> f32 { 
        self.width as f32 / self.height as f32 
    }

    /// ##Setter method for pixel color
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        let max_w = self.width;
        let i = (y*max_w + x) as usize;
        self.pixels[i] = color;
    }

    /// ##Getter method for pixel color
    pub fn get_pixel(&self, x: u32, y: u32) -> Color{
        let max_w = self.width;
        let i = (y*max_w + x) as usize; //vector indices must be usize for some reason
        self.pixels[i]
    }

    /// ##Saves image as an archived png
    pub fn save(&self, path: &str) -> image::ImageResult<()>{ //asked ai for help on this
        /* quantize to 8-bit RGB, write PNG */
        let mut image = RgbImage::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let color = &self.pixels[(y * self.width + x) as usize];

                let pixel = Rgb([
                    (color.red.clamp(0.0, 1.0) * 255.0) as u8,
                    (color.green.clamp(0.0, 1.0) * 255.0) as u8,
                    (color.blue.clamp(0.0, 1.0) * 255.0) as u8,
                ]);

                image.put_pixel(x, y, pixel);
            }
        }

        image.save(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_film_is_black() {
        let film = Film::new(3, 2);

        for y in 0..2 {
            for x in 0..3 {
                let pixel = film.get_pixel(x, y);

                assert_eq!(pixel.red, 0.0);
                assert_eq!(pixel.green, 0.0);
                assert_eq!(pixel.blue, 0.0);
                assert_eq!(pixel.alpha, 1.0);
            }
        }
    }

    #[test]
    fn set_and_get_pixel_works() {
        let mut film = Film::new(3, 2);

        let red = Color::new(1.0, 0.0, 0.0, 1.0);
        film.set_pixel(2, 1, red);

        assert_eq!(film.get_pixel(2, 1), red);
    }

    #[test]
    fn pixels_use_row_major_order() {
        let mut film = Film::new(3, 2);

        let red = Color::new(1.0, 0.0, 0.0, 1.0);
        let green = Color::new(0.0, 1.0, 0.0, 1.0);
        let blue = Color::new(0.0, 0.0, 1.0, 1.0);

        film.set_pixel(0, 0, red);
        film.set_pixel(1, 0, green);
        film.set_pixel(0, 1, blue);

        assert_eq!(film.get_pixel(0, 0), red);
        assert_eq!(film.get_pixel(1, 0), green);
        assert_eq!(film.get_pixel(0, 1), blue);
    }

    #[test]
    fn aspect_ratio_is_correct() {
        let film = Film::new(800, 600);

        assert!((film.aspect() - 4.0 / 3.0).abs() < 0.0001);
    }
}