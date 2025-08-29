use conveyor::{ConveyorStatusResponse, NeodenConveyorCommand};
use deku::prelude::*;
use std::sync::atomic::AtomicU8;

pub mod conveyor;

struct SeqUdp {
    socket: tokio::net::UdpSocket,
    seq: AtomicU8,
}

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
}

pub trait NeodenCommand {
    fn port() -> u16;
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct NeodenReq<T: DekuReader<'static> + DekuWriter + NeodenCommand> {
    pub seq: u8,
    pub data: T,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u32")]
pub enum NeodenCameraCommand {
    #[deku(id = 0x04)]
    Capture {
        width: u32,
        height: u32,
        brightness: u32,
        #[deku(bits = 5)]
        _padding: u8,
        #[deku(bits = 1)]
        outer: bool,
        #[deku(bits = 1)]
        middle: bool,
        #[deku(bits = 1)]
        inner: bool,
        #[deku(magic = b"\x00\x00\x00")]
        unknown: u32,
    },

    #[deku(id = 0x10005)]
    ReceiveCapture { unknown: u16 },

    #[deku(id = 0x05)]
    Reset(#[deku(count = "962")] Vec<u8>),
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "width: u32")]
pub struct CaptureLineResp {
    #[deku(magic = b"\x01", bits = 8)]
    receving: bool, // Maybe
    #[deku(bits = 8)]
    capturing: bool,
    #[deku(bits = 8)]
    ready: bool,
    _padding: u16,
}
