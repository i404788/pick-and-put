use std::{net::Ipv4Addr, time::Duration};

use crate::{PnpCommunicationError, math::RangeFieldF32};

use super::{NeodenCommand, SeqUdp};
use deku::prelude::*;
use tokio::time::sleep;

impl NeodenCommand for NeodenNozzleCommand {
    fn port() -> u16 {
        8031
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
#[repr(u8)]
pub enum AirMode {
    Suck = 0xff,
    Stop = 0x00,
    Blow = 0x01,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenNozzleCommand {
    #[deku(id = 0x01)]
    Status,

    #[deku(id = 0x03)]
    AirControl {
        nozzle_id: u8,
        set_mode: AirMode,
        unknown: u8, // 0x05
    },

    #[deku(id = 0x04)]
    ZeroAll,

    #[deku(id = 0x06)]
    MoveNozzle {
        nozzle_id: u64, // 0-8 for Z, 8-16 for C
        speed: u64,
        acceleration: u64,
        #[deku(magic = b"\x00")]
        position: i64, // (Degrees or mm)*100
    },
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct NozzleStatusResp {
    #[deku(magic = b"\x00\x00")]
    unknown: u32,
    #[deku(bits = 8)]
    nozzle_moving: u8, // Bitvec for each nozzle
    #[deku(bits = 8)]
    nozzle_rotating: u8,
    unknown5: u16,
    unknown4: u32,

    pub target_pos: [i16; 8],
    actual_rotation: [i16; 8], // NOTE: could be target, actual being in unknown3
    pub actual_pos: [i16; 8],
    unknown3: [i16; 10],
}

impl NozzleStatusResp {
    pub fn is_nozzle_rotation(&self, index: u8) -> bool {
        (self.nozzle_rotating >> index) & 0x1 == 0x1
    }

    pub fn is_nozzle_moving(&self, index: u8) -> bool {
        (self.nozzle_moving >> index) & 0x1 == 0x1
    }

    pub fn is_idle(&self) -> bool {
        self.nozzle_rotating == 0 && self.nozzle_moving == 0
    }

    pub fn nozzle_rotation(&self, nozzle_id: u8) -> Option<f32> {
        self.actual_rotation
            .get(nozzle_id.saturating_sub(1) as usize)
            .map(|v| (*v as f32) / 100.)
    }
}

pub struct NozzleMan {
    socket: SeqUdp,
}

impl NozzleMan {
    pub async fn new() -> Self {
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", NeodenNozzleCommand::port()))
            .await
            .unwrap();

        let ip = Ipv4Addr::new(192, 168, 1, 31);
        socket
            .connect((ip, NeodenNozzleCommand::port()))
            .await
            .unwrap();

        let client = SeqUdp {
            socket,
            seq: 0.into(),
        };

        Self { socket: client }
    }

    pub async fn status(&self) -> Result<NozzleStatusResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::Status)
            .await?;

        Ok(resp)
    }

    pub async fn wait_for_idle(&self) -> Result<(), PnpCommunicationError> {
        loop {
            sleep(Duration::from_millis(20)).await;
            let resp = self
                .socket
                .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::Status)
                .await?;

            if resp.is_idle() {
                break;
            }
        }
        Ok(())
    }

    pub async fn reset(&self) -> Result<NozzleStatusResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::ZeroAll)
            .await?;
        for i in 1..=8 {
            self.set_air_control(i, AirMode::Stop).await?;
            self.rotate_nozzle(i, 0., None, None).await?;
        }

        Ok(resp)
    }

    /// Move all nozzles to Z=20., but does not rotate
    pub async fn zero_nozzles(&self) -> Result<NozzleStatusResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::ZeroAll)
            .await?;

        Ok(resp)
    }

    pub async fn move_nozzle(
        &self,
        nozzle_id: u8,
        mm: f32,
        speed: Option<u8>,
        accel: Option<u8>,
    ) -> Result<NozzleStatusResp, PnpCommunicationError> {
        assert!(
            (1..=8).contains(&nozzle_id),
            "Nozzle id ({nozzle_id}) out range 1..=8"
        );
        assert!(mm <= 35. && mm > -8., "Nozzle ({mm}mm) out of bounds");
        let deg = (mm * 100.).round() as i64;

        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::MoveNozzle {
                nozzle_id: nozzle_id as u64,
                // Range [0-100]
                speed: speed.unwrap_or(60) as u64,
                // Range [1-100]
                acceleration: accel.unwrap_or(10) as u64,
                position: deg,
            })
            .await?;

        Ok(resp)
    }

    // Same as `rotate_nozzle` but attempts to reduce total rotation delta
    pub async fn rotate_nozzle_minimal(
        &self,
        nozzle_id: u8,
        degrees: f32,
        speed: Option<u16>,
        accel: Option<u16>,
    ) -> Result<NozzleStatusResp, PnpCommunicationError> {
        assert!(
            (1..=8).contains(&nozzle_id),
            "Nozzle id ({nozzle_id}) out range 1..=8"
        );
        assert!(
            degrees < 180. * 8. && degrees > -180. * 8.,
            "degrees out of range"
        );

        // TODO: you'd think that we need to know the previous state, but it seems like we might not?
        // let status = self.status().await?;
        // // SAFETY: bounds check at start
        // let prev_rot = status.nozzle_rotation(nozzle_id).unwrap();

        let new_rot = if degrees >= 270f32 || degrees <= -270f32 {
            let range = -180f32..=180f32;
            f32::from(RangeFieldF32::new(degrees, &range))
        } else {
            degrees
        };

        let deg = (new_rot * 100.).round() as i64;
        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::MoveNozzle {
                nozzle_id: (nozzle_id + 8) as u64,
                speed: speed.unwrap_or(450) as u64,
                acceleration: accel.unwrap_or(400) as u64,
                position: deg,
            })
            .await?;

        Ok(resp)
    }

    pub async fn rotate_nozzle(
        &self,
        nozzle_id: u8,
        degrees: f32,
        speed: Option<u16>,
        accel: Option<u16>,
    ) -> Result<NozzleStatusResp, PnpCommunicationError> {
        assert!(
            (1..=8).contains(&nozzle_id),
            "Nozzle id ({nozzle_id}) out range 1..=8"
        );
        assert!(
            degrees < 180. * 8. && degrees > -180. * 8.,
            "degrees out of range"
        );
        let range = -180f32..=180f32;
        let degrees = RangeFieldF32::new(degrees, &range);

        // NOTE: the returned value is 1000x rather than 100x
        let deg = (f32::from(degrees) * 100.).round() as i64;
        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::MoveNozzle {
                nozzle_id: (nozzle_id + 8) as u64,
                speed: speed.unwrap_or(450) as u64,
                acceleration: accel.unwrap_or(400) as u64,
                position: deg,
            })
            .await?;

        Ok(resp)
    }

    pub async fn set_air_control(
        &self,
        nozzle_id: u8,
        mode: AirMode,
    ) -> Result<NozzleStatusResp, PnpCommunicationError> {
        assert!(
            (1..=8).contains(&nozzle_id),
            "Nozzle id ({nozzle_id}) out range 1..=8"
        );

        let resp = self
            .socket
            .deku_cmd::<NozzleStatusResp>(NeodenNozzleCommand::AirControl {
                nozzle_id: nozzle_id - 1,
                set_mode: mode,
                unknown: 0x05,
            })
            .await?;

        Ok(resp)
    }
}
