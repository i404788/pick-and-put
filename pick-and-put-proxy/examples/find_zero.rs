use pick_and_put_proxy::vision::find_fiducial_zero;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let img = imageproc::utils::load_image_or_panic("./pics/init-pos.png");
  let result = find_fiducial_zero(img.into()).unwrap();

  dbg!(result);

  // img.save("out.png").unwrap();
}
