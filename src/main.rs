use core::fmt;
use std::{cmp::{max, min}, fs::File, io::{BufRead, BufReader, BufWriter, Write}, ops::{Add, Mul, Sub}, vec};

use minifb::{Key::{B, Enter, G, Left, R, Right, Up, W}, KeyRepeat::No, Window, WindowOptions};

#[derive(PartialEq)]
enum CirclePointType {
    Center,
    Edge(f32),
}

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

    fn line_rastorize(&mut self, start: Vec3D<i32>, end: Vec3D<i32>) -> Self::Output;

    fn triangle_rastorize(&mut self, start: Vec3D<i32>, between: Vec3D<i32>, end: Vec3D<i32>) -> Self::Output;

    fn polygone_rastorize(&mut self, points: Vec<Vec3D<i32>>, full: bool) -> Self::Output;

    fn circle_rastorize(&mut self, point: Vec3D<i32>, anchor: CirclePointType, radius: i32, target_color: [u8; 3], full: bool) -> Self::Output;
}

#[derive(Clone)]
struct Framebuffer {
    width: usize,
    height: usize,
    grid: Vec<u8>,
    z_buffer: Vec<usize>,
}

#[derive(Copy, Clone)]
struct Rgb<T>([T; 3]);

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

    fn clear(&mut self) {
        self.grid.fill(0);
        self.z_buffer.fill(0);
    }

    fn set_pixel(&mut self, point: Vec3D<i32>) {
        point.verify_boundarys(self).unwrap();

        let pixel_location = point.get_pixel_location(self);

        if point.z_koordinate >= self.z_buffer[pixel_location / 3] as i32 {
            self.z_buffer[pixel_location / 3] = point.z_koordinate as usize;

            for i in 0..3 {
                self.grid[pixel_location + i] = point.color[i];
            }
        }
    }

    fn set_big_pixel(&mut self, mut point: Vec3D<i32>, size: u32) {
        if size == 0 {
            return;
        }
        point.verify_boundarys(self).unwrap();

        let minimum = [point.y_koordinate - size as i32, point.x_koordinate - size as i32];
        let maximum = [point.y_koordinate + size as i32, point.x_koordinate + size as i32];

        for y in minimum[0]..=maximum[0] {
            for x in minimum[1]..=maximum[1] {
                point.x_koordinate = x;
                point.y_koordinate = y;
                if let Ok(_in_bounds) = point.verify_boundarys(&self) {
                    self.set_pixel(point);
                }
            }
        }
    }

    fn get_pixel_color(&self, point: Vec3D<i32>) -> [u8; 3] {
        point.verify_boundarys(self).unwrap();

        let pixel_location = point.get_pixel_location(self);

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

    fn to_display_buffer(&self) -> Vec<u32> {
        let mut display_grid: Vec<u32> = Vec::with_capacity(&self.width * &self.height);

        for rgb in self.grid.chunks_exact(3) {
            let rgb_new = ((rgb[0] as u32) << 16)
                            | ((rgb[1] as u32) << 8)
                            | (rgb[2] as u32);
            display_grid.push(rgb_new);
        }

        display_grid
    }

    fn display(&self, name: String, scale: minifb::Scale ) {
        let options = WindowOptions { 
            scale: scale, 
            ..WindowOptions::default() 
        };

        if let Ok(mut window) = Window::new(&name, self.width, self.height, options) {
            let buffer = &self.to_display_buffer();
            while window.is_open() {
                window.update_with_buffer(buffer, self.width, self.height).unwrap();
            }
        }
    }

}

impl Vec3D<i32> {

    fn new() -> Self {
        Self {
            x_koordinate: 0,
            y_koordinate: 0,
            z_koordinate: 0,
            color: [255; 3],
        }
    }

    fn get_distance_squared(&self, other: Self) -> i32 {
        let dx = other.x_koordinate - self.x_koordinate;
        let dy = other.y_koordinate - self.y_koordinate;
        //let dz = other.z_koordinate - self.z_koordinate;

        dx.pow(2) + dy.pow(2)
    }

