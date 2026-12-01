use core::fmt;
use std::{fs::File, io::{BufWriter, Write}, ops::Sub};

const WINDOW_WIDTH: usize = 64; 
const WINDOW_HEIGHT: usize = 64;

trait Swappable {
    type Output;

    fn swap(self) -> Self::Output;
}

trait Interpolateable {
    type Output;

    fn interpolate(self, start: Vec2D<i32>, end: Vec2D<i32>) -> Self::Output;
}

trait Rastorize {
    type Output;

    fn line_rastorize_gradient(&mut self, start: Vec2D<i32>, end: Vec2D<i32>) -> Self::Output;

    fn polygone_border_rastorize(&mut self, points: Vec<Vec2D<i32>>) -> Self::Output;
}

struct Framebuffer {
    grid: Vec<u8>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Vec2D<T> {
    x_koordinate: T,
    y_koordinate: T,
    color: [u8; 3],
}

impl Framebuffer {

    fn new() -> Self{
        Self {
            grid: vec![0; (WINDOW_HEIGHT * WINDOW_WIDTH) * 3],
        }
    }

    fn set_pixel_point(&mut self, point: Vec2D<i32>) {
        point.verify_boundarys().unwrap();

        let pixel_location = point.get_pixel_location();

        for i in 0..3 {
            self.grid[pixel_location + i] = point.color[i];
        }
    }

    fn get_pixel_color(&self, point: Vec2D<i32>) -> [u8; 3] {
        point.verify_boundarys().unwrap();

        let pixel_location = point.get_pixel_location();

        let mut rgb_value: [u8; 3] = [0; 3];

        for i in 0..3 {
            rgb_value[i] = self.grid[pixel_location + i];
        }

        rgb_value
    }

    fn save_to_bmp(&self) -> Result<(), std::io::Error> {
        let mut file = BufWriter::new(File::create("output.bmp")?);

        let row_stride = (WINDOW_WIDTH as u32 * 3 + 3) & !3;
        let pixel_data_size = row_stride * WINDOW_HEIGHT as u32;
        let file_size = 54 + pixel_data_size;

        file.write_all(b"BM")?;
        file.write_all(&file_size.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&54u32.to_le_bytes())?;

        file.write_all(&40u32.to_le_bytes())?;
        file.write_all(&(WINDOW_WIDTH as i32).to_le_bytes())?;
        file.write_all(&(-(WINDOW_HEIGHT as i32)).to_le_bytes())?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&24u16.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&pixel_data_size.to_le_bytes())?;
        file.write_all(&2835i32.to_le_bytes())?;
        file.write_all(&2835i32.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;

        let padding = vec![0u8; row_stride as usize - (WINDOW_WIDTH * 3)];
        let row_bytes = WINDOW_WIDTH * 3;
        for y in 0..WINDOW_HEIGHT {
            let row_start = y * row_bytes;
            let row = &self.grid[row_start..row_start + row_bytes];

            for rgb in row.chunks_exact(3) {
                file.write_all(&[rgb[2], rgb[1], rgb[0]])?;
            }
            file.write_all(&padding)?;
        }

        file.flush()
    }

}

impl Vec2D<i32> {

    fn _get_euclid_distance(&self, other: Self) -> f32 {
        let dx = other.x_koordinate - self.x_koordinate;
        let dy = other.y_koordinate - self.y_koordinate;

        (dx as f32).hypot(dy as f32)
    }

    fn get_pixel_location(&self) -> usize {
        (self.y_koordinate as usize * WINDOW_WIDTH + self.x_koordinate as usize) * 3
    }

    fn verify_boundarys(&self) -> Result<bool, String>{
        if self.x_koordinate >= WINDOW_WIDTH as i32|| self.x_koordinate < 0 {
            return Err(format!("Index X out of bounds for {self}."));
        }

        if self.y_koordinate >= WINDOW_HEIGHT as i32 || self.y_koordinate < 0 {
            return Err(format!("Index Y out of bounds for {self}."));
        }

        Ok(true)
    }

    fn with_y_offset(self, dy: i32) -> Self {
        Self {
            y_koordinate: self.y_koordinate + dy,
            ..self
        }
    }

    fn with_x_offset(self, dx: i32) -> Self {
        Self {
            x_koordinate: self.x_koordinate + dx,
            ..self
        }
    }

    fn change_color_to(self, new_color: [u8; 3]) -> Self {
        Self {
            color: new_color,
            ..self
        }
    }

    fn gradient_color(self, start: Vec2D<i32>, end: Vec2D<i32>) -> Self {
        let t = self.interpolate(start, end).unwrap();

        self.mix_color(start, end, t)
    }

    fn gradient_color_point(self, start: Vec2D<i32>, end: Vec2D<i32>) -> Self {
        self.mix_color(start, end, 0.5)
    }

    fn mix_color(mut self, start: Vec2D<i32>, end: Vec2D<i32>, t: f32) -> Self {
        for i in 0..3 {
            self.color[i] = ((1.0 - t) * (start.color[i]) as f32 + t * (end.color[i]) as f32).round() as u8;
        }
        self
    }
}

impl<T> Sub for Vec2D<T> where T: Sub<Output = T>, {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x_koordinate: self.x_koordinate - other.x_koordinate,
            y_koordinate: self.y_koordinate - other.y_koordinate,
            color: [
                self.color[0].saturating_sub(other.color[0]),   //red
                self.color[1].saturating_sub(other.color[1]),   //green
                self.color[2].saturating_sub(other.color[2])    //blue
                ]
        }
    }
    
}

