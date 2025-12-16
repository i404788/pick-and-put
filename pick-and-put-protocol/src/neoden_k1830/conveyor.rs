use crate::PnpCommunicationError;

use super::{NeodenCommand, SeqUdp};
use deku::prelude::*;
use std::time::Duration;
use tokio::{task::yield_now, time::sleep};

// TODO: there are 3 block connections, maybe just shifted?
#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[repr(u32)]
#[deku(id_type = "u32")]
pub enum BlockState {
    Block = 0x01,
    Unblock = 0xff,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite, Clone, Copy)]
#[repr(u8)]
#[deku(id_type = "u8")]
pub enum SetReadyTo {
    Unready = 0x00,
    Ready = 0x01,

    /// Unconfirmed...
    /// Goes from 0x01 ready -> 0x02 -> 0x02 -> 0x00 unready
    Busy = 0x02,
}

impl NeodenCommand for NeodenConveyorCommand {
    fn port() -> u16 {
        8035
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenConveyorCommand {
    #[deku(id = 0x01)]
    Status,

    #[deku(id = 0x02)]
    SetBlock { state: BlockState },

    #[deku(id = 0x03)]
    HomeZero {
        #[deku(bits = 8)]
        one: bool,
    },

    #[deku(id = 0x04)]
    SetTrackSize {
        #[deku(magic = b"\x25\x00\x00")]
        raw_track_size: f32,
        speed: f32,
        max_size: f32, // Maybe
    },

    #[deku(id = 0x05)]
    SetClamp {
        #[deku(magic = b"\x50\x30\x00")]
        /// Float interpreted as bool (>1 is on)
        pressure: f32,
        // unknown1: f32, // Seemingly unused, don't care
        // unknown2: f32, // Seemingly unused, don't care
    },

    #[deku(id = 0x06)]
    Move {
        track_id: u8,
        /// Typical range >10
        torque: i16,
        /// Each step is ~0.725mm
        steps: f32,
        // NOTE: negative values for speed/accel are treated as max clamp
        speed: f32,
        accel: f32,
    },
    #[deku(id = 0x07)]
    SetReady { to: SetReadyTo },

    #[deku(id = 0x64)]
    AI,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct ConveyorStatusResponse {
    #[deku(magic = b"\x00", bits = 8)]
    pub sensor_entrance: bool,
    pub width_zero: u16,
    #[deku(bits = 8)]
    pub sensor_raise: bool,
    #[deku(bits = 8)]
    pub sensor_blocker: bool,
    #[deku(bits = 8)]
    pub sensor_exit: bool,
    pub unknown: [u8; 3],

    #[deku(bits = 8)]
    pub exit_ready: bool,

    #[deku(bits = 8)]
    pub unknown3: bool,

    pub width_moving: u16,
    #[deku(bits = 8)]
    pub track_1_moving: bool,
    #[deku(bits = 8)]
    pub track_2_moving: bool,
    #[deku(bits = 8)]
    pub track_3_moving: bool,
    pub unknown2: u8,
    #[deku(bits = 16)]
    pub width_initialized: bool,
}

pub struct ConveyorMan {
    socket: SeqUdp,
}

impl ConveyorMan {
    pub async fn new() -> Self {
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", NeodenConveyorCommand::port()))
            .await
            .unwrap();
        socket
            .connect(("192.168.1.35", NeodenConveyorCommand::port()))
            .await
            .unwrap();

        let client = SeqUdp {
            socket,
            seq: 0.into(),
        };

        ConveyorMan { socket: client }
    }

    pub async fn status(&self) -> Result<ConveyorStatusResponse, PnpCommunicationError> {
        self.command(NeodenConveyorCommand::Status).await
    }

    pub async fn set_track_width(
        &self,
        width: f32,
        force: bool,
    ) -> Result<ConveyorStatusResponse, PnpCommunicationError> {
        let status = self
            .socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Status)
            .await?;

        println!("{status:?}");
        if !force
            && (status.sensor_raise
                || status.sensor_entrance
                || status.sensor_blocker
                || status.sensor_exit)
        {
            return Err(PnpCommunicationError::StateError("PCB still on track"));
        }

        let status = self
            .command(NeodenConveyorCommand::SetTrackSize {
                raw_track_size: width - 49.,
                speed: 50.0,
                max_size: 200.,
            })
            .await?;

        Ok(status)
    }

    pub async fn move_track(
        &self,
        id: u8,
        length: f32,
    ) -> Result<ConveyorStatusResponse, PnpCommunicationError> {
        Ok(self
            .socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                track_id: id,
                torque: 100,
                steps: length / 0.725,
                speed: 500.,
                accel: 1500.,
            })
            .await?)
    }

