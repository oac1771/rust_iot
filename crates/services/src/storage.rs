use super::uuid_to_ble_bytes;
use crate::IotCharacteristicReadHandler;
use trouble_host::{
    prelude::gatt_service,
    types::gatt_traits::{AsGatt, FromGatt, FromGattError},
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

    pub async fn process_write_data_request(
        &self,
        write_data: WriteData,
    ) -> Result<u8, FromGattError> {
        let out: UpdateStorageData = UpdateStorageData::from_gatt(&write_data)?;
        Ok(out.value)
    }
}

pub struct StorageServiceDataHandler;

impl IotCharacteristicReadHandler for StorageServiceDataHandler {
    type ReadData = u8;

    fn deserialize(data: &[u8]) -> Result<Self::ReadData, FromGattError> {
        <Self::ReadData as FromGatt>::from_gatt(data)
    }
}

pub struct UpdateStorageData {
    pub value: u8,
}

impl AsGatt for UpdateStorageData {
    const MIN_SIZE: usize = core::mem::size_of::<u8>();
    const MAX_SIZE: usize = core::mem::size_of::<u8>();

    fn as_gatt(&self) -> &[u8] {
        self.value.as_gatt()
    }
}

impl FromGatt for UpdateStorageData {
    fn from_gatt(data: &[u8]) -> Result<Self, FromGattError> {
        let value = u8::from_gatt(data)?;
        Ok(Self { value })
    }
}
