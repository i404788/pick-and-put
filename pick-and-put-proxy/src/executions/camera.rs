use std::time::{Duration, Instant, UNIX_EPOCH};

use log::{debug, warn};
use pick_and_put_lib::{
  PnpError,
  messages::CapturedImage,
  requests::{CameraCapture, CameraSide},
};
use tokio::{select, time::sleep};

use crate::{PacketBuilder, ensure, neoden5_id, udp::get_udp_socket};
#[derive(Debug)]
pub enum Neoden5CameraRecv {
  Ready,
  Capturing,
  Frame,
}

impl TryFrom<&[u8]> for Neoden5CameraRecv {
  type Error = PnpError;

  fn try_from(input: &[u8]) -> Result<Self, PnpError> {
    match input[0] {
      0x01 if input[2] == 0x01 => Ok(Self::Capturing),
      0x01 if input[3] == 0x01 => Ok(Self::Ready),

      0x03 => Ok(Self::Frame),

      _header => {
        let bytes = input.to_vec();
        Err(PnpError::UnexpectedError(format!(
          "Received unexpected camera packet: {bytes:?}"
        )))
      }
    }
  }
}

#[derive(Debug, PartialEq)]
enum CameraFlow {
  RequestedCapture,
  RequestedData,
  ReceivingData,
}

pub struct RawImage {
  pub size: usize,
  pub raw: Vec<u8>,
}

impl From<RawImage> for CapturedImage {
  fn from(val: RawImage) -> Self {
    let png = {
      let mut output = Vec::new();

      let mut encoder = png::Encoder::new(&mut output, val.size as u32, val.size as u32); // Width is 2 pixels and height is 1.
      encoder.set_color(png::ColorType::Grayscale);
      encoder.set_depth(png::BitDepth::Eight);
      encoder.set_source_gamma(png::ScaledFloat::from_scaled(45455)); // 1.0 / 2.2, scaled by 100000
      encoder.set_source_gamma(png::ScaledFloat::new(1.0 / 2.2)); // 1.0 / 2.2, unscaled, but rounded

      let source_chromaticities = png::SourceChromaticities::new(
        // Using unscaled instantiation here
        (0.31270, 0.32900),
        (0.64000, 0.33000),
        (0.30000, 0.60000),
        (0.15000, 0.06000),
      );

      encoder.set_source_chromaticities(source_chromaticities);
      let mut writer = encoder.write_header().unwrap();

      writer.write_image_data(&val.raw).unwrap(); // Save
      drop(writer);

      output
    };

    CapturedImage {
      width: val.size as u32,
      height: val.size as u32,
      png,
    }
  }
}

const TIMOUT: Duration = Duration::from_millis(15);

