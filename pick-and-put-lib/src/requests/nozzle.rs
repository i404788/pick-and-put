#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum NozzleActionType {
  SuckStart,
  SuckStop,
  Blow,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct NozzleAction {
  pub id: u8,
  pub action: NozzleActionType,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl NozzleAction {
  pub fn suck_start(id: u8) -> Self {
    Self {
      id,
      action: NozzleActionType::SuckStart,
    }
  }

  pub fn suck_stop(id: u8) -> Self {
    Self {
      id,
      action: NozzleActionType::SuckStop,
    }
  }

  pub fn blow(id: u8) -> Self {
    Self {
      id,
      action: NozzleActionType::Blow,
    }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct NozzleRotate {
  pub id: u8,
  pub speed: u32,
  pub degrees: f32,
  pub acceleration: u32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct NozzleMoveTo {
  pub id: u8,
  pub speed: u8,
  pub position: i16,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl NozzleMoveTo {
  pub fn down(id: u8) -> Self {
    Self {
      id,
      speed: 100,
      position: 6,
    }
  }

  pub fn up(id: u8) -> Self {
    Self {
      id,
      speed: 100,
      position: 2006,
    }
  }

  pub fn to(id: u8, position: i16) -> Self {
    Self {
      id,
      speed: 100,
      position,
    }
  }

  pub fn with_speed(mut self, speed: u8) -> Self {
    self.speed = speed;
    self
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct NozzleGetStatus {}
