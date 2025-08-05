use imageproc::image::GrayImage;

#[derive(Debug, Clone, serde::Serialize)]
#[qubit::ts]
pub struct OffsetMatrix {
  pub x: f32,
  pub y: f32,
  pub z: f32,
  pub angle: f32,
}

impl OffsetMatrix {
  pub fn mean_of(values: &[OffsetMatrix]) -> Self {
    let len = values.len() as f32;
    let x = values.iter().map(|f| f.x).sum::<f32>() / len;
    let y = values.iter().map(|f| f.y).sum::<f32>() / len;
    let z = values.iter().map(|f| f.z).sum::<f32>() / len;
    let angle = values.iter().map(|f| f.angle).sum::<f32>() / len;
    Self { x, y, z, angle }
  }
}

pub fn detect_matrix(image: GrayImage) -> crate::Result<OffsetMatrix> {
  // let matrix = detect_matrix_impl(args).await?;
  Ok(matrix)
}
