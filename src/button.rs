use embedded_graphics::{
    mono_font::{
        MonoTextStyleBuilder,
        ascii::{FONT_7X14, FONT_9X18_BOLD},
    },
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle, RoundedRectangle},
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};

use crate::{ButtonTouchResponse, FsTheme, I18n, Localized, TouchEvent, TouchPhase};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Destructive,
    Ghost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonSpec<'a, K> {
    pub key: K,
    pub icon: Option<&'a str>,
    pub label: Localized<'a>,
    pub kind: ButtonKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button<'a, K> {
    pub frame: Rectangle,
    pub spec: ButtonSpec<'a, K>,
    touch_active: bool,
    highlighted: bool,
}

impl<'a, K: Copy> Button<'a, K> {
    pub const fn new(frame: Rectangle, spec: ButtonSpec<'a, K>) -> Self {
        Self {
            frame,
            spec,
            touch_active: false,
            highlighted: false,
        }
    }

    pub fn set_frame(&mut self, frame: Rectangle) {
        self.frame = frame;
    }

    pub fn clear_touch_state(&mut self) {
        self.touch_active = false;
        self.highlighted = false;
    }

    pub const fn is_highlighted(&self) -> bool {
        self.highlighted
    }

    pub fn draw<D>(&self, display: &mut D, theme: &FsTheme, i18n: &I18n<'a>)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        self.draw_state(display, theme, i18n, self.is_highlighted());
    }

    pub fn handle_touch(&mut self, touch: TouchEvent) -> ButtonTouchResponse<K> {
        match touch.phase {
            TouchPhase::Start => {
                let was_highlighted = self.highlighted;
                if touch.within(self.frame) {
                    self.touch_active = true;
                    self.highlighted = true;
                    ButtonTouchResponse {
                        action: None,
                        captured: true,
                        redraw: !was_highlighted,
                    }
                } else {
                    self.clear_touch_state();
                    ButtonTouchResponse {
                        action: None,
                        captured: false,
                        redraw: was_highlighted,
                    }
                }
            }
            TouchPhase::Move => {
                if !self.touch_active {
                    return ButtonTouchResponse {
                        action: None,
                        captured: false,
                        redraw: false,
                    };
                }
                let highlighted = touch.within(self.frame);
                let redraw = highlighted != self.highlighted;
                self.highlighted = highlighted;
                ButtonTouchResponse {
                    action: None,
                    captured: true,
                    redraw,
                }
            }
            TouchPhase::End => {
                if !self.touch_active {
                    return ButtonTouchResponse {
                        action: None,
                        captured: false,
                        redraw: false,
                    };
                }
                let action =
                    (self.highlighted && touch.within(self.frame)).then_some(self.spec.key);
                let redraw = self.highlighted;
                self.clear_touch_state();
                ButtonTouchResponse {
                    action,
                    captured: true,
                    redraw,
                }
            }
            TouchPhase::Cancel => {
                if !self.touch_active {
                    return ButtonTouchResponse {
                        action: None,
                        captured: false,
                        redraw: false,
                    };
                }
                let redraw = self.highlighted;
                self.clear_touch_state();
                ButtonTouchResponse {
                    action: None,
                    captured: true,
                    redraw,
                }
            }
        }
    }

    pub fn draw_state<D>(
        &self,
        display: &mut D,
        theme: &FsTheme,
        i18n: &I18n<'a>,
        highlighted: bool,
    ) where
        D: DrawTarget<Color = Rgb565>,
    {
        let style = PrimitiveStyleBuilder::new()
            .fill_color(background(self.spec.kind, theme, highlighted))
            .stroke_color(border(self.spec.kind, theme, highlighted))
            .stroke_width(if highlighted { 3 } else { 2 })
            .build();
        RoundedRectangle::with_equal_corners(self.frame, Size::new(18, 18))
            .into_styled(style)
            .draw(display)
            .ok();

        let label_style = MonoTextStyleBuilder::new()
            .font(&FONT_7X14)
            .text_color(foreground(self.spec.kind, theme, highlighted))
            .build();
        let icon_style = MonoTextStyleBuilder::new()
            .font(&FONT_9X18_BOLD)
            .text_color(foreground(self.spec.kind, theme, highlighted))
            .build();
        let text_style = TextStyleBuilder::new()
            .alignment(Alignment::Center)
            .baseline(Baseline::Middle)
            .build();

        let mut label_center = self.frame.center();
        if let Some(icon) = self.spec.icon {
            Text::with_text_style(
                icon,
                self.frame.center() + Point::new(0, -10),
                icon_style,
                text_style,
            )
            .draw(display)
            .ok();
            label_center += Point::new(0, 14);
        }

        Text::with_text_style(
            i18n.text(self.spec.label),
            label_center,
            label_style,
            text_style,
        )
        .draw(display)
        .ok();
    }
}

fn background(kind: ButtonKind, theme: &FsTheme, highlighted: bool) -> Rgb565 {
    let base = match kind {
        ButtonKind::Primary => theme.accent,
        ButtonKind::Secondary => theme.surface_alt,
        ButtonKind::Destructive => theme.danger,
        ButtonKind::Ghost => theme.surface,
    };
    if highlighted {
        match kind {
            ButtonKind::Ghost => lighten(theme.surface_alt, 280),
            _ => lighten(base, 180),
        }
    } else {
        base
    }
}

fn border(kind: ButtonKind, theme: &FsTheme, highlighted: bool) -> Rgb565 {
    let base = match kind {
        ButtonKind::Ghost => theme.surface_alt,
        _ => background(kind, theme, false),
    };
    if highlighted {
        match kind {
            ButtonKind::Ghost => lighten(theme.accent, 120),
            _ => lighten(base, 260),
        }
    } else {
        base
    }
}

fn foreground(kind: ButtonKind, theme: &FsTheme, highlighted: bool) -> Rgb565 {
    match kind {
        ButtonKind::Ghost if highlighted => lighten(theme.text_primary, 120),
        ButtonKind::Ghost => theme.text_primary,
        ButtonKind::Primary => theme.text_on_accent,
        ButtonKind::Secondary => theme.text_primary,
        ButtonKind::Destructive => theme.text_on_danger,
    }
}

fn lighten(color: Rgb565, permille: u16) -> Rgb565 {
    Rgb565::new(
        lift(color.r(), 31, permille),
        lift(color.g(), 63, permille),
        lift(color.b(), 31, permille),
    )
}

fn lift(value: u8, max: u8, permille: u16) -> u8 {
    let value = u32::from(value);
    let max = u32::from(max);
    let permille = u32::from(permille.min(1000));
    (value + (((max - value) * permille) / 1000)) as u8
}
