use imageproc::drawing::*;
use imageproc::image::*;
use imageproc::point::Point;
use nalgebra::*;

fn main() {
  let mut canvas = RgbImage::new(100, 100);
  let offset = Point2::new(3.0, 11.5);

  let orig = Comp::at(offset);
  let matrix = orig.matrix(30.0, offset.x, offset.y);
  let mut transf = orig.clone();

  transf.apply(matrix);

  orig.draw(&mut canvas, Rgb([0, 128, 0]));
  orig.draw_center(&mut canvas, Rgb([0, 255, 0]));

  transf.draw(&mut canvas, Rgb([128, 0, 0]));
  transf.draw_center(&mut canvas, Rgb([0, 255, 0]));

  let point_a = Point2::new(0.0, 0.0);
  let point_b = matrix.transform_point(&point_a);

  draw_cross_mut(
    &mut canvas,
    Rgb([0, 255, 0]),
    point_a.x as i32 + 50,
    point_a.y as i32 + 50,
  );
  draw_cross_mut(
    &mut canvas,
    Rgb([255, 0, 0]),
    point_b.x as i32 + 50,
    point_b.y as i32 + 50,
  );

  // canvas = quick_crosshair(canvas);
  canvas.save("output.png").unwrap();
}

#[derive(Debug, Clone)]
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

  pub fn center(&self) -> Point2<f32> {
    let sum = self.0.column_iter().fold(Point2::new(0.0, 0.0), |acc, v| {
      Point2::new(acc.x + v.x, acc.y + v.y)
    });

    Point2::new(sum.x / 4.0, sum.y / 4.0)
  }

  pub fn matrix(&self, degrees: f32, x: f32, y: f32) -> Matrix3<f32> {
    Matrix3::new_rotation(degrees.to_radians()).prepend_translation(&Vector2::new(-x, -y))
  }

  pub fn apply(&mut self, matrix: Matrix3<f32>) {
    let p = Point2::new(0.0, 0.0);
    let f = matrix.transform_point(&p);
    println!("Rotation Matrix:\n{matrix}");
    println!("moving {f}");

    let center = self.center();
    let after_rot = matrix.transform_point(&center);
    let move_back = center - after_rot;
    println!("Center before: {center}, after: {after_rot}, move back {move_back}");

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
    let center = self.center();
    println!("center: {center:.2}");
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
