#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Align {
  #[default]
  Center,
  CamLeft,
  CamRight,
  Nozzle(u8),
}

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct MoveTo {
  pub x: f32,
  pub y: f32,
  pub align: Align,

  pub speed: f32,
  pub acceleration: f32,
}

impl Default for MoveTo {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      align: Align::Center,
      speed: 400.0,
      acceleration: 1500.0,
    }
  }
}

impl MoveTo {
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

  pub fn new_nozzle(x: f32, y: f32, nozzle: u8) -> Self {
    Self {
      x,
      y,
      align: Align::Nozzle(nozzle),
      ..Default::default()
    }
  }

  pub fn with_speed(mut self, speed: f32) -> Self {
    self.speed = speed;
    self
  }

  pub fn with_accel(mut self, acceleration: f32) -> Self {
    self.acceleration = acceleration;
    self
  }
}
