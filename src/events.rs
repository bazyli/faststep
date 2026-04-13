use embedded_graphics::{prelude::Point, primitives::Rectangle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    Start,
    Move,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchEvent {
    pub point: Point,
    pub phase: TouchPhase,
    pub timestamp_ms: u32,
}

impl TouchEvent {
    pub const fn new(point: Point, phase: TouchPhase, timestamp_ms: u32) -> Self {
        Self {
            point,
            phase,
            timestamp_ms,
        }
    }

    pub fn is_release(self) -> bool {
        matches!(self.phase, TouchPhase::End)
    }

    pub fn is_active(self) -> bool {
        matches!(self.phase, TouchPhase::Start | TouchPhase::Move)
    }

    pub fn within(self, frame: Rectangle) -> bool {
        let left = frame.top_left.x;
        let top = frame.top_left.y;
        let right = left + frame.size.width as i32;
        let bottom = top + frame.size.height as i32;

        self.point.x >= left && self.point.x < right && self.point.y >= top && self.point.y < bottom
    }
}
