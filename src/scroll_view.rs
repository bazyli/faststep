use embedded_graphics::{
    Drawable,
    draw_target::DrawTarget,
    pixelcolor::Rgb565,
    prelude::{Primitive, RgbColor, Size},
    primitives::{PrimitiveStyle, Rectangle, RoundedRectangle},
};

use crate::{FsTheme, ScrollViewState, TouchEvent};

const SCROLLBAR_REVEAL_ALPHA: u8 = 210;
const SCROLLBAR_FADE_HOLD_MS: u32 = 420;
const SCROLLBAR_FADE_PER_MS: u16 = 2;
const SCROLLBAR_WIDTH: u32 = 6;
const SCROLLBAR_DIRTY_WIDTH: u32 = 14;
const SCROLLBAR_MARGIN_X: u32 = 4;
const SCROLLBAR_MARGIN_Y: u32 = 8;
const SCROLLBAR_MIN_HEIGHT: u32 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollBar {
    pub frame: Rectangle,
    pub alpha: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollView {
    state: ScrollViewState,
    shows_vertical_scroll_indicator: bool,
    indicator_alpha: u8,
    indicator_hold_ms: u32,
}

impl ScrollView {
    pub const fn new() -> Self {
        Self {
            state: ScrollViewState::new(),
            shows_vertical_scroll_indicator: true,
            indicator_alpha: 0,
            indicator_hold_ms: 0,
        }
    }

    pub const fn state(&self) -> &ScrollViewState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut ScrollViewState {
        &mut self.state
    }

    pub const fn shows_vertical_scroll_indicator(&self) -> bool {
        self.shows_vertical_scroll_indicator
    }

    pub fn set_shows_vertical_scroll_indicator(&mut self, shows: bool) {
        self.shows_vertical_scroll_indicator = shows;
        if !shows {
            self.indicator_alpha = 0;
            self.indicator_hold_ms = 0;
        }
    }

    pub const fn is_dragging(&self) -> bool {
        self.state.is_dragging()
    }

    pub const fn is_scrolling(&self) -> bool {
        self.state.is_scrolling()
    }

    pub fn content_offset_y(&self) -> i32 {
        self.state.content_offset_y()
    }

    pub fn begin_drag(&mut self, touch: TouchEvent) {
        self.state.begin_drag(touch);
    }

    pub fn drag(&mut self, touch: TouchEvent, content_height: u32, viewport_height: u32) -> bool {
        let changed = self.state.drag(touch, content_height, viewport_height);
        if changed || self.state.is_scrolling() {
            self.reveal_indicator();
        }
        changed
    }

    pub fn end_drag(
        &mut self,
        touch: TouchEvent,
        content_height: u32,
        viewport_height: u32,
    ) -> bool {
        let changed = self.state.end_drag(touch, content_height, viewport_height);
        if changed || self.state.is_animating(content_height, viewport_height) {
            self.reveal_indicator();
        }
        changed
    }

    pub fn tick(&mut self, dt_ms: u32, content_height: u32, viewport_height: u32) -> bool {
        let scrolled = self.state.tick(dt_ms, content_height, viewport_height);
        if !self.shows_vertical_scroll_indicator || content_height <= viewport_height {
            let indicator_changed = self.indicator_alpha != 0;
            self.indicator_alpha = 0;
            self.indicator_hold_ms = 0;
            return scrolled || indicator_changed;
        }

        let was_alpha = self.indicator_alpha;
        if self.state.is_scrolling() || self.state.is_animating(content_height, viewport_height) {
            self.reveal_indicator();
        } else if self.indicator_hold_ms > 0 {
            self.indicator_hold_ms = self.indicator_hold_ms.saturating_sub(dt_ms);
        } else if self.indicator_alpha > 0 {
            self.indicator_alpha = self.indicator_alpha.saturating_sub(
                (dt_ms.saturating_mul(u32::from(SCROLLBAR_FADE_PER_MS))).min(255) as u8,
            );
        }
        scrolled || was_alpha != self.indicator_alpha
    }

    pub fn scroll_bar(&self, viewport: Rectangle, content_height: u32) -> Option<ScrollBar> {
        if !self.shows_vertical_scroll_indicator
            || self.indicator_alpha == 0
            || content_height <= viewport.size.height
        {
            return None;
        }

        let track = self.scrollbar_track(viewport);
        if track.size.width == 0 || track.size.height == 0 {
            return None;
        }

        let max_position = content_height.saturating_sub(viewport.size.height) as f32;
        let content_offset = self.state.content_offset().clamp(0.0, max_position);
        let track_height = track.size.height;
        let thumb_height = (((viewport.size.height as u64 * track_height as u64)
            / content_height.max(1) as u64) as u32)
            .max(SCROLLBAR_MIN_HEIGHT)
            .min(track_height);
        let travel = track_height.saturating_sub(thumb_height);
        let thumb_y = if max_position <= 0.0 || travel == 0 {
            track.top_left.y
        } else {
            track.top_left.y + (((content_offset / max_position) * travel as f32) + 0.5) as i32
        };
        Some(ScrollBar {
            frame: Rectangle::new(
                embedded_graphics::prelude::Point::new(track.top_left.x, thumb_y),
                Size::new(track.size.width, thumb_height),
            ),
            alpha: self.indicator_alpha,
        })
    }

    pub fn scroll_bar_dirty(&self, viewport: Rectangle, content_height: u32) -> Option<Rectangle> {
        if !self.shows_vertical_scroll_indicator || content_height <= viewport.size.height {
            return None;
        }
        Some(self.scrollbar_dirty_rect(viewport))
    }

    pub fn motion_content_rect(&self, viewport: Rectangle, content_height: u32) -> Rectangle {
        if !self.shows_vertical_scroll_indicator || content_height <= viewport.size.height {
            return viewport;
        }

        let reserved = self
            .scrollbar_dirty_rect(viewport)
            .size
            .width
            .min(viewport.size.width);
        Rectangle::new(
            viewport.top_left,
            Size::new(
                viewport.size.width.saturating_sub(reserved),
                viewport.size.height,
            ),
        )
    }

    pub fn draw_scroll_bar<D>(
        &self,
        display: &mut D,
        viewport: Rectangle,
        content_height: u32,
        theme: &FsTheme,
    ) where
        D: DrawTarget<Color = Rgb565>,
    {
        let Some(indicator) = self.scroll_bar(viewport, content_height) else {
            return;
        };

        let color = blend(theme.surface_alt, theme.text_primary, indicator.alpha);
        RoundedRectangle::with_equal_corners(indicator.frame, Size::new(3, 3))
            .into_styled(PrimitiveStyle::with_fill(color))
            .draw(display)
            .ok();
    }

    fn reveal_indicator(&mut self) {
        self.indicator_alpha = SCROLLBAR_REVEAL_ALPHA;
        self.indicator_hold_ms = SCROLLBAR_FADE_HOLD_MS;
    }

    fn scrollbar_track(&self, viewport: Rectangle) -> Rectangle {
        let width = SCROLLBAR_WIDTH.min(viewport.size.width);
        let height = viewport
            .size
            .height
            .saturating_sub(SCROLLBAR_MARGIN_Y.saturating_mul(2));
        let x = viewport.top_left.x + viewport.size.width as i32
            - SCROLLBAR_MARGIN_X as i32
            - width as i32;
        let y = viewport.top_left.y + SCROLLBAR_MARGIN_Y as i32;
        Rectangle::new(
            embedded_graphics::prelude::Point::new(x, y),
            Size::new(width, height),
        )
    }

    fn scrollbar_dirty_rect(&self, viewport: Rectangle) -> Rectangle {
        let width = SCROLLBAR_DIRTY_WIDTH.min(viewport.size.width);
        let x = viewport.top_left.x + viewport.size.width as i32 - width as i32;
        Rectangle::new(
            embedded_graphics::prelude::Point::new(x, viewport.top_left.y),
            Size::new(width, viewport.size.height),
        )
    }
}

fn blend(base: Rgb565, tint: Rgb565, alpha: u8) -> Rgb565 {
    Rgb565::new(
        mix_channel(base.r(), tint.r(), alpha),
        mix_channel(base.g(), tint.g(), alpha),
        mix_channel(base.b(), tint.b(), alpha),
    )
}

fn mix_channel(base: u8, tint: u8, alpha: u8) -> u8 {
    let alpha = u32::from(alpha);
    let base = u32::from(base);
    let tint = u32::from(tint);
    (((base * (255 - alpha)) + (tint * alpha) + 127) / 255) as u8
}
