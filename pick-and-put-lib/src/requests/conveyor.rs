#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorMove {
  pub track: u8,
  pub board_size: u16,
  pub board_steps: f32,
  pub speed: f32,
  pub acceleration: f32,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl ConveyorMove {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new(track: u8, board_size: u16, board_steps: f32) -> Self {
    Self {
      track,
      board_size,
      board_steps,
      speed: 150.0,
      acceleration: 1500.0,
    }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorSetTrackSize {
  pub track_size: f32,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl ConveyorSetTrackSize {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new(track_size: f32) -> Self {
    Self { track_size }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum ConveyorActionType {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorAction {
  pub action: ConveyorActionType,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl ConveyorAction {
  pub fn raise() -> Self {
    Self {
      action: ConveyorActionType::Raise,
    }
  }

  pub fn lower() -> Self {
    Self {
      action: ConveyorActionType::Lower,
    }
  }

  pub fn block() -> Self {
    Self {
      action: ConveyorActionType::Block,
    }
  }

  pub fn unblock() -> Self {
    Self {
      action: ConveyorActionType::Unblock,
    }
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(js_name = trackZero))]
  pub fn track_zero() -> Self {
    Self {
      action: ConveyorActionType::TrackZero,
    }
  }
}