/// Goes through the flow of capturing an image from the camera.
///
/// 1. (8040) Send a request command (side, flash, brightness, etc.)
/// 2. (8040) Camera starts capturing
/// 3. (8140) Camera sends image ready package
/// 4. (8040) Request the image data
/// 5. (8040) Camera sends ready package
/// 6. (8140) Camera sends image data in frames
/// 7. (8140) Camera sends ready package
///
/// Image received
///
pub async fn capture_image(args: &CameraCapture) -> Result<RawImage, PnpError> {
  let side = args.side;

  let image_size = match side {
    CameraSide::Left | CameraSide::Right => 480usize,
    CameraSide::Front | CameraSide::Back => 960usize,
  };

  let port_cmd = match side {
    CameraSide::Left => 8040,
    CameraSide::Right => 8041,
    CameraSide::Front => 8042,
    CameraSide::Back => 8043,
  };

  let udp_addr = match side {
    CameraSide::Left => format!("192.168.1.40:{port_cmd}"),
    CameraSide::Right => format!("192.168.1.41:{port_cmd}"),
    CameraSide::Front => format!("192.168.1.42:{port_cmd}"),
    CameraSide::Back => format!("192.168.1.43:{port_cmd}"),
  };

  ensure!(
    ARG,
    args.brightness <= 10,
    "Brightness must be between 0 and 10"
  );

  let udp_cmd = get_udp_socket(port_cmd); // Mostly for sending
  let udp_data = get_udp_socket(port_cmd + 100); // Mostly for data

  udp_cmd
    .send_to(&[neoden5_id().await, 0x01], &udp_addr)
    .await?;
  udp_cmd.recv_buff_timeout(&mut [], TIMOUT).await?;

  let capture_command = get_capture_cmd(neoden5_id().await, args, image_size);
  udp_cmd.send_to(&capture_command, &udp_addr).await?;

  let mut image_raw: Vec<u8> = Vec::with_capacity(image_size * image_size);

  let mut state = CameraFlow::RequestedCapture;
  loop {
    let mut buff_cmd = [0u8; 6]; // max size of command response
    let mut buff_data = [0u8; 960 + 4]; // max size of image + 4 bytes for header

    select! {
      out = udp_data.recv_buff(&mut buff_data) => {
        let size = out?;
        let buff = &buff_data[..size];

        if size == image_size + 4 {
          image_raw.extend_from_slice(&buff[4..size]);
        } else if buff[0..6] == [0x01, 0x00, 0x00, 0x01, 0x00, 0x00] {
          debug!("Received end of image data packet");
          break;
        } else if buff[0..6] == [0x01, 0x01, 0x00, 0x01, 0x00, 0x00] {
          if state != CameraFlow::RequestedData {
            debug!("Requested data from camera");
            let id = neoden5_id().await;
            let receive_cmd = get_receive_cmd(id);
            udp_cmd.send_to(&receive_cmd, &udp_addr).await?;
            state = CameraFlow::RequestedData;
          }

          debug!("Received start of image data packet");
        } else {
          return Err(PnpError::MachineError(format!(
            "Received unexpected data packet: {buff:?}"
          )));
        }
      },

      out = udp_cmd.recv_buff(&mut buff_cmd) => {
        let size = out?;
        let buff = &buff_cmd[..size];

        match Neoden5CameraRecv::try_from(buff)? {
          Neoden5CameraRecv::Capturing => {
            debug!("Camera is capturing on side: {side:?}");
          }

          Neoden5CameraRecv::Ready if state == CameraFlow::RequestedCapture => {
            debug!("Requested data from camera");
            let id = neoden5_id().await;
            let receive_cmd = get_receive_cmd(id);
            udp_cmd.send_to(&receive_cmd, &udp_addr).await?;
            state = CameraFlow::RequestedData;
          }

          Neoden5CameraRecv::Ready if state == CameraFlow::RequestedData => {
            debug!("Data is ready from camera");
            state = CameraFlow::ReceivingData;
          }

          Neoden5CameraRecv::Ready => {
            warn!("Received unexpected ready packet in state: {state:?}");
          }
          _else => {
            warn!("Received packet: {_else:?} in state: {state:?}");
          }
        }
      },

      _ = sleep(Duration::from_secs(3)) => {
        warn!("Timeout while waiting for camera response");
        return Err(PnpError::MachineError("Camera response timeout".to_string()));
      }
    };
  }

  ensure!(
    image_raw.len() == image_size * image_size,
    "Image size mismatch: expected {image_size}x{image_size}, got {}",
    image_raw.len()
  );

  Ok(RawImage {
    size: image_size,
    raw: image_raw,
  })
}

fn get_receive_cmd(id: u8) -> [u8; 7] {
  [
    id, 0x05, // Package ID & command
    0x00, 0x01, // Random shit?...
    0x0, 0x00, 0x00,
  ]
}

fn get_capture_cmd(id: u8, args: &CameraCapture, image_size: usize) -> [u8; 25] {
  let mut out: PacketBuilder<25> = PacketBuilder::new();

  out.push(id);
  out.push(0x04); // Command for image

  let secs = UNIX_EPOCH.elapsed().unwrap().as_secs();
  let secs = (secs as u32).to_le_bytes();

  out.push(secs[0]);
  out.push(secs[1]);
  out.push(secs[2]);

  // No clue what these values are.
  // But they're different between right/front
  // And appearantly can be replaced by just 0x0 x3
  // match side {
  //   CameraSide::Left | CameraSide::Right => {
  //     out.push(0xad);
  //     out.push(0xc4);
  //     out.push(0xb5);
  //   }
  //   CameraSide::Back | CameraSide::Front => {
  //     out.push(0x32);
  //     out.push(0xf9);
  //     out.push(0xb4);
  //   }
  // };

  out.extend(&(image_size as u32).to_le_bytes());
  out.extend(&(image_size as u32).to_le_bytes());
  out.extend(&(args.brightness as u32).to_le_bytes());

  let flash_byte: u32 = if args.flash_inner { 0b001 } else { 0x00 }
    | if args.flash_middle { 0b010 } else { 0x00 }
    | if args.flash_outer { 0b100 } else { 0x00 };

  out.extend(&flash_byte.to_le_bytes());

  // No clue again...
  out.extend(&1u32.to_le_bytes());

  out.build()
}
