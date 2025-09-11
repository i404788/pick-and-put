pub mod math;
pub mod neoden_k1830;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum PnpCommunicationError {
    #[error("Received unexpected packet format")]
    InvalidPacket(#[from] deku::DekuError),
    #[error("Machine state not as expected `{0}`")]
    StateError(&'static str),
    #[error("unknown data store error")]
    Unknown,
}

// TODO: define abstract Pnp Machine
pub trait PnpMachine {}

#[allow(async_fn_in_trait)]
pub trait ConveyorSystem {
    /// Interruptable auto-loading mode -> !
    async fn auto_load(&self, pcb_length: f32) -> Result<(), &'static str>;
    /// Load single pcb from pre-load zone to pnp zone
    async fn load_pcb(&self, pcb_length: f32) -> Result<bool, &'static str>;
    /// Clear single pcb from pnp zone to pre-exit zone
    async fn clear_pcb(&self, pcb_length: f32) -> Result<bool, &'static str>;
}
