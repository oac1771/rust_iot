use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    channel::{Channel, Sender},
};
use trouble_host::Address;

pub struct Client<'s> {
    sender: Sender<'s, CriticalSectionRawMutex, Request, 8>,
}

pub enum Request {
    Connect(Address),
    Disconnect,
}

impl<'s> Client<'s> {
    pub fn init() -> Channel<CriticalSectionRawMutex, Request, 8> {
        Channel::new()
    }

    pub fn new(sender: Sender<'s, CriticalSectionRawMutex, Request, 8>) -> Self {
        Self { sender }
    }

    pub async fn connect(&self) {
        let address: Address = Address::random([0xff, 0x8f, 0x1b, 0x05, 0xe4, 0xff]);
        let request = Request::Connect(address);
        self.sender.send(request).await;
    }
}
