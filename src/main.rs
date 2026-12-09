use core::fmt;
use std::{fs::File, io::{BufWriter, Write}, ops::{Sub, Mul, Add}, vec};

trait Swappable {
    type Output;

    fn swap(self) -> Self::Output;
}

trait Interpolateable {
    type Output;

    fn get_ratio(self, start: Vec3D<i32>, end: Vec3D<i32>) -> Self::Output;
}

trait Rastorize {
    type Output;

    fn line_rastorize_gradient(&mut self, start: Vec3D<i32>, end: Vec3D<i32>) -> Self::Output;

    fn polygone_border_rastorize(&mut self, points: Vec<Vec3D<i32>>, line: bool) -> Self::Output;
}

#[derive(Clone)]
struct Framebuffer {
    width: usize,
    height: usize,
    grid: Vec<u8>,
    z_buffer: Vec<usize>,
}

#[derive(Copy, Clone)]
struct Rgb([u8; 3]);

#[derive(Debug, Copy, Clone, PartialEq)]
struct Vec3D<T> {
    x_koordinate: T,
    y_koordinate: T,
    z_koordinate: T,
    color: [u8; 3],
}

impl Framebuffer {

    fn new(width: usize, height: usize) -> Self{
        Self {
            width: width,
            height: height,
            grid: vec![0; (height * width) * 3],
            z_buffer: vec![0; height * width],
        }
    }

    fn set_pixel_point(&mut self, point: Vec3D<i32>) {
        point.verify_boundarys(self.clone()).unwrap();

        let pixel_location = point.get_pixel_location(self.clone());

        if point.z_koordinate >= self.z_buffer[pixel_location / 3] as i32 {
            self.z_buffer[pixel_location / 3] = point.z_koordinate as usize;

            for i in 0..3 {
                self.grid[pixel_location + i] = point.color[i];
            }
        }
    }

    fn get_pixel_color(&self, point: Vec3D<i32>) -> [u8; 3] {
        point.verify_boundarys(self.clone()).unwrap();

        let pixel_location = point.get_pixel_location(self.clone());

        let mut rgb_value: [u8; 3] = [0; 3];

        for i in 0..3 {
            rgb_value[i] = self.grid[pixel_location + i];
        }

        rgb_value
    }

