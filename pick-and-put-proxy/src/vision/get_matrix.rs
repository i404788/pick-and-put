use nalgebra::*;

/// Findings the homogeneous transformation matrix using the expected and received points.
///
/// See https://nghiaho.com/?page_id=671 for more details on the algorithm.
/// Keep in mind that `dataset A` is NOT the expected values, but the actual values
/// Not to confuse with the `dataset B` which are the expected values!
///
pub fn get_matrix(expected: &[Vector2<f32>], received: &[Vector2<f32>]) -> Matrix3<f32> {
  // Dataset B is the expected values
  let dataset_b = Matrix2xX::from_columns(expected);
  // Dataset A is the actual values
  let dataset_a = Matrix2xX::from_columns(received);

  // ## Finding the centroids
  let centeroid_a = dataset_a.column_mean();
  let centeroid_b = dataset_b.column_mean();

  // ## Finding the optimal rotation
  let mut centered_a = dataset_a.clone();
  centered_a
    .column_iter_mut()
    .for_each(|mut col| col -= centeroid_a);

  let mut centered_b = dataset_b.clone();
  centered_b
    .column_iter_mut()
    .for_each(|mut col| col -= centeroid_b);

  let h = centered_a * centered_b.transpose();

  let svd = h.svd(true, true);

  println!("SVD: {:#?}", svd.v_t);
  let u = svd.u.unwrap().transpose();
  let v = svd.v_t.unwrap().transpose();
  let r = v * u;
  println!("Rotation matrix: {}", r.determinant());

  // ## Finding the translation t
  let t = centeroid_b - r * centeroid_a;

  println!("Rotation matrix: {r}");
  println!("Rotation matrix: {}", r.to_homogeneous());
  println!("Translation vector: {t}");

  Matrix3::new(
    r.m11, r.m12, t.x, //
    r.m21, r.m22, t.y, //
    0.0, 0.0, 1.0, //
  )
}

pub fn round_point<F: Into<Point2<f32>>>(point: F) -> Point2<f32> {
  let p = point.into();
  Point2::new(p.x.round(), p.y.round())
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXPECTED: [Vector2<f32>; 4] = [
    Vector2::new(0.0, 0.0),
    Vector2::new(0.0, 2.0),
    Vector2::new(2.0, 2.0),
    Vector2::new(2.0, 0.0),
  ];

  #[tokio::test]
  async fn test_matrix() {
    // Moved 1 on the x-axis
    // And rotated 90 degrees clockwise
    let found = vec![
      Vector2::new(0.0 + 1.0, 0.0),
      Vector2::new(2.0 + 1.0, 0.0),
      Vector2::new(2.0 + 1.0, -2.0),
      Vector2::new(0.0 + 1.0, -2.0),
    ];

    let matrix = get_matrix(&EXPECTED, &found);
    println!("Matrix: {matrix}");

    let degrees = matrix.m21.atan2(matrix.m11).to_degrees();
    assert_eq!(degrees, 90.0, "Rotation should be 90 degrees");

    for (i, point) in found.iter().enumerate() {
      let transformed = matrix.transform_point(&(*point).into());
      assert_eq!(
        round_point(transformed),
        round_point(EXPECTED[i]),
        "Point {i} did not match"
      );
    }

    assert_ne!(
      matrix,
      nalgebra::dmatrix![
        1.0, 0.0, 0.0;
        0.0, 1.0, 0.0
      ]
    );
  }
}
