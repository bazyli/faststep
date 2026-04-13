use embedded_graphics::{prelude::Point, primitives::Rectangle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer<K> {
    pub key: K,
    pub frame: Rectangle,
    pub offset: Point,
}

impl<K> Layer<K> {
    pub const fn new(key: K, frame: Rectangle, offset: Point) -> Self {
        Self { key, frame, offset }
    }

    pub fn translated_frame(&self) -> Rectangle {
        Rectangle::new(self.frame.top_left + self.offset, self.frame.size)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalLayer<M> {
    pub modal: M,
    pub panel: Rectangle,
    pub y_offset: i32,
    pub dim_alpha: u8,
}

impl<M> ModalLayer<M> {
    pub const fn new(modal: M, panel: Rectangle, y_offset: i32, dim_alpha: u8) -> Self {
        Self {
            modal,
            panel,
            y_offset,
            dim_alpha,
        }
    }

    pub fn translated_panel(&self) -> Rectangle {
        Rectangle::new(
            self.panel.top_left + Point::new(0, self.y_offset),
            self.panel.size,
        )
    }
}
