use embedded_graphics::{draw_target::DrawTarget, pixelcolor::Rgb565, primitives::Rectangle};

pub trait UiCanvas: DrawTarget<Color = Rgb565> {
    fn dim_rect(&mut self, area: Rectangle, alpha: u8);
}