    pub async fn load_pcb(&self, pcb_length: f32) -> Result<(), PnpCommunicationError> {
        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetClamp { pressure: 0. })
            .await?;

        let status = self
            .socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                track_id: 0,
                torque: 100,
                steps: (pcb_length + 360.) / 0.725,
                speed: 600.,
                accel: 1500.,
            })
            .await?;

        let mut pcb_detected = false;
        // TODO: timeout
        loop {
            sleep(Duration::from_millis(50)).await;
            let status = self
                .socket
                .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Status)
                .await?;

            println!("{status:?}");
            pcb_detected |= status.sensor_raise;

            if status.track_1_moving
                || status.track_2_moving
                || status.track_3_moving
                || status.width_moving != 0
            {
                continue;
            }

            break;
        }

        if !pcb_detected {
            println!("{status:?}");
            Err(PnpCommunicationError::StateError("No PCB detected"))?;
        }

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                track_id: 0,
                torque: 100,
                steps: (pcb_length + 360.) / 0.725,
                speed: 600.,
                accel: 1500.,
            })
            .await?;

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetBlock {
                state: BlockState::Block,
            })
            .await?;

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                track_id: 1,
                torque: 100,
                steps: 500. / 0.725,
                speed: 600.,
                accel: 1500.,
            })
            .await?;

        self.wait_until_idle().await?;

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetClamp { pressure: 1. })
            .await?;

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetBlock {
                state: BlockState::Unblock,
            })
            .await?;

        Ok(())
    }

    pub async fn clear_pcb(&self, pcb_length: f32) -> Result<(), PnpCommunicationError> {
        // TODO: if pcb_length >= distance between block & sensor, special handling
        let status = self
            .socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetBlock {
                state: BlockState::Unblock,
            })
            .await?;

        if status.sensor_exit {
            Err(PnpCommunicationError::StateError("Exit blocked"))?;
        }

        self.socket
            .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::SetClamp { pressure: 0. })
            .await?;

        if status.sensor_blocker {
            self.socket
                .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                    track_id: 1,
                    torque: 100,
                    steps: (pcb_length + 100.) / 0.725,
                    speed: 600.,
                    accel: 1500.,
                })
                .await?;

            self.wait_until_idle().await?;

            self.socket
                .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Move {
                    track_id: 2,
                    torque: 100,
                    steps: (300. - pcb_length) / 0.725,
                    speed: 600.,
                    accel: 1500.,
                })
                .await?;
        }

        Ok(())
    }

    pub async fn wait_until_idle(&self) -> Result<(), PnpCommunicationError> {
        loop {
            sleep(Duration::from_millis(50)).await;
            let status = self
                .socket
                .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Status)
                .await?;

            if status.track_1_moving
                || status.track_2_moving
                || status.track_3_moving
                || status.width_moving != 0
            {
                yield_now().await;
                continue;
            }

            break;
        }
        Ok(())
    }

    pub async fn command(
        &self,
        cmd: NeodenConveyorCommand,
    ) -> Result<ConveyorStatusResponse, PnpCommunicationError> {
        match cmd {
            NeodenConveyorCommand::HomeZero { .. } => {
                let status = self
                    .socket
                    .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Status)
                    .await?;
                if status.sensor_entrance
                    || status.sensor_raise
                    || status.sensor_blocker
                    || status.sensor_exit
                {
                    Err(PnpCommunicationError::StateError(
                        "Cannot home track with PCB on track",
                    ))
                } else {
                    Ok(self.socket.deku_cmd::<ConveyorStatusResponse>(cmd).await?)
                }
            }
            cmd @ NeodenConveyorCommand::SetTrackSize { .. } => {
                let status = self
                    .socket
                    .deku_cmd::<ConveyorStatusResponse>(NeodenConveyorCommand::Status)
                    .await?;
                if status.sensor_entrance
                    || status.sensor_raise
                    || status.sensor_blocker
                    || status.sensor_exit
                {
                    Err(PnpCommunicationError::StateError(
                        "Cannot set track size with PCB on track",
                    ))
                } else {
                    Ok(self.socket.deku_cmd::<ConveyorStatusResponse>(cmd).await?)
                }
            }

            NeodenConveyorCommand::Status
            | NeodenConveyorCommand::SetBlock { .. }
            | NeodenConveyorCommand::SetClamp { .. }
            | NeodenConveyorCommand::AI { .. }
            | NeodenConveyorCommand::SetReady { .. }
            | NeodenConveyorCommand::Move { .. } => {
                use deku::DekuContainerWrite;
                dbg!(&cmd.to_bytes());

                Ok(self.socket.deku_cmd::<ConveyorStatusResponse>(cmd).await?)
            }
        }
    }
}
