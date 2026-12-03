use crate::IotCharacteristicReadHandler;

use super::uuid_to_ble_bytes;
use trouble_host::{
    prelude::gatt_service,
    types::gatt_traits::{FromGatt, FromGattError},
};
use util::WriteData;
use uuid::Uuid;

const CENTRAL_SERVICE_UUID: Uuid = Uuid::from_u128(0xc7d9a5b06c1a4b2c9b3a3d45e6a30000);

pub const CENTRAL_ADDRESS_CHAR_UUID: Uuid = Uuid::from_u128(0xc7d9a5b06c1a4b2c9b3a3d45e6a30001);
pub const CENTRAL_STATUS_CHAR_UUID: Uuid = Uuid::from_u128(0xc7d9a5b06c1a4b2c9b3a3d45e6a30002);

#[gatt_service(uuid = uuid_to_ble_bytes(&CENTRAL_SERVICE_UUID))]
pub struct CentralService {
    #[characteristic(uuid = uuid_to_ble_bytes(&CENTRAL_ADDRESS_CHAR_UUID), write, value=false)]
    pub address: bool,
    #[characteristic(uuid = uuid_to_ble_bytes(&CENTRAL_STATUS_CHAR_UUID), read, value=true)]
    pub status: bool,
}

impl CentralService {
    pub fn address_handle(&self) -> u16 {
        self.address.handle
    }

    pub async fn process_write_data_request(&self, write_data: WriteData) {
        // process here
    }
}

pub struct CentralServiceStatusHandler;

impl IotCharacteristicReadHandler for CentralServiceStatusHandler {
    type ReadData = bool;

    fn deserialize(data: &[u8]) -> Result<Self::ReadData, FromGattError> {
        <Self::ReadData as FromGatt>::from_gatt(data)
    }
}

// pub struct StorageServiceDataHandler;

// impl IotCharacteristicReadHandler for StorageServiceDataHandler {
//     type ReadData = u8;

//     fn deserialize(data: &[u8]) -> Result<Self::ReadData, FromGattError> {
//         <Self::ReadData as FromGatt>::from_gatt(data)
//     }
// }

// pub struct UpdateStorageData {
//     pub value: u8,
// }

// impl AsGatt for UpdateStorageData {
//     const MIN_SIZE: usize = core::mem::size_of::<u8>();
//     const MAX_SIZE: usize = core::mem::size_of::<u8>();

//     fn as_gatt(&self) -> &[u8] {
//         self.value.as_gatt()
//     }
// }

// impl FromGatt for UpdateStorageData {
//     fn from_gatt(data: &[u8]) -> Result<Self, FromGattError> {
//         let value = u8::from_gatt(data)?;
//         Ok(Self { value })
//     }
// }
