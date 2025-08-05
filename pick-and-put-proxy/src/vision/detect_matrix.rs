use imageproc::image::GrayImage;

#[derive(Debug, Clone, serde::Serialize)]
#[qubit::ts]
pub struct OffsetMatrix(#[ts(skip)] nalgebra::Matrix4<f32>);

impl OffsetMatrix {
  pub fn mean_of(values: &[OffsetMatrix]) -> Self {
    let summed: Matrix4<f32> = values.iter().map(|m| m.0).sum();
    Self(summed / values.len() as f32)
  }
}

use nalgebra::Matrix4;

pub fn fiducial_matrix(image: GrayImage) -> crate::Result<OffsetMatrix> {
  todo!();
  // let matrix = detect_matrix_impl(args).await?;
}
