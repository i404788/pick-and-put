use crate::{impl_new_for_wasm, program::Program};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct ActiveProgramSet(pub Program);

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramGetSteps {}
impl_new_for_wasm!(ActiveProgramGetSteps::default());

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramGetStatus {}
impl_new_for_wasm!(ActiveProgramGetStatus::default());

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramStart {}
impl_new_for_wasm!(ActiveProgramStart::default());

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramToStep {
  pub step: usize,
}
impl_new_for_wasm!(ActiveProgramToStep::default());

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramPause {}
impl_new_for_wasm!(ActiveProgramPause::default());

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ActiveProgramStepOnce {}
impl_new_for_wasm!(ActiveProgramStepOnce::default());