    fn save_to_bmp(&self, file_name: String) -> Result<(), std::io::Error> {
        let mut file = BufWriter::new(File::create(file_name + ".bmp")?);

        let row_stride = (self.width as u32 * 3 + 3) & !3;
        let pixel_data_size = row_stride * self.height as u32;
        let file_size = 54 + pixel_data_size;

        file.write_all(b"BM")?;
        file.write_all(&file_size.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&54u32.to_le_bytes())?;

        file.write_all(&40u32.to_le_bytes())?;
        file.write_all(&(self.width as i32).to_le_bytes())?;
        file.write_all(&(-(self.height as i32)).to_le_bytes())?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&24u16.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&pixel_data_size.to_le_bytes())?;
        file.write_all(&2835i32.to_le_bytes())?;
        file.write_all(&2835i32.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;
        file.write_all(&0u32.to_le_bytes())?;

        let padding = vec![0u8; row_stride as usize - (self.width * 3)];
        let row_bytes = self.width * 3;
        for y in 0..self.height {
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

impl Vec3D<i32> {

    fn _get_distance(&self, other: Self) -> f32 {
        let dx = other.x_koordinate - self.x_koordinate;
        let dy = other.y_koordinate - self.y_koordinate;
        let dz = other.z_koordinate - self.z_koordinate;

        (dx as f32).hypot(dy as f32).hypot(dz as f32)
    }

    fn get_pixel_location(&self, framebuffer: Framebuffer) -> usize {
        (self.y_koordinate as usize * framebuffer.width + self.x_koordinate as usize) * 3
    }

    fn verify_boundarys(&self, framebuffer: Framebuffer) -> Result<bool, String>{
        if self.x_koordinate >= framebuffer.width as i32|| self.x_koordinate < 0 {
            return Err(format!("Index X out of bounds for {self}."));
        }

        if self.y_koordinate >= framebuffer.height as i32 || self.y_koordinate < 0 {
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

    fn with_z_offset(self, dz: i32) -> Self {
        Self {
            z_koordinate: self.z_koordinate + dz,
            ..self
        }
    }

    fn change_color_to(self, new_color: [u8; 3]) -> Self {
        Self {
            color: new_color,
            ..self
        }
    }

    fn gradient_color(self, start: Vec3D<i32>, end: Vec3D<i32>) -> Self {
        let t = self.get_ratio(start, end).unwrap();

        self.mix_color(start, end, t)
    }

    fn gradient_color_point(self, start: Vec3D<i32>, end: Vec3D<i32>) -> Self {
        self.mix_color(start, end, 0.5)
    }

    fn mix_color(mut self, start: Vec3D<i32>, end: Vec3D<i32>, t: f32) -> Self {
        let start_color = Rgb(start.color);
        let end_color = Rgb(end.color);

        self.color = (start_color) * (1.0 - t) + (end_color) * t;

        self
    }
}

impl<T: fmt::Display> fmt::Display for Vec3D<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(x: {}, y: {}, z: {}) → color: red = {}, green: {}, blue: {}", 
        self.x_koordinate, 
        self.y_koordinate,
        self.z_koordinate, 
            self.color[0], 
            self.color[1], 
            self.color[2]
        )
    }
}

impl<T> Sub for Vec3D<T> where T: Sub<Output = T>, {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x_koordinate: self.x_koordinate - other.x_koordinate,
            y_koordinate: self.y_koordinate - other.y_koordinate,
            z_koordinate: self.z_koordinate - other.z_koordinate,
            color: [
                self.color[0].saturating_sub(other.color[0]),   //red
                self.color[1].saturating_sub(other.color[1]),   //green
                self.color[2].saturating_sub(other.color[2])    //blue
                ]
        }
    }
}

impl Add for Rgb {
    type Output = [u8; 3];

    fn add(self, rhs: Self) -> Self::Output {
        let array: [u8; 3] = [
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
        ];

        array
    }
}

impl Mul<f32> for Rgb {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self([
            (self.0[0] as f32 * rhs) as u8,
            (self.0[1] as f32 * rhs) as u8,
            (self.0[2] as f32 * rhs) as u8,
        ])
    }
}

impl<T> Swappable for Vec3D<T> {
    type Output = Self;

    fn swap(self) -> Self::Output {
        Vec3D {
            x_koordinate: self.y_koordinate,
            y_koordinate: self.x_koordinate,
            ..self
        }
    }
}

impl Interpolateable for Vec3D<i32> {
    type Output = Result<f32, &'static str>;
    
    fn get_ratio(self, start: Vec3D<i32>, end: Vec3D<i32>) -> Result<f32, &'static str> {
        let t = (self.x_koordinate - start.x_koordinate) as f32 / (end.x_koordinate - start.x_koordinate) as f32;

        if !t.is_finite() {
            return Err("Invalid piece of shit");
        }
        Ok(t)
    }
}

impl Rastorize for Framebuffer {
    type Output = ();

