use crate::{PnpCommunicationError, neoden_k1830::SeqUdp};
use core::panic;
use deku::prelude::*;
use std::net::Ipv4Addr;

use super::NeodenCommand;

impl NeodenCommand for NeodenFeederCommand {
    fn port() -> u16 {
        8033
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct FeederResp {
    #[deku(read_all)]
    data: Vec<u8>,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite, Clone, Copy)]
#[repr(u8)]
#[deku(id_type = "u8")]
pub enum FeederState {
    Open = 0x01,
    Close = 0xff,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenFeederCommand {
    #[deku(id = 0x01)]
    Actuate { feeders: [FeederState; 34] },
}

pub struct FeederMan {
    state: [FeederState; 68],
    front: SeqUdp,
    back: SeqUdp,
}

impl FeederMan {
    pub async fn new() -> Self {
        let ip = Ipv4Addr::new(192, 168, 1, 33);
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", NeodenFeederCommand::port()))
            .await
            .unwrap();
        socket
            .connect((ip, NeodenFeederCommand::port()))
            .await
            .unwrap();

        let front = SeqUdp {
            socket,
            seq: 0.into(),
        };

        let ip = Ipv4Addr::new(192, 168, 1, 34);
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", NeodenFeederCommand::port() + 1))
            .await
            .unwrap();
        socket
            .connect((ip, NeodenFeederCommand::port() + 1))
            .await
            .unwrap();

        let back = SeqUdp {
            socket,
            seq: 0.into(),
        };

        FeederMan {
            front,
            back,
            state: [FeederState::Close; 68],
        }
    }

    pub async fn assert_state(&self) -> Result<(), PnpCommunicationError> {
        let data = NeodenFeederCommand::Actuate {
            feeders: self.state[0..34].try_into().unwrap(),
        }
        .to_bytes()?;
        self.front.send_seq(&data).await;

        let data = NeodenFeederCommand::Actuate {
            feeders: self.state[34..68].try_into().unwrap(),
        }
        .to_bytes()?;
        self.back.send_seq(&data).await;

        // let resp = self
        //     .front
        //     .deku_cmd::<NeodenFeederCommand>(NeodenFeederCommand::Actuate {
        //         feeders: self.state[0..33].try_into().unwrap(),
        //     })
        //     .await?;

        // let resp = self
        //             .back
        //             .deku_cmd::<NeodenFeederCommand>(NeodenFeederCommand::Actuate {
        //                 feeders: self.state[34..66].try_into().unwrap(),
        //             })
        //             .await?;
        // TODO: update state using resp
        Ok(())
    }

    pub async fn close_all(&mut self) -> Result<(), PnpCommunicationError> {
        self.state.fill(FeederState::Close);
        // let data = NeodenFeederCommand::Actuate { feeders: state }.to_bytes()?;
        // self.front.send_seq(&data).await;
        // self.back.send_seq(&data).await;

        self.assert_state().await
    }

    pub async fn open_one(&mut self, id: usize) -> Result<(), PnpCommunicationError> {
        match id {
            1..=33 => {
                self.state[id - 1] = FeederState::Open;
            }
            34..=66 => {
                self.state[67 - (id - 34)] = FeederState::Open;
            }
            _ => panic!("Invalid feeder id {}", id),
        }

        self.assert_state().await
    }
}
