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

    #[deku(id = 0x04)]
    Capture {
        #[deku(magic = b"\x00\x00\x00")]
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
        receiving: bool, // Maybe
        #[deku(bits = 8)]
        capturing: bool,
        #[deku(bits = 8)]
        ready: bool,
        _padding: u16,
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

    async fn fill_lines(&self, image_dst: &mut [u8], row_set: &mut BTreeSet<u16>) {
        let mut data_buf = [0u8; 1440];
        loop {
            if let Ok(Ok(data_len)) = tokio::time::timeout(
                Duration::from_millis(25),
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
                        _padding,
                    } => {
                        if ready {
                            // Not expecting any more frames
                            println!(
                                "Stopped capture with finish recv={} cap={}, rdy={}, pad={}",
                                receiving, capturing, ready, _padding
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
                        image_dst[line_nr * self.size..(line_nr + 1) * self.size]
                            .copy_from_slice(&line_data);
                    }
                }
            } else {
                // Error occured or timed out
                println!("Stopped capture with timeout");
                break;
            }
        }
    }

    pub async fn capture(
        &mut self,
        brightness: f32,
        outer: bool,
        middle: bool,
        inner: bool,
    ) -> Result<RawImage, &'static str> {
        let mut rows_expected = BTreeSet::<u16>::new();
        for row in 0..self.size {
            rows_expected.insert(row as u16);
        }

        let mut image = Vec::<u8>::with_capacity(self.size * self.size);
        image.resize(self.size * self.size, 0);

        let cmd = NeodenCameraCommand::Capture {
            width: self.size as u32,
            height: self.size as u32,
            brightness: (self.brightness_factor * brightness) as u32,
            _padding: 0u8,
            outer,
            middle,
            inner,
            // Required
            unknown: 1u32,
        };

        let resp = self.socket.raw_cmd(cmd).await;
        let pollresp = CameraResp::from_bytes((&resp, 0)).unwrap().1;
        match pollresp {
            CameraResp::Status {
                receiving,
                capturing,
                ready,
                _padding,
            } => {
                if ready {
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
                    _padding,
                } => {
                    if receiving && ready {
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

        self.fill_lines(&mut image, &mut rows_expected).await;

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

            self.fill_lines(&mut image, &mut rows_expected).await;
        }

        Ok(RawImage(image, self.size))
    }
}
