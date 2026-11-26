use heapless::Vec;
use trouble_host::prelude::*;

#[gatt_service(uuid = service::ALERT_NOTIFICATION)]
pub struct NotificationService {
    #[characteristic(uuid = characteristic::NEW_ALERT, write)]
    pub alert: Vec<u8, 303>,
}
