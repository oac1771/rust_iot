#![no_std]

use log::{error, info};
use trouble_host::{
    connection::{ConnectConfig, RequestedConnParams, ScanConfig},
    prelude::*,
};

pub struct Server;

impl Server {
    pub async fn start<'a, C: Controller>(
        self,
        central: &mut Central<'a, C, DefaultPacketPool>,
        stack: &'a Stack<'a, C, DefaultPacketPool>,
    ) {
        let connect_config = ConnectConfig {
            connect_params: RequestedConnParams::default(),
            scan_config: ScanConfig::default(),
        };
        let connection = match central.connect(&connect_config).await {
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

        info!("Starting Central Server");
        loop {}
    }
}
