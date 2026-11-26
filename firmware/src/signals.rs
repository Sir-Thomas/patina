use embassy_sync::{
    blocking_mutex::raw::ThreadModeRawMutex, channel::Channel, signal::Signal, watch::Watch,
};
use heapless::String;
use time::{PlainDateTime, Time};

use crate::app_framework::events::SystemEvent;

const TIME_WATCHERS: usize = 0;
pub static CURRENT_TIME: Watch<ThreadModeRawMutex, PlainDateTime, TIME_WATCHERS> = Watch::new();
pub static ADJUST_TIME: Signal<ThreadModeRawMutex, PlainDateTime> = Signal::new();
const ALARM_WATCHERS: usize = 1;
pub static SET_ALARM: Watch<ThreadModeRawMutex, (Time, bool), ALARM_WATCHERS> = Watch::new();

const BATTERY_WATCHERS: usize = 1;
pub static BATTERY: Watch<ThreadModeRawMutex, (u8, bool, u32), BATTERY_WATCHERS> = Watch::new();

const EVENT_QUEUE_SIZE: usize = 5;
pub static EVENT_QUEUE: Channel<ThreadModeRawMutex, SystemEvent, EVENT_QUEUE_SIZE> = Channel::new();

const NOTIFICATION_QUEUE_SIZE: usize = 5;
pub static NOTIFICATION_QUEUE: Channel<
    ThreadModeRawMutex,
    (String<100>, String<200>),
    NOTIFICATION_QUEUE_SIZE,
> = Channel::new();

pub static REFRESH_TIMEOUT: Signal<ThreadModeRawMutex, ()> = Signal::new();
pub static CHANGE_DISPLAY_STATE: Signal<ThreadModeRawMutex, bool> = Signal::new();

pub static FLIP_SCREEN: Signal<ThreadModeRawMutex, ()> = Signal::new();
