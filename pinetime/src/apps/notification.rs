use crate::{app_framework::prelude::*, signals::NOTIFICATION_QUEUE};

pub struct NotificationApp {
    title: String<100>,
    message: String<200>,
}

impl WatchApp for NotificationApp {
    fn new() -> Self {
        NotificationApp {
            title: String::new(),
            message: String::new(),
        }
    }

    async fn on_start(&mut self, _ctx: &mut AppContext) {
        let receiver = NOTIFICATION_QUEUE.receiver();
        (self.title, self.message) = receiver.receive().await;
    }

    async fn on_stop(&mut self, _ctx: &mut AppContext) {}

    async fn on_event(&mut self, event: SystemEvent, _ctx: &mut AppContext) -> EventResponse {
        match event {
            SystemEvent::Touch(touch_event) => {
                if touch_event.gesture == TouchGesture::SwipeLeft
                    || touch_event.gesture == TouchGesture::SwipeRight
                {
                    EventResponse::CloseApp
                } else {
                    EventResponse::Ignore
                }
            }
            _ => EventResponse::Ignore,
        }
    }

    async fn render<D: Display>(&mut self, _ctx: &mut AppContext, display: &mut D) {
        let mut captures = ();
        let screen = VStack::new((
            Text::new(&self.title, &FONT_10X20).foreground_color(Rgb565::GREEN),
            Rectangle
                .frame()
                .with_height(1)
                .padding(Edges::Vertical, 5)
                .foreground_color(Rgb565::GREEN),
            Text::new(&self.message, &FONT_10X20).foreground_color(Rgb565::WHITE),
        ))
        .with_alignment(HorizontalAlignment::Leading)
        .padding(Edges::All, 10);
        let view = screen.as_drawable(Size::new(240, 240), Rgb565::BLACK, &mut captures);
        display.draw_screen(&view).await;
    }
}