    fn get_pixel_location(&self, framebuffer: &Framebuffer) -> usize {
        (self.y_koordinate as usize * framebuffer.width + self.x_koordinate as usize) * 3
    }

    fn verify_boundarys(&self, framebuffer: &Framebuffer) -> Result<bool, String>{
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

    fn gradient_color(&mut self, start: Vec3D<i32>, end: Vec3D<i32>, t: f32) {
        self.mix_color(start.color, end.color, t)
    }

    fn gradient_color_triangle(
        &mut self, 
        start: Vec3D<i32>, 
        between: Vec3D<i32>, 
        end: Vec3D<i32>, 
        alpha: f32, 
        beta: f32, 
        gamma: f32,
        area: f32,
    ) {

        let ratio =  [
            alpha / area,
            beta / area,
            gamma / area,
        ];

        self.color = (Rgb(start.color) * ratio[0] + Rgb(between.color) * ratio[1] + Rgb(end.color) * ratio[2]).to_u8();
        self.z_koordinate = (
            start.z_koordinate as f32 * ratio[0] + 
            between.z_koordinate as f32 * ratio[1] + 
            end.z_koordinate as f32 * ratio[2]
        ). round() as i32;
    }

    fn mix_color(&mut self, start: [u8; 3], end: [u8; 3], t: f32) {
        let start_color = Rgb(start);
        let end_color = Rgb(end);

        self.color = ((start_color) * (1.0 - t) + (end_color) * t).to_u8();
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

impl Add for Rgb<f32> {
    type Output = Rgb<f32>;

    fn add(self, rhs: Self) -> Self::Output {
        Self([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
        ])
    }
}

impl Mul<f32> for Rgb<u8> {
    type Output = Rgb<f32>;

    fn mul(self, rhs: f32) -> Self::Output {
        Rgb([
            self.0[0] as f32 * rhs,
            self.0[1] as f32 * rhs,
            self.0[2] as f32 * rhs,
        ])
    }
}

impl Rgb<f32> {
    fn to_u8(&self) -> [u8; 3] {
        let color= [
            self.0[0].round() as u8,
            self.0[1].round() as u8,
            self.0[2].round() as u8,
        ];

        color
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

    fn line_rastorize(&mut self, mut start: Vec3D<i32>, mut end: Vec3D<i32>) {

        if start.x_koordinate == end.x_koordinate && start.y_koordinate == end.y_koordinate {
            let mut point = Vec3D { 
                x_koordinate: start.x_koordinate, 
                y_koordinate: start.y_koordinate, 
                z_koordinate: start.z_koordinate,
                color: [255; 3], 
            };

            point.gradient_color(start, end, 0.5);

            self.set_pixel(point);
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
        let mut y_error = -dx;

        let mut x = start.x_koordinate;
        let mut y = start.y_koordinate;

        while x != (end.x_koordinate + x_step) {
            let mut point = Vec3D { 
                    x_koordinate: x,
                    y_koordinate: y,
                    z_koordinate: 0,
                    color: [255; 3],
                };
            let ratio = point.get_ratio(start, end).unwrap();

            point.z_koordinate = (start.z_koordinate as f32 + (end.z_koordinate - start.z_koordinate) as f32 * ratio).round() as i32;
            
            if !start.color.eq(&end.color) {
                point.gradient_color(start, end, ratio);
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

            if let Ok(true) = point.verify_boundarys(self) {
                self.set_pixel(point);
            }
        }
    }

    fn triangle_rastorize(&mut self, start: Vec3D<i32>, between: Vec3D<i32>, end: Vec3D<i32>) {
        let mut point = Vec3D::new();

        let area = side(between, end, start);

        if area == 0.0 {
            return;
        }

        let minimum: [i32; 2] = [
            min(min(start.y_koordinate, between.y_koordinate), end.y_koordinate),
            min(min(start.x_koordinate, between.x_koordinate), end.x_koordinate),
            ];

        let maximum: [i32; 2] = [
            max(max(start.y_koordinate, between.y_koordinate), end.y_koordinate),
            max(max(start.x_koordinate, between.x_koordinate), end.x_koordinate),
            ];

        for y in minimum[0]..=maximum[0] {
            for x in minimum[1]..=maximum[1] {

                point.x_koordinate = x;
                point.y_koordinate = y;

                let gamma = side(start, between, point);
                let alpha = side(between, end, point);
                let beta = side(end, start, point);

                if (alpha >= 0.0 && beta >= 0.0 && gamma >= 0.0) || (alpha <= 0.0 && beta <= 0.0 && gamma <= 0.0){
                    point.gradient_color_triangle(
                        start, 
                        between, 
                        end, 
                        alpha, 
                        beta, 
                        gamma,
                        area
                    );
                        
                    if let Ok(true) = point.verify_boundarys(self) {
                        self.set_pixel(point);
                    }
                }
            }
        }
    }

    fn polygone_rastorize(&mut self, points: Vec<Vec3D<i32>>, mut full: bool) {
        if points.len() < 2 {
            if let Some(point) = points.first() {
                self.set_pixel(*point);
            }
            return;
        }

        if points.len() == 2 {full = false};

        if !full {
            for i in 0..points.len() {
                let next = (i + 1) % points.len();
                self.line_rastorize(points[i], points[next]);
            }

            return;
        }

        for i in 0..points.len() - 2 {
            self.triangle_rastorize(points[0], points[i + 1], points[i + 2])
        }
    }

    fn circle_rastorize(&mut self, start: Vec3D<i32>, anchor: CirclePointType, radius: i32, target_color: [u8; 3], full: bool) {
        let mut point = Vec3D::new();
        point.z_koordinate = start.z_koordinate;
        let middle: Vec3D<i32>;
        let gradient = start.color != target_color;
        let edge = anchor != CirclePointType::Center;
        let radius_squared = radius.pow(2);

        if radius == 0 {
            return;
        }

        middle = match anchor {
            CirclePointType::Center => start,
            CirclePointType::Edge(alpha)=> {
                let alpha = alpha.to_radians();
                let mid = Vec3D {
                    x_koordinate: (start.x_koordinate as f32 - (radius as f32 * alpha.cos())).round() as i32, 
                    y_koordinate: (start.y_koordinate as f32 + (radius as f32 * alpha.sin())).round() as i32, 
                    z_koordinate: start.z_koordinate, 
                    color: target_color,
                };
                mid
            }
        };

        let minimum:[i32; 2] = [
            middle.y_koordinate - radius,
            middle.x_koordinate - radius,
            ];

        let maximum: [i32; 2] = [
            middle.y_koordinate + radius,
            middle.x_koordinate + radius,
            ];
        
        for y in minimum[0]..=maximum[0] {
            for x in minimum[1]..=maximum[1] {
                point.x_koordinate = x;
                point.y_koordinate = y;

                let distance_squared = point.get_distance_squared(middle);

                if distance_squared <= radius_squared {
                    if gradient && edge {
                        let t = (distance_squared as f32).sqrt() / radius as f32;
                        point.mix_color(target_color, start.color, t);
                    } else if gradient && !edge {
                        let t = (distance_squared as f32).sqrt() / radius as f32;
                        point.mix_color(middle.color, target_color, t);
                    } else if !gradient {
                        point.color = start.color;
                    }

                    if let Ok(true) = point.verify_boundarys(self) && full {
                        self.set_pixel(point);
                    } else if let Ok(true) = point.verify_boundarys(self) && !full 
                        && distance_squared > (radius - 1).pow(2)
                        && distance_squared <= radius.pow(2)
                        {
                            self.set_pixel(point);
                    }
                }
            }
        }
    }
}

//==========================HELPER==========================
fn side(a: Vec3D<i32>, b: Vec3D<i32>, point: Vec3D<i32>) -> f32 {
    let deg = (
        (a.x_koordinate - point.x_koordinate) * (b.y_koordinate - point.y_koordinate) - 
        (a.y_koordinate - point.y_koordinate) * (b.x_koordinate - point.x_koordinate)
    ) as f32;

    return deg;
}
//==========================Statisch==========================

fn christmas_tree() {
    let mut frame = Framebuffer::new(250, 250);

    let base1 = Vec3D{
        x_koordinate: 100,
        y_koordinate: 225,
        z_koordinate: 0,
        color: [57, 24, 9],
    };

    let base2 = Vec3D {
        x_koordinate: 150,
        y_koordinate: 225,
        z_koordinate: 0,
        color: [57, 24, 9],
    };

    frame.polygone_rastorize(vec![
        base1,
        base2,
        base2.with_x_offset(-13).with_y_offset(-50),
        base1.with_x_offset(13).with_y_offset(-50),
    ], true);

    let leaf1 = Vec3D {
        x_koordinate: 25,
        y_koordinate: 175,
        z_koordinate: 0,
        color: [0, 48, 0],
    };

    let leaf2 = Vec3D {
        x_koordinate: 225,
        y_koordinate: 175,
        z_koordinate: 0,
        color: [0, 48, 0],
    };

    let leaf3 = Vec3D {
        x_koordinate: 125,
        y_koordinate: 100,
        z_koordinate: 0,
        color: [0, 50, 0],
    };

    frame.circle_rastorize(leaf1.with_x_offset(10).change_color_to([100, 0 ,0]), 
        CirclePointType::Edge(90.0), 7, [0, 0, 125], true);
    frame.circle_rastorize(leaf2.with_x_offset(-10).change_color_to([100, 0 ,0]), 
        CirclePointType::Edge(90.0), 7, [0, 0, 125], true);

    frame.polygone_rastorize(vec![
        leaf1,
        leaf2,
        leaf3,
    ], true);

    let leaf4 = Vec3D {
        x_koordinate: 50,
        y_koordinate: 105,
        z_koordinate: 0,
        color: [0, 50, 0],
    };

    let leaf5 = Vec3D {
        x_koordinate: 200,
        y_koordinate: 105,
        z_koordinate: 0,
        color: [0, 50, 0],
    };

    let leaf6 = Vec3D {
        x_koordinate: 125,
        y_koordinate: 55,
        z_koordinate: 0,
        color: [0, 54, 0],
    };

    frame.circle_rastorize(leaf4.with_x_offset(5).change_color_to([125, 125, 0]), 
        CirclePointType::Edge(90.0), 6, [125, 0, 0], true);
    frame.circle_rastorize(leaf5.with_x_offset(-5).change_color_to([125, 125, 0]), 
        CirclePointType::Edge(90.0), 6, [125, 0, 0], true);

    frame.polygone_rastorize(vec![
        leaf4,
        leaf5,
        leaf6,
    ], true);

    let leaf7 = Vec3D {
        x_koordinate: 75,
        y_koordinate: 60,
        z_koordinate: 0,
        color: [0, 54, 0],
    };

    let leaf8 = Vec3D {
        x_koordinate: 175,
        y_koordinate: 60,
        z_koordinate: 0,
        color: [0, 54, 0],
    };

    let leaf9 = Vec3D {
        x_koordinate: 125,
        y_koordinate: 35,
        z_koordinate: 0,
        color: [0, 58, 0],
    };

    frame.circle_rastorize(leaf7.with_x_offset(3).change_color_to([125, 0, 90]), 
        CirclePointType::Edge(90.0), 5, [0, 200, 0], true);
    frame.circle_rastorize(leaf8.with_x_offset(-3).change_color_to([125, 0, 90]), 
        CirclePointType::Edge(90.0), 5, [0, 200, 0], true);

    frame.polygone_rastorize(vec![
        leaf7,
        leaf8,
        leaf9,
    ], true);

    frame.polygone_rastorize(vec![
        leaf9.change_color_to([100, 100, 0]),
        leaf9.with_x_offset(-15).with_y_offset(-25).change_color_to([150, 150, 0]),
        leaf9.with_x_offset(15).with_y_offset(-25).change_color_to([150, 150, 0]),
    ], true);
    frame.polygone_rastorize(vec![
        leaf9.with_y_offset(-35).change_color_to([175, 175, 0]),
        leaf9.with_x_offset(-15).with_y_offset(-10).change_color_to([125, 125, 0]),
        leaf9.with_x_offset(15).with_y_offset(-10).change_color_to([125, 125, 0]),
    ], true);

    frame.save_to_bmp("christmas_tree".to_string()).unwrap();
}

fn triangle() {
    let width = 1024;
    let height = 512;
    let mut frame = Framebuffer::new(width, height);

    let corner1 = Vec3D {
        x_koordinate: 0,
        y_koordinate: height as i32,
        z_koordinate: 0,
        color: [0, 255, 0],
    };

    let corner2 = Vec3D {
        x_koordinate: width as i32,
        y_koordinate: height as i32,
        z_koordinate: 0,
        color: [255, 0, 0],
    };

    let corner3 = Vec3D {
        x_koordinate: (width / 2) as i32,
        y_koordinate: 0,
        z_koordinate: 0,
        color: [0, 0, 255],
    };

    frame.polygone_rastorize(vec![
        corner1,
        corner2,
        corner3,
    ], true);

    //frame.save_to_bmp("triangle".to_string()).unwrap();
    frame.display("Triangle".to_string(), minifb::Scale::X1);
}

fn moving_pixel() {
    let mut frame = Framebuffer::new(128, 128);

    let mut start = Vec3D {
        x_koordinate: 64,
        y_koordinate: 127,
        z_koordinate: 0,
        color: [255, 180, 0],
    };

    let options = WindowOptions {
        scale: minifb::Scale::X4, 
        ..WindowOptions::default()
    };

    if let Ok(mut window) = Window::new("moving_point", frame.width, frame.height, options) {
        window.set_target_fps(30);
        while window.is_open() {
            frame.set_big_pixel(start, 3);
            window.update_with_buffer(&frame.to_display_buffer(), frame.width, frame.height).unwrap();

            frame.clear();

            start.y_koordinate -= 1;
            if start.y_koordinate < 0 {
                start.y_koordinate = 127;
            }
        }
    }
}

fn fire() {
    let mut frame = Framebuffer::new(256, 70);
    let mut intensity_buffer = vec![0u8; frame.width * frame.height];

    let flame_height: u8 = 66;

    let mut source = flame_height;
    let start = (frame.height - 1) * frame.width;
    intensity_buffer[start..].fill(source);

    let options = WindowOptions {
        scale: minifb::Scale::X4, 
        ..WindowOptions::default()
    };

    let mut state: u32 = 17345;

    if let Ok(mut window) = Window::new("doom_fire", frame.width, frame.height, options) {
        let mut blow_left = 0;
        let mut color = 0;
        window.set_target_fps(30);
        while window.is_open() {
            if window.is_key_pressed(Enter, No) {
                source = if source == 0 { flame_height } else { 0 };
                intensity_buffer[start..].fill(source);
            }

            if window.is_key_pressed(Left, No) {blow_left = 0}
            if window.is_key_pressed(Right, No) {blow_left = 1}
            if window.is_key_pressed(Up, No) {blow_left = 2}

            if window.is_key_pressed(R, No) {color = 0}
            if window.is_key_pressed(G, No) {color = 1}
            if window.is_key_pressed(B, No) {color = 2}
            if window.is_key_pressed(W, No) {color = 3}

            for i in 0..start {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let decay = (((state >> 24) % 2) + 1) as u8;
                let x = i % frame.width;
                let row_start = i - x;

                let target_x = if blow_left == 0{
                    (x + frame.width - decay as usize) % frame.width
                } else if blow_left == 1 {
                    (x + frame.width + decay as usize) % frame.width
                } else {
                    (x + frame.width) % frame.width
                };

                let target = row_start + target_x;

                intensity_buffer[target] = intensity_buffer[i + frame.width].saturating_sub(decay);
            }

            for (rgb, &intensity) in frame.grid.chunks_exact_mut(3).zip(&intensity_buffer) {
                let color_index = (intensity as u16 * 36 / flame_height as u16) as u8;
                let intensity_color = get_color(color_index, color);
                for i in 0..3 {
                    rgb[i] = intensity_color[i];
                }
            }
            window.update_with_buffer(&frame.to_display_buffer(), frame.width, frame.height).unwrap();
        }
    }

    fn get_color(intensity: u8, color: u8) -> [u8; 3] {
        let rgb: [u8; 3] = match intensity {
            0  => [0, 0, 0],
            1  => [31, 7, 7],
            2  => [47, 15, 7],
            3  => [71, 15, 7],
            4  => [87, 23, 7],
            5  => [103, 31, 7],
            6  => [119, 31, 7],
            7  => [143, 39, 7],
            8  => [159, 47, 7],
            9  => [175, 63, 7],
            10 => [191, 71, 7],
            11 => [199, 71, 7],
            12 => [223, 79, 7],
            13 => [223, 87, 7],
            14 => [223, 87, 7],
            15 => [215, 95, 7],
            16 => [215, 95, 7],
            17 => [215, 103, 15],
            18 => [207, 111, 15],
            19 => [207, 119, 15],
            20 => [207, 127, 15],
            21 => [207, 135, 23],
            22 => [199, 135, 23],
            23 => [199, 143, 23],
            24 => [199, 151, 31],
            25 => [191, 159, 31],
            26 => [191, 159, 31],
            27 => [191, 167, 39],
            28 => [191, 167, 39],
            29 => [191, 175, 47],
            30 => [183, 175, 47],
            31 => [183, 183, 47],
            32 => [183, 183, 55],
            33 => [207, 207, 111],
            34 => [223, 223, 159],
            35 => [239, 239, 199],
            36 => [255, 255, 255],
            _  => [255, 255, 255],
        };

        match color {
            0 => rgb,
            1 => [rgb[1], rgb[0], rgb[2]],
            2 => [rgb[2], rgb[1], rgb[0]],
            3 => { let gray = (intensity as u16 * 255 / 36) as u8;
                [gray; 3]
            }
            _ => rgb,
        }
    }
}

fn world_map() {
    let mut frame = Framebuffer::new(3600, 1800);   //_15: 1440*720 ; _6: 3600*1800
    let mut elevation_buffer = load_elevation();
    for row in elevation_buffer.chunks_exact_mut(frame.width) {
        row.rotate_left(frame.width / 2);
    }
    let elevations = elevation_buffer.chunks_exact(frame.width).rev().flatten();

    for (rgb, &elevation) in frame.grid.chunks_exact_mut(3).zip(elevations) {
        let color = get_color(elevation);

        rgb.copy_from_slice(&color);
    }

    frame.save_to_bmp("world_map".to_string()).unwrap();

    fn load_elevation() -> Vec<i16>{
        let bufreader = BufReader::new(File::open("world_elevation_6.csv").unwrap());
        let mut elevation_buffer: Vec<i16> = Vec::with_capacity(3600 * 1800);   //_15: 1440*720 ; _6: 3600*1800

        for line in bufreader.lines().skip(2) {
            let elevation = (
                line.unwrap()
                .split(',').
                nth(2)
                .unwrap()
                .parse::<f32>().unwrap()
            ).round() as i16;
            elevation_buffer.push(elevation);
        }

        elevation_buffer
    }

    fn get_color(height: i16) -> [u8; 3] {
        fn interpolate(
            height: i16,
            min: i16,
            max: i16,
            start: [u8; 3],
            end: [u8; 3],
        ) -> [u8; 3] {
            let t = (height as f32 - min as f32)
                / (max as f32 - min as f32);

            (Rgb(start) * (1.0 - t) + Rgb(end) * t).to_u8()
        }

        match height {
            ..=-11001 => [7, 20, 49],

            //================ OCEAN ================

            -11000..=-6000 => interpolate(
                height, -11000, -6000,
                [7, 20, 49], [16, 46, 87]
            ),

            -5999..=-3000 => interpolate(
                height, -6000, -3000,
                [16, 46, 87], [33, 102, 156]
            ),

            -2999..=-500 => interpolate(
                height, -3000, -500,
                [33, 102, 156], [83, 158, 200]
            ),

            -499..=-1 => interpolate(
                height, -500, -1,
                [83, 158, 200], [160, 212, 230]
            ),

            //================ LAND ================

            0..=500 => interpolate(
                height, 0, 500,
                [56, 117, 55], [141, 168, 91]
            ),

            501..=1500 => interpolate(
                height, 500, 1500,
                [141, 168, 91], [198, 177, 122]
            ),

            1501..=3000 => interpolate(
                height, 1500, 3000,
                [198, 177, 122], [152, 112, 80]
            ),

            3001..=4500 => interpolate(
                height, 3000, 4500,
                [152, 112, 80], [175, 165, 156]
            ),

            4501..=7000 => interpolate(
                height, 4500, 7000,
                [175, 165, 156], [255, 255, 255]
            ),

            7001.. => [255, 255, 255],
        }
    }
}

fn main() {
    let mut frame = Framebuffer::new(64, 64);

    let red = Vec3D { x_koordinate: 20, y_koordinate: 20, z_koordinate: 0, color: [255, 0, 0] };
    let blue = Vec3D { x_koordinate: 40, y_koordinate: 40, z_koordinate: 0, color: [0, 0, 255] };

    frame.set_pixel(red.with_y_offset(-2));

    frame.set_pixel(blue.with_y_offset(-2));

    println!("{:?}", frame.get_pixel_color(red.with_y_offset(-2)));

    println!("{:?}", frame.get_pixel_color(blue.with_y_offset(-2)));

    frame.line_rastorize(red, blue);
    
    frame.line_rastorize(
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

    frame.line_rastorize(point, point1);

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

    frame.line_rastorize(point2, point3);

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

    frame.line_rastorize(point4, point5);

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

    frame.line_rastorize(point6.with_z_offset(1), point7.with_z_offset(1));

    frame.line_rastorize(
        point6.with_x_offset(10).change_color_to([255, 0, 120]), 
        point7.with_x_offset(-10).change_color_to([255, 0, 120])
    );

    frame.polygone_rastorize(vec![
        point4.with_x_offset(10).with_y_offset(10).with_z_offset(5),
        point3.with_x_offset(10).with_y_offset(10),
        point2.with_x_offset(10).with_y_offset(10),
        point5.with_x_offset(10).with_y_offset(10)
    ], true);

    frame.line_rastorize(
        point4.with_x_offset(-50).with_y_offset(-55).change_color_to([123, 123, 1]), 
        point5.with_x_offset(200).with_y_offset(200).change_color_to([200, 0, 200])
    );

    let point8 = Vec3D {
        x_koordinate: 6,
        y_koordinate: 25,
        z_koordinate: 0,
        color: [0, 125, 0],
    };

    frame.circle_rastorize(point8, CirclePointType::Center, 5, [125, 0, 0], true);

    frame.circle_rastorize(
        point8.with_x_offset(14).with_y_offset(-25), 
        CirclePointType::Edge(90.0), 
        5, 
        [125, 0, 0], 
        true
    );

    frame.save_to_bmp("test_output".to_string()).unwrap();
    // frame.display("test".to_string(), minifb::Scale::X8);

    // christmas_tree();

    // triangle();

    // moving_pixel();

    // fire();

    // world_map();
}
