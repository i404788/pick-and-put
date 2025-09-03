use std::{f32::consts::TAU, net::Ipv4Addr, time::Duration};

use crate::PnpCommunicationError;

use super::{NeodenCommand, SeqUdp};
use deku::prelude::*;
use tokio::time::sleep;

impl NeodenCommand for NeodenMoveCommand {
    fn port() -> u16 {
        8032
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct Waypoint {
    pub position: (f32, f32),
    pub speed: (f32, f32),
    pub acceleration: (f32, f32),
}

impl Waypoint {
    pub fn new(x: f32, y: f32) -> Self {
        Waypoint {
            position: (x, y),
            speed: (300., 300.),
            acceleration: (1000., 1000.),
        }
    }

    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = (speed, speed);
        self
    }

    pub fn with_accel(mut self, accel: f32) -> Self {
        self.acceleration = (accel, accel);
        self
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenMoveCommand {
    #[deku(id = 0x0)]
    Status,

    #[deku(id = 0x2)]
    Home,

    #[deku(id = 0x3)]
    OverwritePosition { unknown: [u8; 3], x: f32, y: f32 },

    #[deku(id = 0x4)]
    MoveXYLocal {
        // TODO: try the 1i16 as array length for position or entire array
        #[deku(bits = 8)]
        x_axis_enabled: bool,
        #[deku(bits = 8)]
        y_axis_enabled: bool,
        unknown: u8,

        waypoint: Waypoint,
    },

    // Unsure how it's used exactly
    #[deku(id = 0x06)]
    SetCameraTriggersXAxis {
        unknown: [u8; 3],
        // #[deku(magic = b"\x00\x00\x00")]
        x_pos: [f32; 8],
    },

    // NOTE: 5,6 also exist, but no example found
    #[deku(id = 0x07)]
    SetStatusIndicators {
        #[deku(bits = 8)]
        red: bool,
        #[deku(bits = 8)]
        green: bool,
        #[deku(bits = 8)]
        yellow: bool,
        #[deku(bits = 8)]
        buzzer: bool,
    },

    #[deku(id = 0x64)]
    UnknownInitMaybe,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct AxisFlags {
    #[deku(bits = 3)]
    unknown: u8,
    #[deku(bits = 1)]
    ramp: bool,
    #[deku(bits = 2)]
    unknown2: u8, // NOTE change to 01 sometimes for Y (while moving?)
    #[deku(bits = 1)]
    idle: bool,
    #[deku(bits = 1)]
    moving: bool,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenMoveResp {
    #[deku(id = 0x0)]
    HeadPosition {
        #[deku(bits = 6)]
        unknown_flags: u8,
        #[deku(bits = 1)]
        busy: bool, // Maybe; high when processing events
        #[deku(bits = 1)]
        initialized: bool,
        x_axis_flags: AxisFlags, // 1=Moving, 2=Idle, 16=Ramp,
        y_axis_flags: AxisFlags,

        unknown: [u8; 4],
        target_x: f32,
        current_x: f32,
        unknown2: u32,
        target_y: f32,
        current_y: f32,
        unknown3: [f32; 2], // Maybe work offset?
    },

    #[deku(id = 100)]
    Uninitialized {
        #[deku(read_all)]
        data: Vec<u8>,
    },
}

impl NeodenMoveResp {
    pub fn is_idle(&self) -> Result<bool, PnpCommunicationError> {
        match self {
            NeodenMoveResp::HeadPosition {
                busy: false,
                x_axis_flags: AxisFlags { moving: false, .. },
                y_axis_flags: AxisFlags { moving: false, .. },
                ..
            } => Ok(true),
            NeodenMoveResp::Uninitialized { .. } => Err(PnpCommunicationError::StateError(
                "Moveman uninitialized waiting for idle",
            ))?,
            _ => Ok(false),
        }
    }
}

pub struct MoveMan {
    socket: SeqUdp,
}

impl MoveMan {
    pub async fn new() -> Result<Self, PnpCommunicationError> {
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", NeodenMoveCommand::port()))
            .await
            .unwrap();

        let ip = Ipv4Addr::new(192, 168, 1, 32);
        socket
            .connect((ip, NeodenMoveCommand::port()))
            .await
            .unwrap();

        let client = SeqUdp {
            socket,
            seq: 0.into(),
        };

        let resp = client
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::UnknownInitMaybe)
            .await?;
        println!("init2: {resp:?}");

        Ok(Self { socket: client })
    }

    pub async fn set_indicators(
        &self,
        red: bool,
        green: bool,
        yellow: bool,
        buzzer: bool,
    ) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::SetStatusIndicators {
                red,
                green,
                yellow,
                buzzer,
            })
            .await?;
        Ok(resp)
    }

    pub async fn status(&self) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::Status)
            .await?;

        Ok(resp)
    }

