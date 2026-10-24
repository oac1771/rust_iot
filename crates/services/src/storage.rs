use crate::{IotCharacteristicReadHandler, IotCharacteristicWriteHandler, WriteError};

use super::uuid_to_ble_bytes;
use log::info;
use trouble_host::{
    prelude::gatt_service,
    types::gatt_traits::{FromGatt, FromGattError},
};
use util::WriteData;
use uuid::Uuid;

const STORAGE_SERVICE_UUID: Uuid = Uuid::from_u128(0xc7d9a5b06c1a4b2c9b3a3d45e6a20000);

pub const STORAGE_DATA_CHAR_UUID: Uuid = Uuid::from_u128(0xc7d9a5b06c1a4b2c9b3a3d45e6a20001);

#[gatt_service(uuid = uuid_to_ble_bytes(&STORAGE_SERVICE_UUID))]
pub struct StorageService {
    #[characteristic(uuid = uuid_to_ble_bytes(&STORAGE_DATA_CHAR_UUID), read, write, value=42)]
    pub data: u8,
}

impl StorageService {
    pub fn data_handle(&self) -> u16 {
        self.data.handle
    }

    pub async fn process_write_data_request(&self, write_data: WriteData) -> u8 {
        let data = <u8>::from_gatt(&write_data).unwrap();
        info!("[storage_service] handling writing data");

        data
    }
}

pub struct StorageServiceDataHandler;

impl IotCharacteristicReadHandler for StorageServiceDataHandler {
    type ReadData = u8;

    fn deserialize(data: &[u8]) -> Result<Self::ReadData, FromGattError> {
        <Self::ReadData as FromGatt>::from_gatt(data)
    }
}

impl IotCharacteristicWriteHandler for StorageServiceDataHandler {
    type WriteData = u8;

    fn serialize(data: &[u8]) -> Result<Self::WriteData, WriteError> {
        Ok(42)
    }
}


// use core::ops::Deref;
// use serde::{Serialize, Deserialize};
// use postcard::{from_bytes, to_vec};
// use heapless::Vec;

// #[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
// struct RefStruct<'a> {
//     bytes: &'a [u8],
//     str_s: &'a str,
// }

// fn foo() {
//     let message = "hElLo";
//     let bytes = [0x01, 0x10, 0x02, 0x20];
//     let output: Vec<u8, 11> = to_vec(&RefStruct {
//         bytes: &bytes,
//         str_s: message,
//     }).unwrap();

//     assert_eq!(
//         &[0x04, 0x01, 0x10, 0x02, 0x20, 0x05, b'h', b'E', b'l', b'L', b'o',],
//         output.deref()
//     );

//     let out: RefStruct = from_bytes(output.deref()).unwrap();
//     assert_eq!(
//         out,
//         RefStruct {
//             bytes: &bytes,
//             str_s: message,
//         }
//     );
// }
