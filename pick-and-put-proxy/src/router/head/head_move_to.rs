use crate::router::head::offsets;

#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Align {
  #[default]
  Center,
  CamLeft,
  CamRight,
  Nozzle(u8),
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct HeadMoveTo {
  pub x: f32,
  pub y: f32,
  pub align: Align,
  pub speed: Option<f32>,
  pub acceleration: Option<f32>,
}

impl HeadMoveTo {
  pub fn new(x: f32, y: f32, align: Align) -> Self {
    Self {
      x,
      y,
      align,
      ..Default::default()
    }
  }

  pub fn new_center(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      align: Align::Center,
      ..Default::default()
    }
  }

  pub fn new_feeder(feeder_id: u8, align: Align) -> Self {
    let (x, y) = offsets::feeder_location(feeder_id).unwrap();
    Self {
      x,
      y,
      align,
      ..Default::default()
    }
  }

  pub fn new_nozzle(x: f32, y: f32, nozzle: u8) -> Self {
    Self {
      x,
      y,
      align: Align::Nozzle(nozzle),
      ..Default::default()
    }
  }

  pub fn with_speed(mut self, speed: f32) -> Self {
    self.speed = Some(speed);
    self
  }

  pub fn with_accel(mut self, acceleration: f32) -> Self {
    self.acceleration = Some(acceleration);
    self
  }
}