    pub async fn wait_for_idle(&self) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let pos = loop {
            sleep(Duration::from_millis(25)).await;
            let status = self.status().await;
            println!("{status:02X?}");

            let status = self.status().await?;
            if status.is_idle()? {
                break status;
            }
        };

        Ok(pos)
    }

    #[doc(hidden)]
    pub async fn move_circle(&self) -> Result<NeodenMoveResp, PnpCommunicationError> {
        for i in 0..20 {
            let angle = (TAU / 20.) * i as f32;
            let x = angle.cos() * 150. + 200.;
            let y = angle.sin() * 150. + 200.;

            let x_speed = angle.sin() * 500. + 100.;
            let y_speed = angle.cos() * 500. + 100.;

            let resp = self
                .socket
                .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::MoveXYLocal {
                    x_axis_enabled: true,
                    y_axis_enabled: true,
                    unknown: 0x0,
                    waypoint: Waypoint {
                        position: (x, y),
                        speed: (x_speed, y_speed),
                        acceleration: (500., 500.),
                    },
                })
                .await?;

            println!("{resp:02X?}");
            self.wait_for_idle().await?;
        }
        // resp

        // self.wait_for_ready().await;
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::Status)
            .await?;

        Ok(resp)
        // println!("\tunknown: {resp:02X?}");

        // let resp = self
        //     .socket
        //     .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::MoveXY {
        //         x_axis_enabled: true,
        //         y_axis_enabled: true,
        //         unknown: 0x1,
        //         waypoint: Waypoint {
        //             position: (400., 400.),
        //             speed: (400., 400.),
        //             acceleration: (1500., 1500.),
        //         },
        //     })
        //     .await;
        // let resp = NeodenMoveResp::from_bytes((&resp, 0)).unwrap().1;
        // resp
    }

    pub async fn set_trigger_x(
        &self,
        x_pos: [f32; 8],
    ) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::SetCameraTriggersXAxis {
                // b1XX causes no trigger
                // b01X causes regular trigger
                // b001 causes regular trigger
                unknown: [0, 0, 0],
                x_pos,
            })
            .await?;

        Ok(resp)
    }

    pub async fn overwrite_position(
        &self,
        position: (f32, f32),
    ) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::OverwritePosition {
                unknown: [1, 1, 0],
                x: position.0,
                y: position.1,
            })
            .await?;
        Ok(resp)
    }

    pub async fn move_xy(
        &self,
        waypoint: Waypoint,
    ) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::MoveXYLocal {
                x_axis_enabled: true,
                y_axis_enabled: true,
                unknown: 0,
                waypoint,
            })
            .await?;
        Ok(resp)
    }

    pub async fn home(&self) -> Result<NeodenMoveResp, PnpCommunicationError> {
        let resp = self
            .socket
            .deku_cmd::<NeodenMoveResp>(NeodenMoveCommand::Home)
            .await?;
        Ok(resp)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parser() {
        let bin =
            hex::decode("000012121800000041e0de42f4bdde4200000000a145fa40ee7ceb400000000000001041")
                .unwrap();
        let resp = NeodenMoveResp::from_bytes((&bin, 0)).unwrap();
        println!("resp: {resp:?}");

        let bin =
            hex::decode("06000000cc617543e6308543e6b08f43e6309a43e6b0a443e630af43e6b0b943e630c443")
                .unwrap();
        let resp = NeodenMoveCommand::from_bytes((&bin, 0)).unwrap();
        println!("req {resp:?}");

        let bin =
            hex::decode("000112121800000041e0de42f4bdde4200000000a145fa40ee7ceb400000000000001041")
                .unwrap();
        let resp = NeodenMoveResp::from_bytes((&bin, 0)).unwrap();
        println!("resp: {resp:?}");

        let bin = hex::decode("04010100923dce437329fd40000096430000964300803b4500606a46").unwrap();
        let resp = NeodenMoveCommand::from_bytes((&bin, 0)).unwrap();
        println!("req {resp:?}");

        let bin =
            hex::decode("000213131800000041e0de4271bdde4200000000a145fa401f85eb400000000000000040")
                .unwrap();
        let resp = NeodenMoveResp::from_bytes((&bin, 0)).unwrap();
        println!("resp: {resp:?}");
        panic!()
    }
}
