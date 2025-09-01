use deku::prelude::*;
use pnp_protocol::neoden_k1830::conveyor::*;
use std::{sync::atomic::AtomicU8, time::Duration};
use tokio::{sync::Mutex, task::yield_now, time::sleep};

#[tokio::main]
async fn main() {
    let mut client = ConveyorMan::new().await;

    // client
    //     .command(NeodenConveyorCommand::SetTrackSize {
    //         raw_track_size: 139. - 49.,
    //         speed: 50.0,
    //         max_size: 200.,
    //     })
    //     .await;

    client.wait_until_idle().await;

    let status = client.load_pcb(120.).await.unwrap();
    sleep(Duration::from_millis(500)).await;
    let status = client.clear_pcb(120.).await;
    println!("{status:?}");

    // let status = client.command(NeodenConveyorCommand::Status).await;
    // println!("{status:?}");

    // let status = client
    //     .command(NeodenConveyorCommand::SetBlock {
    //         state: BlockState::Block,
    //     })
    //     .await;
    // println!("{status:?}");

    // // 10 steps = ~7.25mm;
    // let status = client
    //     .command(NeodenConveyorCommand::Move {
    //         tack_id: 1,
    //         torque: 100,
    //         steps: 100.,
    //         speed: 500.,
    //         accel: 1500.,
    //     })
    //     .await;

    // client.wait_until_idle().await;

    // println!("{status:?}");

    // // SetClamp
    // let status = client
    //     .command(NeodenConveyorCommand::SetClamp { pressure: 1. })
    //     .await;
    // println!("{status:?}");

    // let status = client.conveyor_cmd(NeodenConveyorCommand::HomeZero);

    // let status = client.conveyor_cmd(NeodenConveyorCommand::SetTrackSize {
    //     raw_track_size: 51.,
    //     speed: 50.0,
    //     max_size: 200.,
    // });
}