impl<T: fmt::Display> fmt::Display for Vec2D<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(x: {}, y: {}) → color: red = {}, green: {}, blue: {}", 
        self.x_koordinate, 
        self.y_koordinate, 
            self.color[0], 
            self.color[1], 
            self.color[2]
        )
    }
}

impl<T> Swappable for Vec2D<T> {
    type Output = Self;

    fn swap(self) -> Self::Output {
        Vec2D {
            x_koordinate: self.y_koordinate,
            y_koordinate: self.x_koordinate,
            color: self.color,
        }
    }
}

impl Interpolateable for Vec2D<i32> {
    type Output = Result<f32, &'static str>;
    
    fn interpolate(self, start: Vec2D<i32>, end: Vec2D<i32>) -> Result<f32, &'static str> {
        let t = (self.x_koordinate - start.x_koordinate) as f32 / (end.x_koordinate - start.x_koordinate) as f32;

        if !t.is_finite() {
            return Err("Invalid piece of shit");
        }
        Ok(t)
    }
}

impl Rastorize for Framebuffer {
    type Output = ();

    fn line_rastorize_gradient(&mut self, mut start: Vec2D<i32>, mut end: Vec2D<i32>) {

        if start.x_koordinate == end.x_koordinate && start.y_koordinate == end.y_koordinate {
            self.set_pixel_point(Vec2D { 
                x_koordinate: start.x_koordinate, 
                y_koordinate: start.y_koordinate, 
                color: [0; 3], 
            }.gradient_color_point(start, end));
            return;
        }

        let steep = (end.y_koordinate - start.y_koordinate).abs()
                > (end.x_koordinate - start.x_koordinate).abs();

        if steep {
            start = start.swap();
            end = end.swap();
        }

        let mut dx = end.x_koordinate - start.x_koordinate;
        let mut dy = end.y_koordinate - start.y_koordinate;

        let x_step = if dx < 0 {-1} else {1};
        let y_step = if dy < 0 {-1} else {1};

        dx = dx.abs();
        dy = dy.abs();

        let de = dx * 2;
        let d = dy * 2;
        let mut error = -dx;

        let mut x = start.x_koordinate;
        let mut y = start.y_koordinate;

        while x != (end.x_koordinate + x_step) {
            let mut point = Vec2D { 
                    x_koordinate: x,
                    y_koordinate: y,
                    color: [255; 3],
                }.gradient_color(start, end);
            
            if steep {
                point = point.swap();
            }

            x += x_step;
            error += d;

            if error >= 0 {
                y += y_step;
                error -= de;
            }

            if let Ok(true) = point.verify_boundarys() {
                self.set_pixel_point(point);
            }
        }
    }

    fn polygone_border_rastorize(&mut self, points: Vec<Vec2D<i32>>) {
        if points.len() < 2 {
            if let Some(point) = points.first() {
                self.set_pixel_point(*point);
            }
            return;
        }

        // for i in 0..points.len() {
        //     let next = (i + 1) % points.len();
        //     self.line_rastorize_gradient(points[i], points[next]);
        // }

        for i in 0..points.len() - 1 {
            self.line_rastorize_gradient(points[i], points[i + 1]);
        }
        self.line_rastorize_gradient(points[points.len() - 1], points[0]);
    }
}

fn main() {
    let mut frame = Framebuffer::new();

    let red = Vec2D { x_koordinate: 20, y_koordinate: 20, color: [255, 0, 0] };
    let blue = Vec2D { x_koordinate: 40, y_koordinate: 40, color: [0, 0, 255] };

    frame.set_pixel_point(red.with_y_offset(-2));

    frame.set_pixel_point(blue.with_y_offset(-2));

    println!("{:?}", frame.get_pixel_color(red.with_y_offset(-2)));

    println!("{:?}", frame.get_pixel_color(blue.with_y_offset(-2)));

    frame.line_rastorize_gradient(red, blue);
    
    frame.line_rastorize_gradient(
        red.with_y_offset(2),
        (red.with_x_offset(20)).with_y_offset(22)
    );

    let point = Vec2D {
        x_koordinate: 13,
        y_koordinate: 40,
        color: [255, 0, 0],
    };

    let point1 = Vec2D {
        x_koordinate: 40,
        y_koordinate: 0,
        color: [0, 0, 255],
    };

    frame.line_rastorize_gradient(point, point1);

    let point2 = Vec2D {
        x_koordinate: 50,
        y_koordinate: 40,
        color: [255, 0, 255],
    };

    let point3 = Vec2D {
        x_koordinate: 50,
        y_koordinate: 0,
        color: [0, 255, 0],
    };

    frame.line_rastorize_gradient(point2, point3);

    let point4 = Vec2D {
        x_koordinate: 0,
        y_koordinate: 50,
        color: [255, 255, 0],
    };

    let point5 = Vec2D {
        x_koordinate: 50,
        y_koordinate: 50,
        color: [0, 0, 255],
    };

    frame.line_rastorize_gradient(point4, point5);

    frame.polygone_border_rastorize(vec![
        point2.with_x_offset(10).with_y_offset(10),
        point3.with_x_offset(10).with_y_offset(10),
        point4.with_x_offset(10).with_y_offset(10),
        point5.with_x_offset(10).with_y_offset(10)
    ]);

    frame.line_rastorize_gradient(
        point4.with_x_offset(-50).with_y_offset(-55).change_color_to([123, 123, 1]), 
        point5.with_x_offset(200).with_y_offset(200).change_color_to([200, 0, 200])
    );

    frame.save_to_bmp().unwrap();

}
