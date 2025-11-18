use clap::Arg;
use deku::prelude::*;
use pnp_protocol::neoden_k1830::camera::*;
use pnp_protocol::neoden_k1830::conveyor::*;
use pnp_protocol::neoden_k1830::feeder::FeederMan;
use pnp_protocol::neoden_k1830::move_nozzle::AirMode;
use pnp_protocol::neoden_k1830::move_nozzle::NozzleMan;
use pnp_protocol::neoden_k1830::move_xy::MoveMan;
use pnp_protocol::neoden_k1830::move_xy::Waypoint;
use std::f32::consts::PI;
use std::io::BufWriter;
use std::io::Write;
use std::{sync::atomic::AtomicU8, time::Duration};
use tokio::time::Instant;
use tokio::{sync::Mutex, task::yield_now, time::sleep};

use clap::{ArgAction, Command, arg, command, value_parser};

fn png_encoder(
    writer: BufWriter<impl Write>,
    width: u32,
    height: u32,
) -> png::Encoder<'static, BufWriter<impl Write>> {
    let mut encoder = png::Encoder::new(writer, width, height); // Width is 2 pixels and height is 1.
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_gamma(png::ScaledFloat::from_scaled(45455)); // 1.0 / 2.2, scaled by 100000
    encoder.set_source_gamma(png::ScaledFloat::new(1.0 / 2.2)); // 1.0 / 2.2, unscaled, but rounded
    let source_chromaticities = png::SourceChromaticities::new(
        // Using unscaled instantiation here
        (0.31270, 0.32900),
        (0.64000, 0.33000),
        (0.30000, 0.60000),
        (0.15000, 0.06000),
    );
    encoder.set_source_chromaticities(source_chromaticities);
    encoder
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let matches = Command::new("neoden_k1830")
        .version("1.0")
        .author("Ferris <ferris@devdroplets.com>")
        .about("Test functionality of the k1830 rust api")
        .subcommand(
            Command::new("conveyor")
                .about("control conveyor")
                .version("1.0"), // .arg_from_usage("-v --verbose 'Print test information verbosely'"),
        )
        .subcommand(
            Command::new("camera")
                .about("control camera")
                .version("1.0")
                .arg(Arg::new("index").short('i').long("index"))
                .arg(
                    Arg::new("skip-bench")
                        .short('q')
                        .long("skip-bench")
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("camera-crop")
                .about("Test camera crops")
                .version("1.0")
                .arg(Arg::new("index").short('i').long("index"))
                .arg(Arg::new("resolution").short('R').long("resolution"))
                .arg(
                    Arg::new("toggle")
                        .short('t')
                        .long("toggle")
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("camera-move")
                .about("Synchronized movement & control")
                .version("1.0")
                .arg(Arg::new("index").short('i').long("index")),
        )
        .subcommand(
            Command::new("nozzle")
                .about("control nozzles")
                .version("1.0")
                .arg(Arg::new("index").short('i').long("index")),
        )
        .subcommand(
            Command::new("move")
                .about("control head movement")
                .version("1.0"),
        )
        .subcommand(
            Command::new("feed")
                .about("actuate feeder")
                .version("1.0")
                .arg(Arg::new("index").id("index")),
        )
        .get_matches();

    if let Some(submatches) = matches.subcommand_matches("feed") {
        let index = submatches
            .get_one::<String>("index")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);

        let mut feederman = FeederMan::new().await;

        let resp = feederman.open_one(index).await.unwrap();
        // println!("feeder resp {resp:?}");
        sleep(Duration::from_millis(200)).await;
        feederman.close_all().await.unwrap();
    }

    if let Some(_submatches) = matches.subcommand_matches("conveyor") {
        let mut client = ConveyorMan::new().await;
        client
            .command(NeodenConveyorCommand::HomeZero)
            .await
            .unwrap();
        client.wait_until_idle().await.unwrap();
        client.set_track_width(139., false).await.unwrap();
        client.wait_until_idle().await.unwrap();

        let status = client.load_pcb(120.).await.unwrap();
        sleep(Duration::from_millis(500)).await;
        let status = client.clear_pcb(120.).await;
        println!("{status:?}");
    }

    if let Some(submatches) = matches.subcommand_matches("camera-move") {
        let index = submatches
            .get_one::<String>("index")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);

        let mut camera = CameraMan::new(Camera::from_index(index)).await;
        let moveman = MoveMan::new().await.unwrap();

        // Camera may crash after a few unknowns

        if let CameraResp::Status {
            receiving,
            capturing,
            ready,
        } = camera.status().await.unwrap()
            && ready == 0
        {
            let resp = camera.toggle_ready().await;
            println!("unk {resp:?}");
            sleep(Duration::from_millis(100)).await;
        }

        moveman.home().await.unwrap();
        moveman.wait_for_idle().await.unwrap();
        moveman.move_xy(Waypoint::new(400., 7.3)).await.unwrap();
        moveman.wait_for_idle().await.unwrap();

        // X=100 -> 400
        // moveman
        //     .set_trigger_x([220., 240., 260., 280., 300., 320., 340., 360.])
        //     .await;

        // X=400 -> 100
        moveman
            .set_trigger_x([360., 340., 320., 300., 280., 260., 240., 220.])
            .await
            .unwrap();

        // NOTE: concurrent
        moveman.move_xy(Waypoint::new(100., 7.3)).await.unwrap();
        camera
            .capture_on_position_trigger(0.4, true, true, true, Some(240))
            .await
            .unwrap();

        for trigger in 0..8 {
            let frame = camera.fetch_image(trigger, 240).await.unwrap();
            let status = moveman.status().await.unwrap();
            println!("Capture at Move {status:?}");

            let path = format!(r"./camera-{}.png", trigger);
            let path = std::path::Path::new(&path);
            let file = std::fs::File::create(path).unwrap();
            let w = BufWriter::new(file);

            let encoder = png_encoder(w, frame.1 as u32, frame.1 as u32);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&frame.0).unwrap();
        }
    }

    if let Some(submatches) = matches.subcommand_matches("camera-crop") {
        let index = submatches
            .get_one::<String>("index")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);

        let mut camera = CameraMan::new(Camera::from_index(index)).await;

        // Capture/encode test
        if *submatches.get_one::<bool>("toggle").unwrap_or(&false) {
            camera.toggle_ready().await;
        }

        let max_size = camera.max_size();
        let max_size = submatches
            .get_one::<String>("resolution")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(max_size);

        for size in [max_size, max_size / 2, max_size / 4, max_size / 8] {
            let filename = format!("./camera-{}.png", size);
            let path = std::path::Path::new(&filename);
            let file = std::fs::File::create(path).unwrap();
            let w = BufWriter::new(file);

            let start = Instant::now();
            let frame = camera
                .capture(0.8, true, true, true, Some(size))
                .await
                .unwrap();

            let size = frame.1;
            println!("{size}x{size}: {:?}", start.elapsed());
            let encoder = png_encoder(w, frame.1 as u32, frame.1 as u32);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&frame.0).unwrap();
        }
    }

    if let Some(submatches) = matches.subcommand_matches("camera") {
        let index = submatches
            .get_one::<String>("index")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);

        let mut camera = CameraMan::new(Camera::from_index(index)).await;

        // Capture/encode test
        let path = std::path::Path::new(r"./camera.png");
        let file = std::fs::File::create(path).unwrap();
        let w = BufWriter::new(file);

        camera.toggle_ready().await;
        let frame = camera.capture(0.6, true, true, true, None).await.unwrap();
        let encoder = png_encoder(w, frame.1 as u32, frame.1 as u32);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&frame.0).unwrap();

        if !submatches.get_one::<bool>("skip-bench").unwrap_or(&false) {
            // Bench
            const SAMPLES: u32 = 50;
            let start = Instant::now();
            for _ in 0..SAMPLES {
                let frame = camera.capture(0.6, true, true, true, None).await.unwrap();
                // sleep(Duration::from_millis(50)).await;
            }

            let status = camera.status().await;
            println!("{status:02X?} {:?}pf", start.elapsed() / SAMPLES);

            // let resp = camera.poll_resp().await;
        }
    }

    if let Some(submatches) = matches.subcommand_matches("nozzle") {
        let index = submatches
            .get_one::<String>("index")
            .and_then(|v| v.parse::<u8>().ok());

        let nozzleman = NozzleMan::new().await;

        nozzleman.reset().await.unwrap();
        nozzleman.wait_for_idle().await.unwrap();

        if let Some(index) = index {
            nozzleman
                .set_air_control(index, AirMode::Suck)
                .await
                .unwrap();
            tokio::time::sleep(Duration::from_millis(500)).await;
            nozzleman
                .set_air_control(index, AirMode::Stop)
                .await
                .unwrap();

            // println!("rotating");
            // TODO: rotational consistency calibration/validation using this
            nozzleman
                .rotate_nozzle(index, -180., None, None)
                .await
                .unwrap();
            nozzleman.wait_for_idle().await.unwrap();
            // tokio::time::sleep(Duration::from_millis(500)).await;
            nozzleman
                .rotate_nozzle(index, 180., None, None)
                .await
                .unwrap();
            // nozzleman.rotate_nozzle(2, 10.).await;
            nozzleman.wait_for_idle().await.unwrap();

            // println!("moving");
            nozzleman.move_nozzle(index, 35., None, None).await.unwrap();
            nozzleman.wait_for_idle().await.unwrap();
            // tokio::time::sleep(Duration::from_millis(500)).await;
            nozzleman.move_nozzle(index, 20., None, None).await.unwrap();
        } else {
            tokio::time::sleep(Duration::from_millis(500)).await;
            for i in 1..=8 {
                nozzleman.rotate_nozzle(i, -180., None, None).await.unwrap();
            }
            nozzleman.wait_for_idle().await.unwrap();
            for i in 1..=8 {
                nozzleman.rotate_nozzle(i, 180., None, None).await.unwrap();
            }
            nozzleman.wait_for_idle().await.unwrap();
            for i in 1..=8 {
                nozzleman.move_nozzle(i, 35., None, None).await.unwrap();
            }
            nozzleman.wait_for_idle().await.unwrap();
            for i in 1..=8 {
                nozzleman.move_nozzle(i, 20., None, None).await.unwrap();
            }
        }
    }

    if let Some(submatches) = matches.subcommand_matches("move") {
        // Ensure nozzles in safe positions
        // let nozzleman = NozzleMan::new().await;
        // nozzleman.zero_nozzles().await;

        // Get that move on
        let moveman = MoveMan::new().await.unwrap();

        let status = moveman.status().await.unwrap();
        println!("{status:02X?}");

        let status = moveman.home().await.unwrap();
        println!("run: {status:02X?}");

        moveman.wait_for_idle().await.unwrap();

        let status = moveman
            .move_xy(Waypoint {
                position: (34., 518.),
                speed: (400., 400.),
                acceleration: (1500., 1500.),
            })
            .await;
        println!("run: {status:02X?}");

        moveman.wait_for_idle().await.unwrap();

        moveman.move_circle().await.unwrap();

        moveman.wait_for_idle().await.unwrap();

        // let status = moveman.home().await.unwrap();
        // println!("{status:?}");

        todo!("Check initialization & home sequence");
        todo!("Canceling/updating target?");
    }
}
