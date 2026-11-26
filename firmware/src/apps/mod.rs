use crate::app_framework::prelude::*;
use crate::define_apps;

use patina_hal::display::Display;

define_apps! {
    Accelerometer => accelerometer::AccelerometerApp,
    Alarm => alarm::AlarmApp,
    AlarmRing => alarm_ring::AlarmRing,
    AppMenu => app_menu::AppMenuApp,
    Buoyant => buoyant::BuoyantApp,
    Clock => clock::ClockApp,
    HelloWorld => hello_world::HelloWorldApp,
    Notification => notification::NotificationApp,
    Settings => settings::SettingsApp,
    Stopwatch => stopwatch::StopwatchApp,
}
