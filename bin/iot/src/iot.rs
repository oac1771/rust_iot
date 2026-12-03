use central_server::{Server as CentralServer, client::Client};
use embassy_futures::join::join3;
use log::info;
use peripheral_server::{Server as PeripheralServer, config::Config as PeripheralConfig};
use trouble_host::prelude::*;

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 3;
const PERIPHERAL_UUID: Option<&str> = option_env!("PERIPHERAL_UUID");

pub async fn run<C>(controller: C)
where
    C: Controller,
{
    let address = Address::random([0xff, 0x8f, 0x1a, 0x05, 0xe4, 0xff]);

    let mut resources: HostResources<DefaultPacketPool, CONNECTIONS_MAX, L2CAP_CHANNELS_MAX> =
        HostResources::new();
    let stack = trouble_host::new(controller, &mut resources).set_random_address(address);
    let Host {
        mut peripheral,
        mut central,
        runner,
        ..
    } = stack.build();

    let channel = Client::init();
    let receiver = channel.receiver();
    let sender = channel.sender();
    let central_client = Client::new(sender);

    let uuid = PERIPHERAL_UUID.unwrap_or("UUID");
    info!("Peripheral UUID: {}", uuid);
    let peripheral_config = PeripheralConfig::new(uuid.as_bytes());
    let peripheral_server = PeripheralServer::init().unwrap();

    join3(
        ble_task(runner),
        peripheral_server.start(&mut peripheral, &stack, peripheral_config, &central_client),
        CentralServer::start(&mut central, &stack, &receiver),
    )
    .await;
}

async fn ble_task<C: Controller, P: PacketPool>(mut runner: Runner<'_, C, P>) {
    loop {
        if let Err(e) = runner.run().await {
            panic!("[runner] error: {:?}", e);
        }
    }
}
