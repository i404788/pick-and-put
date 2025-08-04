use qubit_macros::handler;

use super::*;

#[handler(query)]
pub fn image_get_webp(_ctx: crate::RouteCtx, image: ImageRef) -> crate::Result<ImageWebp> {
  image_get(&image)?.try_into()
}
