use imageproc::drawing::*;
use imageproc::image::*;
use imageproc::point::Point;
use nalgebra::*;

fn main() {
  let mut canvas = RgbImage::new(100, 100);

  let mut comp1 = Comp::at(Point2::new(10.0, 10.0));
  let mut comp2 = Comp::at(Point2::new(10.0, 10.0));
  comp2.rotate(-45.0);

  comp1.draw(&mut canvas, Rgb([0, 128, 0]));
  comp1.draw_center(&mut canvas, Rgb([0, 255, 0]));

  comp2.draw(&mut canvas, Rgb([128, 0, 0]));
  comp2.draw_center(&mut canvas, Rgb([0, 255, 0]));

  canvas = quick_crosshair(canvas);
  canvas.save("output.png").unwrap();
}

struct Comp(Matrix2x4<f32>);

impl Comp {
  pub fn at(p: Point2<f32>) -> Self {
    Self(Matrix2x4::from_columns(&[
      nalgebra::Vector2::new(p.x - 20.0, p.y - 15.0),
      nalgebra::Vector2::new(p.x + 20.0, p.y - 15.0),
      nalgebra::Vector2::new(p.x + 20.0, p.y + 15.0),
      nalgebra::Vector2::new(p.x - 20.0, p.y + 15.0),
    ]))
  }

  pub fn rotate(&mut self, degrees: f32) {
    let matrix =
      Matrix3::new_rotation(degrees.to_radians()).prepend_translation(&Vector2::new(-10.0, -10.0));

    println!("Rotation Matrix:\n{matrix}");

    self.0.column_iter_mut().for_each(|mut col| {
      let f = matrix.transform_point(&Point2::new(col.x, col.y));
      col.x = f.x;
      col.y = f.y;
    });
  }

  pub fn draw(&self, canvas: &mut RgbImage, color: Rgb<u8>) {
    let poly: Vec<Point<i32>> = self
      .0
      .column_iter()
      .map(|v| imageproc::point::Point::new(v.x as i32 + 50, v.y as i32 + 50))
      .collect();

    draw_polygon_mut(canvas, &poly, color);
  }

  pub fn draw_center(&self, canvas: &mut RgbImage, color: Rgb<u8>) {
    let sum = self.0.column_iter().fold(Point2::new(0.0, 0.0), |acc, v| {
      Point2::new(acc.x + v.x, acc.y + v.y)
    });

    let center = Point2::new(sum.x / 4.0, sum.y / 4.0);
    draw_cross_mut(canvas, color, 50 + center.x as i32, 50 + center.y as i32);
  }
}

pub fn quick_crosshair(image: RgbImage) -> RgbImage {
  let (width, height) = image.dimensions();
  let mut output = image.clone();

  // Draw crosshair
  for x in 0..width {
    output.put_pixel(x, height / 2, Rgb([255, 0, 0]));
  }
  for y in 0..height {
    output.put_pixel(width / 2, y, Rgb([255, 0, 0]));
  }

  output
}
