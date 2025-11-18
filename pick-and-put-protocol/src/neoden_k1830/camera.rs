use crate::{PnpCommunicationError, neoden_k1830::SeqUdp};
use deku::prelude::*;
use std::{collections::BTreeSet, net::Ipv4Addr, time::Duration};
use tokio::time::sleep;

use super::NeodenCommand;

impl NeodenCommand for NeodenCameraCommand {
    fn port() -> u16 {
        8040
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct ReqLineCmd {
    page: u8,

    #[deku(bits = 8)]
    recv_all: bool,

    #[deku(magic = b"\x00")]
    len: u16,

    #[deku(count = "len")]
    parameters: Vec<u16>,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum NeodenCameraCommand {
    #[deku(id = 0x01)]
    Status,

    /// Will not respond if capture is not active, and may cause it to become unready
    ///  sending it again should resolve it (effectively a toggle ready)
    #[deku(id = 0x02)]
    CancelCapture,

    #[deku(id = 0x04)]
    Capture {
        unknown3: [u8; 3],
        // #[deku(magic = b"\x00\x00\x00")]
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
        immediate_trigger: u32,
    },

    // #[deku(id = 0x10005)]
    // ReceiveCapture {
    //     #[deku(magic = "\x00x50")]
    //     unknown: u16
    // },
    ///
    /// NOTE: seems to just be the enumeration of 0..480 so maybe it's for ack'ing the response?
    #[deku(id = 0x05)]
    ReqLine(ReqLineCmd),

    #[deku(id = 0x64)]
    Initialize,
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
#[deku(id_type = "u8")]
pub enum CameraResp {
    #[deku(id = 0x01)]
    Status {
        #[deku(bits = 8)]
        receiving: u8, // Maybe
        #[deku(bits = 8)]
        capturing: u8,
        #[deku(bits = 8)]
        ready: u8,
        // _padding: u16,
    },

    #[deku(id = 0x03)]
    FrameLine {
        page: u8,
        line_nr: u16,
        #[deku(read_all)]
        line_data: Vec<u8>,
    },

    // NOTE: could also just be Ping
    #[deku(id = 0x64)]
    Initialized { unknown: [u8; 7] },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Camera {
    Left = 0,
    Right = 1,
    Front = 2,
    Back = 3,
}

impl Camera {
    pub fn from_index(index: usize) -> Self {
        assert!(index < 4,);
        match index {
            0 => Camera::Left,
            1 => Camera::Right,
            2 => Camera::Front,
            3 => Camera::Back,
            4.. => panic!("Only 4 cameras are known"),
        }
    }

    pub fn max_size(&self) -> usize {
        match self {
            Camera::Left | Camera::Right => 480,
            Camera::Front | Camera::Back => 960,
        }
    }

    pub fn cmd_port(&self) -> u16 {
        NeodenCameraCommand::port()
            + match self {
                Self::Left => 0,
                Self::Right => 1,
                Self::Front => 2,
                Self::Back => 3,
            }
    }

    pub fn data_port(&self) -> u16 {
        NeodenCameraCommand::port()
            + match self {
                Self::Left => 100,
                Self::Right => 101,
                Self::Front => 102,
                Self::Back => 103,
            }
    }

    pub fn ip_addr(&self) -> Ipv4Addr {
        Ipv4Addr::new(192, 168, 1, 40 + (*self as u8))
    }

    pub fn brightness_factor(&self) -> f32 {
        match self {
            Camera::Left | Camera::Right => 15.,
            Camera::Front | Camera::Back => 850.,
        }
    }
}

pub struct RawImage(pub Vec<u8>, pub usize);

pub struct CameraMan {
    socket: SeqUdp,
    data_socket: tokio::net::UdpSocket,
    camera: Camera,
}

impl CameraMan {
    pub async fn new(camera: Camera) -> Self {
        // assert!(idx < 4, "Only 4 cameras available");
        println!("Connecting to {camera:?}");

        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", camera.cmd_port()))
            .await
            .unwrap();
        socket
            .connect((camera.ip_addr(), camera.cmd_port()))
            .await
            .unwrap();

        let data_socket = tokio::net::UdpSocket::bind(("0.0.0.0", camera.data_port()))
            .await
            .unwrap();
        data_socket
            .connect((camera.ip_addr(), camera.cmd_port()))
            .await
            .unwrap();

        let client = SeqUdp {
            socket,
            seq: 0.into(),
        };

        CameraMan {
            socket: client,
            data_socket,
            camera,
        }
    }

    pub fn max_size(&self) -> usize {
        self.camera.max_size()
    }

    pub async fn status(&self) -> Result<CameraResp, PnpCommunicationError> {
        Ok(self
            .socket
            .deku_cmd::<CameraResp>(NeodenCameraCommand::Status)
            .await?)
    }

    pub async fn poll_resp(&self) -> Result<CameraResp, PnpCommunicationError> {
        let packet = self.socket.recv().await;
        Ok(CameraResp::from_bytes((&packet, 0))?.1)
    }

    pub async fn toggle_ready(&self) {
        // Might not respond, depending on state
        tokio::time::timeout(
            Duration::from_millis(15),
            self.socket
                .deku_cmd::<CameraResp>(NeodenCameraCommand::CancelCapture),
        )
        .await
        .ok();
    }

    // async fn resize_capture(
    //     &self,
    //     width: usize,
    //     height: usize,
    // ) -> Result<(), PnpCommunicationError> {
    //     // Don't know what this does, could set up the trigger could clear the buffer
    //     let cmd = NeodenCameraCommand::Capture {
    //         // TODO: figure out this black magic, seems to do with immediate trigger
    //         unknown3: [0x63, 0xA5, 0xBE],
    //         width: width as u32,
    //         height: height as u32,
    //         brightness: (self.brightness_factor * 0.1) as u32,
    //         _padding: 0u8,
    //         outer: false,
    //         middle: false,
    //         inner: false,
    //         immediate_trigger: 1u32,
    //     };

    //     let pollresp = self.socket.deku_cmd::<CameraResp>(cmd).await?;
    //     println!("pollresp: {pollresp:?}");
    //     let needs_wait = match pollresp {
    //         CameraResp::Status {
    //             receiving,
    //             capturing,
    //             ready,
    //             ..
    //         } => {
    //             if ready != 0 {
    //                 return Err(PnpCommunicationError::StateError("Camera didn't start"));
    //             }
    //             capturing == 0
    //         }
    //         CameraResp::FrameLine { .. } => unreachable!(),
    //     };

    //     if needs_wait {
    //         let mut data_buf = [0u8; 1440];
    //         loop {
    //             let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
    //             let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
    //                 .unwrap()
    //                 .1;

    //             println!("pollresp: {pollresp:?}");
    //             match pollresp {
    //                 CameraResp::Status {
    //                     receiving,
    //                     capturing,
    //                     ready,
    //                     ..
    //                 } => {
    //                     if capturing == 1 {
    //                         break;
    //                     }
    //                 }
    //                 CameraResp::FrameLine {
    //                     page,
    //                     line_nr,
    //                     line_data,
    //                 } => {}
    //             }
    //         }
    //     }

    //     Ok(())
    // }

    async fn fill_lines(&self, image_dst: &mut [u8], row_set: &mut BTreeSet<u16>, size: usize) {
        let mut data_buf = [0u8; 1440];
        loop {
            if let Ok(Ok(data_len)) = tokio::time::timeout(
                Duration::from_millis(5),
                self.data_socket.recv(&mut data_buf),
            )
            .await
            {
                match CameraResp::from_bytes((&data_buf[..data_len], 0))
                    .unwrap()
                    .1
                {
                    CameraResp::Status {
                        receiving,
                        capturing,
                        ready,
                        ..
                    } => {
                        if ready != 0 {
                            // Not expecting any more frames
                            // FIXME: inf loop on edge case with `Stopped capture with finish recv=0 cap=0, rdy=1`
                            println!(
                                "Stopped capture with finish recv={receiving} cap={capturing}, rdy={ready}"
                            );
                            break;
                        }
                    }
                    CameraResp::FrameLine {
                        line_nr, line_data, ..
                    } => {
                        // assert_eq!(page, 0x00); // For anomoly detection
                        log::trace!("Received line {line_nr} of size {}", line_data.len());
                        row_set.remove(&line_nr);
                        let line_nr = line_nr as usize;
                        image_dst[line_nr * size..(line_nr + 1) * size].copy_from_slice(&line_data);
                    }
                    CameraResp::Initialized { unknown } => unreachable!(),
                }
            } else {
                // Error occured or timed out
                // FIXME: race condition possible which inf loops here
                // println!("Stopped capture with timeout");
                break;
            }
        }
    }

    pub async fn fetch_image(
        &self,
        page: u8,
        size: usize,
    ) -> Result<RawImage, PnpCommunicationError> {
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..size {
            rows_expected.insert(row as u16);
        }

        let mut image = vec![0; size * size];

        self.socket
            .deku_cmd::<CameraResp>(NeodenCameraCommand::ReqLine(ReqLineCmd {
                page,
                recv_all: true,
                len: 0,
                parameters: vec![],
            }))
            .await?;

        self.fill_lines(&mut image, &mut rows_expected, size).await;

        // TODO: max-retry count
        while !rows_expected.is_empty() {
            // Re-request missing lines
            self.socket
                .deku_cmd::<CameraResp>(NeodenCameraCommand::ReqLine(ReqLineCmd {
                    page: 0,
                    recv_all: false,
                    len: rows_expected.len() as u16,
                    parameters: rows_expected.iter().cloned().collect(),
                }))
                .await?;

            self.fill_lines(&mut image, &mut rows_expected, size).await;
        }

        Ok(RawImage(image, size))
    }

    /// This function only works for the base-stations, the head camera's will freeze seemingly
    pub async fn capture_on_position_trigger(
        &mut self,
        brightness: f32,
        outer: bool,
        middle: bool,
        inner: bool,
        size: Option<usize>,
    ) -> Result<(), PnpCommunicationError> {
        assert!(
            brightness < 1. && brightness > 0.,
            "Brightness out of range"
        );

        let max_size = self.camera.max_size();
        let size = size.unwrap_or(max_size).min(max_size);

        println!("Deferred capture");
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..size {
            rows_expected.insert(row as u16);
        }

        // TODO: add timeout

        let cmd = NeodenCameraCommand::Capture {
            unknown3: [0, 0, 0],
            width: size as u32,
            height: size as u32,
            brightness: (self.camera.brightness_factor() * brightness) as u32,
            _padding: 0u8,
            outer,
            middle,
            inner,
            immediate_trigger: 0u32,
        };

        let pollresp = self.socket.deku_cmd::<CameraResp>(cmd).await?;
        println!("Trigger Start {pollresp:?}");
        match pollresp {
            CameraResp::Status { ready, .. } => {
                if ready != 0 {
                    return Err(PnpCommunicationError::StateError("Camera didn't start"));
                }
            }
            CameraResp::FrameLine { .. } => unreachable!(),
            CameraResp::Initialized { unknown } => unreachable!(),
        }

        println!("Waiting for trigger...");
        // TODO: add timeout
        let mut data_buf = [0u8; 1440];
        loop {
            let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
            let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
                .expect("Bad response")
                .1;

            println!("status update {pollresp:?}");
            match pollresp {
                CameraResp::Status {
                    receiving, ready, ..
                } => {
                    if receiving != 0 && ready == 0xff {
                        break;
                    }
                }
                CameraResp::FrameLine { .. } => {}
                CameraResp::Initialized { unknown } => unreachable!(),
            }
        }

        println!("Got tigger, images ready");
        Ok(())
    }

    pub async fn capture(
        &self,
        brightness: f32,
        outer: bool,
        middle: bool,
        inner: bool,
        size: Option<usize>,
    ) -> Result<RawImage, PnpCommunicationError> {
        assert!(
            brightness < 1. && brightness > 0.,
            "Brightness out of range"
        );

        let size = size.unwrap_or(self.camera.max_size());
        let size = size.div_ceil(4) * 4; // Size needs to be multiple of 4

        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..size {
            rows_expected.insert(row as u16);
        }

        let mut image = vec![0; size * size];

        // self.socket.deku_cmd::<CameraResp>(NeodenCameraCommand::Status).await?;

        let mut data_buf = [0u8; 1440];
        for i in 0..2 {
            // FIXME: Camera didn't start occurs whenever a higher resolution is selected after a lower once
            //  issuing the command twice starts it but corrupts it
            //  using toggle_ready fixes it every other time (corrupt, ok, corrupt ok) filtering for only the predicate case
            //  with an additional delay it's about 1/5 chance

            // Clear data_socket to avoid false-positive completions
            self.data_socket.try_recv(&mut data_buf).ok();

            let cmd = NeodenCameraCommand::Capture {
                unknown3: [0u8; 3],
                width: size as u32,
                height: size as u32,
                brightness: (self.camera.brightness_factor() * brightness) as u32,
                _padding: 0u8,
                outer,
                middle,
                inner,
                // Required
                immediate_trigger: 1u32,
            };

            let mut pollresp = self.socket.deku_cmd::<CameraResp>(cmd).await?;
            log::trace!("capture status {:?}", pollresp);
            match pollresp {
                CameraResp::Status {
                    receiving,
                    capturing,
                    ready,
                    ..
                } => {
                    if ready != 0 {
                        println!("Bad resp recv={receiving} cap={capturing} rdy={ready}");
                        if i == 0 {
                            sleep(Duration::from_millis(10)).await;
                            continue;
                        }
                        return Err(PnpCommunicationError::StateError("Camera didn't start"));
                    }
                    break;
                }
                CameraResp::FrameLine { .. } => unreachable!(),
                CameraResp::Initialized { .. } => unreachable!(),
            }
        }

        // println!("pollresp: {pollresp:02X?}");

        loop {
            let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
            let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
                .expect("Bad response")
                .1;
            log::trace!("data-ch status {:?}", pollresp);
            match pollresp {
                CameraResp::Status {
                    receiving, ready, ..
                } => {
                    if receiving != 0 && ready != 0 {
                        break;
                    }
                }
                CameraResp::FrameLine { .. } => {}
                CameraResp::Initialized { .. } => unreachable!(),
            }
        }

        // Initial bulk query
        self.socket
            .deku_cmd::<CameraResp>(NeodenCameraCommand::ReqLine(ReqLineCmd {
                page: 0,
                recv_all: true,
                len: 0,
                parameters: vec![],
            }))
            .await?;

        self.fill_lines(&mut image, &mut rows_expected, size).await;

        // TODO: max-retry count
        while !rows_expected.is_empty() {
            // Re-request missing lines
            self.socket
                .deku_cmd::<CameraResp>(NeodenCameraCommand::ReqLine(ReqLineCmd {
                    page: 0,
                    recv_all: false,
                    len: rows_expected.len() as u16,
                    parameters: rows_expected.iter().cloned().collect(),
                }))
                .await?;

            self.fill_lines(&mut image, &mut rows_expected, size).await;
        }

        Ok(RawImage(image, size))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_odd_reqs() {
        let bin = hex::decode("080402f5bee0010000e0010000540100000000000001000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("{cmd:02X?}");

        let bin = hex::decode("010100010000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("resp {cmd:02X?}");

        let bin = hex::decode("010101000000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("resp {cmd:02X?}");

        let bin = hex::decode("0a04000000e0010000e0010000540100000700000000000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("{cmd:02X?}");

        let bin = hex::decode("0101ff000000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("resp {cmd:02X?}");

        let bin = hex::decode("010100ff0000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("resp {cmd:02X?}");

        panic!()
    }

    #[test]
    fn test_camera_req() {
        // 960
        let bin = hex::decode("0c0463a5bef0000000f0000000540100000000000001000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin[1..], 0)).unwrap().1;
        println!("{cmd:02X?}");

        // 240
        let bin = hex::decode("047babbec0030000c0030000540100000700000001000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin, 0)).unwrap().1;
        println!("{cmd:02X?}");

        // Triggered 240
        let bin = hex::decode("04000000f0000000f0000000540100000700000000000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin, 0)).unwrap().1;

        println!("{cmd:02X?}");

        let bin = hex::decode("010101000000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;

        println!("resp {cmd:02X?}");

        let bin = hex::decode("010100010000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;

        println!("resp {cmd:02X?}");

        let bin = hex::decode("0d04000000f0000000f0000000540100000700000000000000").unwrap();
        let cmd = NeodenCameraCommand::from_bytes((&bin[1..], 0)).unwrap().1;

        println!("{cmd:02X?}");

        let bin = hex::decode("010100ff0000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;

        println!("resp {cmd:02X?}");

        let bin = hex::decode("0101ff000000").unwrap();
        let cmd = CameraResp::from_bytes((&bin[1..], 0)).unwrap().1;

        println!("resp {cmd:02X?}");
    }
}
