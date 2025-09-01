use std::net::Ipv4Addr;

use super::{NeodenCommand, SeqUdp};
use deku::prelude::*;

impl NeodenCommand for NeodenMoveCommand {
    fn port() -> u16 {
        8032
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenMoveCommand {
    #[deku(id = 0x2)]
    Home,

    #[deku(id = 0x3)]
    OverwritePosition { unknown: [u8; 3], x: f32, y: f32 },

    #[deku(id = 0x4)]
    MoveXY {
        #[deku(magic = b"\x01\x01\x00")]
        position: (f32, f32),
        speed: (f32, f32),
        acceleration: (f32, f32),
    },

    #[deku(id = 0x07)]
    UnknownInitMaybe {
        unknown: [u8; 4], // 0, 1, 0, 0,
    },

    #[deku(id = 0x64)]
    UnknownInitMaybe2,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenMoveResp {
    #[deku(id = 0x0)]
    HeadPosition {
        unknown: [u8; 7],
        target_x: f32,
        current_x: f32,
        unknown2: u32,
        target_y: f32,
        current_y: f32,
        unknown3: [f32; 2], // Maybe work offset?
    },
}

pub struct MoveMan {
    socket: SeqUdp,
}

impl MoveMan {
    pub async fn new() -> Self {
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

        let resp = client.raw_cmd(NeodenMoveCommand::UnknownInitMaybe2).await;
        let resp = NeodenMoveResp::from_bytes((&resp, 0)).unwrap().1;
        println!("init2: {resp:?}");

        let resp = client
            .raw_cmd(NeodenMoveCommand::UnknownInitMaybe {
                unknown: [0, 1, 0, 0],
            })
            .await;
        let resp = NeodenMoveResp::from_bytes((&resp, 0)).unwrap().1;
        println!("init: {resp:?}");

        Self { socket: client }
    }

    pub async fn home(&self) -> NeodenMoveResp {
        let resp = self.socket.raw_cmd(NeodenMoveCommand::Home).await;
        let resp = NeodenMoveResp::from_bytes((&resp, 0)).unwrap().1;
        resp
    }
}