    fn line_rastorize_gradient(&mut self, mut start: Vec3D<i32>, mut end: Vec3D<i32>) {

        if start.x_koordinate == end.x_koordinate && start.y_koordinate == end.y_koordinate {
            self.set_pixel_point(Vec3D { 
                x_koordinate: start.x_koordinate, 
                y_koordinate: start.y_koordinate, 
                z_koordinate: start.z_koordinate,
                color: [255; 3], 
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
        let mut dz = end.z_koordinate - start.z_koordinate;

        let x_step = if dx < 0 {-1} else {1};
        let y_step = if dy < 0 {-1} else {1};
        let z_step = if dz < 0 {-1} else {1};

        dx = dx.abs();
        dy = dy.abs();
        dz = dz.abs();

        let de = dx * 2;
        let d = dy * 2;
        let df = dz * 2;
        let mut y_error = -dx;
        let mut z_error = -dx;

        let mut x = start.x_koordinate;
        let mut y = start.y_koordinate;
        let mut z = start.z_koordinate;

        while x != (end.x_koordinate + x_step) {
            let mut point = Vec3D { 
                    x_koordinate: x,
                    y_koordinate: y,
                    z_koordinate: z,
                    color: [255; 3],
                };
            
            if !start.color.eq(&end.color) {
                point = point.gradient_color(start, end);
            } 
            else {
                point.color = start.color;
            }
            
            if steep {
                point = point.swap();
            }

            x += x_step;
            y_error += d;

            if y_error >= 0 {
                y += y_step;
                y_error -= de;
            }

            z_error += df;

            if z_error >= 0 {
                z += z_step;
                z_error -= de;
            }

            if let Ok(true) = point.verify_boundarys(self.clone()) {
                self.set_pixel_point(point);
            }
        }
    }

    fn polygone_border_rastorize(&mut self, points: Vec<Vec3D<i32>>, full: bool) {
        if !full {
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
}

fn main() {
    let mut frame = Framebuffer::new(64, 64);

    let red = Vec3D { x_koordinate: 20, y_koordinate: 20, z_koordinate: 0, color: [255, 0, 0] };
    let blue = Vec3D { x_koordinate: 40, y_koordinate: 40, z_koordinate: 0, color: [0, 0, 255] };

    frame.set_pixel_point(red.with_y_offset(-2));

    frame.set_pixel_point(blue.with_y_offset(-2));

    println!("{:?}", frame.get_pixel_color(red.with_y_offset(-2)));

    println!("{:?}", frame.get_pixel_color(blue.with_y_offset(-2)));

    frame.line_rastorize_gradient(red, blue);
    
    frame.line_rastorize_gradient(
        red.with_y_offset(2),
        (red.with_x_offset(20)).with_y_offset(22)
    );

    let point = Vec3D {
        x_koordinate: 13,
        y_koordinate: 40,
        z_koordinate: 0,
        color: [255, 0, 0],
    };

    let point1 = Vec3D {
        x_koordinate: 40,
        y_koordinate: 0,
        z_koordinate: 0,
        color: [0, 0, 255],
    };

    frame.line_rastorize_gradient(point, point1);

    let point2 = Vec3D {
        x_koordinate: 50,
        y_koordinate: 40,
        z_koordinate: 0,
        color: [255, 0, 255],
    };

    let point3 = Vec3D {
        x_koordinate: 50,
        y_koordinate: 0,
        z_koordinate: 0,
        color: [0, 255, 0],
    };

    frame.line_rastorize_gradient(point2, point3);

    let point4 = Vec3D {
        x_koordinate: 0,
        y_koordinate: 50,
        z_koordinate: 0,
        color: [255, 255, 0],
    };

    let point5 = Vec3D {
        x_koordinate: 50,
        y_koordinate: 50,
        z_koordinate: 0,
        color: [0, 0, 255],
    };

    frame.line_rastorize_gradient(point4, point5);

    let point6 = Vec3D {
        x_koordinate: 0,
        y_koordinate: 0,
        z_koordinate: 2,
        color: [0, 255, 160],
    };

    let point7 = Vec3D {
        x_koordinate: 10,
        y_koordinate: 10,
        z_koordinate: 2,
        color: [0, 255, 160],
    };

    frame.line_rastorize_gradient(point6.with_z_offset(1), point7.with_z_offset(1));

    frame.line_rastorize_gradient(
        point6.with_x_offset(10).change_color_to([255, 0, 120]), 
        point7.with_x_offset(-10).change_color_to([255, 0, 120])
    );

    frame.polygone_border_rastorize(vec![
        point2.with_x_offset(10).with_y_offset(10),
        point3.with_x_offset(10).with_y_offset(10),
        point4.with_x_offset(10).with_y_offset(10).with_z_offset(5),
        point5.with_x_offset(10).with_y_offset(10)
    ], false);

    frame.line_rastorize_gradient(
        point4.with_x_offset(-50).with_y_offset(-55).change_color_to([123, 123, 1]), 
        point5.with_x_offset(200).with_y_offset(200).change_color_to([200, 0, 200])
    );

    frame.save_to_bmp("output".to_string()).unwrap();
}

