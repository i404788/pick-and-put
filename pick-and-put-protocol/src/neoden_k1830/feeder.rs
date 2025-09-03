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
    Actuate { feeders: [FeederState; 33] },
}

pub struct FeederMan {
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
            .connect((ip, NeodenFeederCommand::port()))
            .await
            .unwrap();

        let back = SeqUdp {
            socket,
            seq: 0.into(),
        };

        FeederMan { front, back }
    }

    pub async fn close_all(&self) -> Result<(), PnpCommunicationError> {
        let state = [FeederState::Close; 33];
        let data = NeodenFeederCommand::Actuate { feeders: state }.to_bytes()?;
        self.front.send_seq(&data).await;
        self.back.send_seq(&data).await;

        // self.back
        //     .deku_cmd::<FeederResp>(NeodenFeederCommand::Actuate { feeders: state })
        //     .await?;

        Ok(())
    }

    pub async fn open_one(&self, id: usize) -> Result<(), PnpCommunicationError> {
        match id {
            1..=33 => {
                let mut state = [FeederState::Close; 33];
                state[id - 1] = FeederState::Open;
                let data = NeodenFeederCommand::Actuate { feeders: state }.to_bytes()?;
                self.front.send_seq(&data).await;
            }
            34..=66 => {
                let mut state = [FeederState::Close; 33];
                // FIXME: off-by-one?
                state[67 - id] = FeederState::Open;
                let data = NeodenFeederCommand::Actuate { feeders: state }.to_bytes()?;
                self.back.send_seq(&data).await;
            }
            _ => panic!("Invalid feeder id {}", id),
        }
        Ok(())
    }
}
