use crate::neoden_k1830::SeqUdp;
use deku::prelude::*;
use std::{collections::BTreeSet, net::Ipv4Addr, time::Duration};

use super::NeodenCommand;

impl NeodenCommand for NeodenCameraCommand {
    fn port() -> u16 {
        8040
    }
}

#[derive(Debug, PartialEq, DekuRead, DekuWrite)]
pub struct ReqLineCmd {
    #[deku(magic = b"\x00", bits = 8)]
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
        unknown: u8,
        line_nr: u16,
        #[deku(read_all)]
        line_data: Vec<u8>,
    },
}

pub struct RawImage(pub Vec<u8>, pub usize);

pub struct CameraMan {
    socket: SeqUdp,
    data_socket: tokio::net::UdpSocket,
    size: usize,
    port: u16,
    brightness_factor: f32,
}

impl CameraMan {
    pub async fn new(idx: usize) -> Self {
        assert!(idx < 4, "Only 4 cameras available");

        let port = NeodenCameraCommand::port() + idx as u16;
        let size = if idx >= 2 { 960 } else { 480 };
        let socket = tokio::net::UdpSocket::bind(("0.0.0.0", port))
            .await
            .unwrap();

        let ip = Ipv4Addr::new(192, 168, 1, 40 + idx as u8);
        socket.connect((ip, port)).await.unwrap();

        let data_socket = tokio::net::UdpSocket::bind(("0.0.0.0", port + 100))
            .await
            .unwrap();

        data_socket.connect((ip, port)).await.unwrap();

        let client = SeqUdp {
            socket,
            seq: 0.into(),
        };

        CameraMan {
            socket: client,
            data_socket,
            size,
            port,
            brightness_factor: if idx >= 2 { 850. } else { 15. },
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub async fn status(&self) -> CameraResp {
        let resp = self.socket.raw_cmd(NeodenCameraCommand::Status).await;
        CameraResp::from_bytes((&resp, 0)).unwrap().1
    }

    pub async fn poll_resp(&self) -> CameraResp {
        let packet = self.socket.recv().await;
        CameraResp::from_bytes((&packet, 0)).unwrap().1
    }

    pub async fn unknown(&self) -> CameraResp {
        let resp = self
            .socket
            .raw_cmd(NeodenCameraCommand::CancelCapture)
            .await;
        CameraResp::from_bytes((&resp, 0)).unwrap().1
    }

    async fn resize_capture(&self, width: usize, height: usize) -> Result<(), &'static str> {
        // Don't know what this does, could set up the trigger could clear the buffer
        let cmd = NeodenCameraCommand::Capture {
            // TODO: figure out this black magic, seems to do with immediate trigger
            unknown3: [0x63, 0xA5, 0xBE],
            width: width as u32,
            height: height as u32,
            brightness: (self.brightness_factor * 0.1) as u32,
            _padding: 0u8,
            outer: false,
            middle: false,
            inner: false,
            immediate_trigger: 1u32,
        };

        let resp = self.socket.raw_cmd(cmd).await;
        let pollresp = CameraResp::from_bytes((&resp, 0)).unwrap().1;
        println!("pollresp: {pollresp:?}");
        let needs_wait = match pollresp {
            CameraResp::Status {
                receiving,
                capturing,
                ready,
                ..
            } => {
                if ready != 0 {
                    return Err("Camera didn't start");
                }
                capturing == 0
            }
            CameraResp::FrameLine { .. } => unreachable!(),
        };

        if needs_wait {
            let mut data_buf = [0u8; 1440];
            loop {
                let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
                let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
                    .unwrap()
                    .1;

                println!("pollresp: {pollresp:?}");
                match pollresp {
                    CameraResp::Status {
                        receiving,
                        capturing,
                        ready,
                        ..
                    } => {
                        if capturing == 1 {
                            break;
                        }
                    }
                    CameraResp::FrameLine {
                        unknown,
                        line_nr,
                        line_data,
                    } => {}
                }
            }
        }

        Ok(())
    }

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
                            println!(
                                "Stopped capture with finish recv={} cap={}, rdy={}",
                                receiving, capturing, ready
                            );
                            break;
                        }
                    }
                    CameraResp::FrameLine {
                        unknown,
                        line_nr,
                        line_data,
                    } => {
                        assert_eq!(unknown, 0x00); // For anomoly detection

                        row_set.remove(&line_nr);
                        let line_nr = line_nr as usize;
                        image_dst[line_nr * size..(line_nr + 1) * size].copy_from_slice(&line_data);
                    }
                }
            } else {
                // Error occured or timed out
                println!("Stopped capture with timeout");
                break;
            }
        }
    }

    pub async fn test_magic(&mut self) -> Result<RawImage, &'static str> {
        let size = 240;

        assert!(size <= self.size(), "Size out of range, would crash camera");

        self.resize_capture(size, size).await?;
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..size {
            rows_expected.insert(row as u16);
        }

        let mut image = Vec::<u8>::with_capacity(size * size);
        image.resize(size * size, 0);

        // Initial bulk query
        self.socket
            .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                recv_all: true,
                len: 0,
                parameters: vec![],
            }))
            .await;

        self.fill_lines(&mut image, &mut rows_expected, size).await;

        println!("Missing lines {:?}", rows_expected);

        // TODO: max-retry count
        while !rows_expected.is_empty() {
            // Re-request missing lines
            self.socket
                .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                    recv_all: false,
                    len: rows_expected.len() as u16,
                    parameters: rows_expected.iter().cloned().collect(),
                }))
                .await;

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
    ) -> Result<RawImage, &'static str> {
        assert!(
            brightness < 1. && brightness > 0.,
            "Brightness out of range"
        );

        let size = size.unwrap_or(self.size).min(self.size);
        assert!(size <= self.size(), "Size out of range, would crash camera");

        println!("Deferred capture");
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..size {
            rows_expected.insert(row as u16);
        }

        let mut image = Vec::<u8>::with_capacity(size * size);
        image.resize(size * size, 0);

        // TODO: add timeout

        let cmd = NeodenCameraCommand::Capture {
            unknown3: [0; 3],
            width: size as u32,
            height: size as u32,
            brightness: (self.brightness_factor * brightness) as u32,
            _padding: 0u8,
            outer,
            middle,
            inner,
            immediate_trigger: 0u32,
        };

        let resp = self.socket.raw_cmd(cmd).await;
        let pollresp = CameraResp::from_bytes((&resp, 0)).unwrap().1;
        println!("Trigger Start {pollresp:?}");
        match pollresp {
            CameraResp::Status {
                receiving,
                capturing,
                ready,
                ..
            } => {
                if ready != 0 {
                    return Err("Camera didn't start");
                }
            }
            CameraResp::FrameLine { .. } => unreachable!(),
        }

        println!("Waiting for trigger...");
        // TODO: add timeout
        let mut data_buf = [0u8; 1440];
        loop {
            let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
            let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
                .unwrap()
                .1;

            println!("status update {pollresp:?}");
            match pollresp {
                CameraResp::Status {
                    receiving,
                    capturing,
                    ready,
                    ..
                } => {
                    if receiving != 0 && ready == 0xff {
                        break;
                    }
                }
                CameraResp::FrameLine { .. } => {}
            }
        }

        println!("Got tigger, fetching image");
        // Initial bulk query
        self.socket
            .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                recv_all: true,
                len: 0,
                parameters: vec![],
            }))
            .await;

        self.fill_lines(&mut image, &mut rows_expected, size).await;

        println!("Missing lines {:?}", rows_expected);

        // TODO: max-retry count
        while !rows_expected.is_empty() {
            // Re-request missing lines
            self.socket
                .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                    recv_all: false,
                    len: rows_expected.len() as u16,
                    parameters: rows_expected.iter().cloned().collect(),
                }))
                .await;

            self.fill_lines(&mut image, &mut rows_expected, size).await;
        }

        Ok(RawImage(image, size))
    }

    pub async fn capture(
        &mut self,
        brightness: f32,
        outer: bool,
        middle: bool,
        inner: bool,
    ) -> Result<RawImage, &'static str> {
        assert!(
            brightness < 1. && brightness > 0.,
            "Brightness out of range"
        );
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..self.size {
            rows_expected.insert(row as u16);
        }

        let mut image = Vec::<u8>::with_capacity(self.size * self.size);
        image.resize(self.size * self.size, 0);

        let cmd = NeodenCameraCommand::Capture {
            unknown3: [0u8; 3],
            width: self.size as u32,
            height: self.size as u32,
            brightness: (self.brightness_factor * brightness) as u32,
            _padding: 0u8,
            outer,
            middle,
            inner,
            // Required
            immediate_trigger: 1u32,
        };

        let resp = self.socket.raw_cmd(cmd).await;
        let pollresp = CameraResp::from_bytes((&resp, 0)).unwrap().1;
        match pollresp {
            CameraResp::Status {
                receiving,
                capturing,
                ready,
                ..
            } => {
                if ready != 0 {
                    println!(
                        "Bad resp recv={} cap={} rdy={}",
                        receiving, capturing, ready
                    );
                    return Err("Camera didn't start");
                }
            }
            CameraResp::FrameLine { .. } => unreachable!(),
        }
        // println!("pollresp: {pollresp:02X?}");
        // Camera module will now keep sending status polls (indefinitely?)

        let mut data_buf = [0u8; 1440];
        loop {
            let data_len = self.data_socket.recv(&mut data_buf).await.unwrap();
            let pollresp = CameraResp::from_bytes((&data_buf[..data_len], 0))
                .unwrap()
                .1;
            match pollresp {
                CameraResp::Status {
                    receiving,
                    capturing,
                    ready,
                    ..
                } => {
                    if receiving != 0 && ready != 0 {
                        break;
                    }
                }
                CameraResp::FrameLine {
                    unknown,
                    line_nr,
                    line_data,
                } => {}
            }
        }

        // Initial bulk query
        self.socket
            .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                recv_all: true,
                len: 0,
                parameters: vec![],
            }))
            .await;

        self.fill_lines(&mut image, &mut rows_expected, self.size)
            .await;

        println!("Missing lines {:?}", rows_expected);

        // TODO: max-retry count
        while !rows_expected.is_empty() {
            // Re-request missing lines
            self.socket
                .raw_cmd(NeodenCameraCommand::ReqLine(ReqLineCmd {
                    recv_all: false,
                    len: rows_expected.len() as u16,
                    parameters: rows_expected.iter().cloned().collect(),
                }))
                .await;

            self.fill_lines(&mut image, &mut rows_expected, self.size)
                .await;
        }

        Ok(RawImage(image, self.size))
    }
}

#[cfg(test)]
mod test {
    use super::*;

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

        panic!()
    }
}
