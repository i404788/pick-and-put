use crate::CameraSide;

/// Flip the image so that it aligns with the same
/// perspective as the user standing in front
///
/// So topleft is x 0 and y 512 (same as head)
pub fn side_aware_flip(side: CameraSide, image: &mut image::GrayImage) {
  match side {
    CameraSide::Left | CameraSide::Right => {
      image::imageops::flip_horizontal_in_place(image);
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Back => {
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Front => {
      image::imageops::flip_horizontal_in_place(image);
    }
  }
}
