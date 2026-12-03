#![no_std]

pub mod client;

use client::Request;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Receiver};
use log::{error, info};
use trouble_host::{
    connection::{ConnectConfig, ScanConfig},
    prelude::*,
};

pub struct Server;

impl Server {
    pub async fn start<'a, C: Controller>(
        central: &mut Central<'a, C, DefaultPacketPool>,
        stack: &'a Stack<'a, C, DefaultPacketPool>,
        receiver: &'a Receiver<'a, CriticalSectionRawMutex, Request, 8>,
    ) {
        loop {
            match receiver.receive().await {
                Request::Connect(target) => Self::connect(central, stack, target).await,
                Request::Disconnect => {}
            }
        }
    }

    async fn connect<'a, C: Controller>(
        central: &mut Central<'a, C, DefaultPacketPool>,
        stack: &'a Stack<'a, C, DefaultPacketPool>,
        target: Address,
    ) {
        let connect_config = ConnectConfig {
            connect_params: Default::default(),
            scan_config: ScanConfig {
                filter_accept_list: &[(target.kind, &target.addr)],
                ..Default::default()
            },
        };

        let connect = central.connect(&connect_config).await;
        let connection = match connect {
            Ok(connection) => connection,
            Err(err) => {
                error!("Error creating connection! {:?}", err);
                return;
            }
        };

        let channel_config = L2capChannelConfig::default();

        let _channel =
            match L2capChannel::create(&stack, &connection, 0x0081, &channel_config).await {
                Ok(channel) => channel,
                Err(err) => {
                    error!("Error creating channel! {:?}", err);
                    return;
                }
            };
        info!("Sent!")
    }
}
