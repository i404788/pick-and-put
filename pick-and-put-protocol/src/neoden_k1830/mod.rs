use conveyor::{ConveyorStatusResponse, NeodenConveyorCommand};
use deku::prelude::*;
use std::sync::atomic::AtomicU8;

pub mod camera;
pub mod conveyor;
pub mod move_nozzle;
pub mod move_xy;

struct SeqUdp {
    socket: tokio::net::UdpSocket,
    seq: AtomicU8,
}

// FIXME: no unwrap
impl SeqUdp {
    async fn conveyor_cmd(&self, cmd: NeodenConveyorCommand) -> ConveyorStatusResponse {
        let seq = self.seq.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let status_req = NeodenReq { seq, data: cmd };

        let cmd = status_req.to_bytes().unwrap();
        self.socket.send(&cmd).await.unwrap();
        let mut buf = [0u8; 1440];
        let len = self.socket.recv(&mut buf).await.unwrap();
        let status = ConveyorStatusResponse::from_bytes((&buf[..len], 0)).unwrap();
        status.1
    }

    async fn raw_cmd(&self, cmd: impl DekuReader<'static> + DekuWriter + NeodenCommand) -> Vec<u8> {
        let seq = self.seq.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let status_req = NeodenReq { seq, data: cmd };
        let cmd = status_req.to_bytes().unwrap();
        self.socket.send(&cmd).await.unwrap();

        self.recv().await
    }

    async fn send_seq(&self, data: &[u8]) {
        let seq = self.seq.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut packet = Vec::with_capacity(data.len() + 1);
        packet.push(seq);
        packet.extend_from_slice(data);
        self.socket.send(&packet).await.unwrap();
    }

    async fn recv(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(1440);
        buf.resize(1440, 0u8);
        let len = self.socket.recv(&mut buf).await.unwrap();
        buf.resize(len, 0);
        buf
    }
}

pub trait NeodenCommand {
    fn port() -> u16;
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct NeodenReq<T: DekuReader<'static> + DekuWriter + NeodenCommand> {
    pub seq: u8,
    pub data: T,
}
