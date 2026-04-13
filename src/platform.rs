use embedded_graphics::primitives::Rectangle;

use crate::{TouchEvent, UiCanvas};

pub trait DisplayPort {
    type Canvas: UiCanvas;
    type Error;

    fn bounds(&self) -> Rectangle;

    fn draw_frame<F>(&mut self, draw: F) -> Result<(), Self::Error>
    where
        F: FnOnce(&mut Self::Canvas);

    fn draw_dirty<F>(&mut self, dirty: Rectangle, draw: F) -> Result<(), Self::Error>
    where
        F: FnOnce(&mut Self::Canvas),
    {
        let _ = dirty;
        self.draw_frame(draw)
    }
}

pub trait TouchPort {
    type Error;

    fn poll_touch(&mut self, now_ms: u32) -> Result<Option<TouchEvent>, Self::Error>;
}

pub trait FrameClock {
    fn now_ms(&self) -> u32;
}
