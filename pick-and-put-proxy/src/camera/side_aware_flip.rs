use super::CameraSide;

/// Flip the image so that it aligns with the same
/// perspective as the user standing in front
///
/// So topleft is x 0 and y 512 (same as head)
pub fn side_aware_flip(side: CameraSide, image: &mut image::GrayImage) {
  use image::imageops::*;
  match side {
    CameraSide::Left | CameraSide::Right => {
      flip_horizontal_in_place(image);
      flip_vertical_in_place(image);
    }
    CameraSide::Back => {
      flip_vertical_in_place(image);
    }
    CameraSide::Front => {
      flip_horizontal_in_place(image);
    }
  }
}
