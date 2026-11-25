use heapless::String;
use trouble_host::prelude::*;

#[gatt_service(uuid = service::ALERT_NOTIFICATION)]
pub struct NotificationService {
    #[characteristic(uuid = characteristic::NEW_ALERT, write)]
    pub alert: String<100>,
}
