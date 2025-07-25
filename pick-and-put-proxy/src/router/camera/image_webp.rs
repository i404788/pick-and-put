use crate::PnpError;

use super::ImageRawRows;

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ImageWebp {
  pub size: usize,
  pub data: Vec<u8>,
}

impl TryFrom<ImageRawRows> for ImageWebp {
  type Error = PnpError;

  fn try_from(val: ImageRawRows) -> Result<ImageWebp, PnpError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);

    val
      .get_gray_image()
      .write_to(&mut cursor, imageproc::image::ImageFormat::WebP)
      .map_err(|e| PnpError::PngConversion(e.to_string()))?;

    Ok(ImageWebp {
      size: val.size,
      data: bytes,
    })
  }
}
