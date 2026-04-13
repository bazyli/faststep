use embedded_graphics::{
    Drawable,
    draw_target::{DrawTarget, DrawTargetExt},
    mono_font::{
        MonoFont, MonoTextStyleBuilder,
        ascii::{FONT_6X10, FONT_7X14, FONT_9X18_BOLD, FONT_10X20},
    },
    pixelcolor::Rgb565,
    prelude::{Point, Primitive, Size},
    primitives::{PrimitiveStyleBuilder, Rectangle, RoundedRectangle},
    text::{Baseline, Text, TextStyleBuilder},
};
use heapless::Vec;

use crate::EdgeInsets;

const MAX_LAYOUT_LINES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFont {
    Caption,
    Body,
    BodyStrong,
    Title,
}

impl TextFont {
    fn mono(self) -> &'static MonoFont<'static> {
        match self {
            Self::Caption => &FONT_6X10,
            Self::Body => &FONT_7X14,
            Self::BodyStrong => &FONT_9X18_BOLD,
            Self::Title => &FONT_10X20,
        }
    }

    fn advance(self) -> i32 {
        let font = self.mono();
        (font.character_size.width + font.character_spacing) as i32
    }

    fn line_height(self) -> i32 {
        self.mono().character_size.height as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRunStyle {
    pub font: TextFont,
    pub color: Rgb565,
}

impl TextRunStyle {
    pub const fn new(font: TextFont, color: Rgb565) -> Self {
        Self { font, color }
    }

    pub const fn caption(color: Rgb565) -> Self {
        Self::new(TextFont::Caption, color)
    }

    pub const fn body(color: Rgb565) -> Self {
        Self::new(TextFont::Body, color)
    }

    pub const fn body_strong(color: Rgb565) -> Self {
        Self::new(TextFont::BodyStrong, color)
    }

    pub const fn title(color: Rgb565) -> Self {
        Self::new(TextFont::Title, color)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSpan<'a> {
    pub text: &'a str,
    pub style: TextRunStyle,
}

impl<'a> TextSpan<'a> {
    pub const fn new(text: &'a str, style: TextRunStyle) -> Self {
        Self { text, style }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlignment {
    Leading,
    Center,
    Trailing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextVerticalAlignment {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextWrap {
    SingleLine,
    Multiline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextViewStyle {
    pub alignment: TextAlignment,
    pub vertical_alignment: TextVerticalAlignment,
    pub wrap: TextWrap,
    pub line_spacing: u32,
    pub insets: EdgeInsets,
    pub background: Option<Rgb565>,
    pub border: Option<Rgb565>,
    pub border_width: u32,
    pub corner_radius: u32,
}

impl TextViewStyle {
    pub const fn new() -> Self {
        Self {
            alignment: TextAlignment::Leading,
            vertical_alignment: TextVerticalAlignment::Top,
            wrap: TextWrap::SingleLine,
            line_spacing: 4,
            insets: EdgeInsets::all(0),
            background: None,
            border: None,
            border_width: 0,
            corner_radius: 0,
        }
    }

    pub fn with_alignment(mut self, alignment: TextAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    pub fn with_vertical_alignment(mut self, alignment: TextVerticalAlignment) -> Self {
        self.vertical_alignment = alignment;
        self
    }

    pub fn with_wrap(mut self, wrap: TextWrap) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn with_line_spacing(mut self, line_spacing: u32) -> Self {
        self.line_spacing = line_spacing;
        self
    }

    pub fn with_insets(mut self, insets: EdgeInsets) -> Self {
        self.insets = insets;
        self
    }

    pub fn with_background(mut self, background: Rgb565) -> Self {
        self.background = Some(background);
        self
    }

    pub fn with_border(mut self, border: Rgb565, border_width: u32) -> Self {
        self.border = Some(border);
        self.border_width = border_width;
        self
    }

    pub fn with_corner_radius(mut self, corner_radius: u32) -> Self {
        self.corner_radius = corner_radius;
        self
    }
}

impl Default for TextViewStyle {
    fn default() -> Self {
        Self::new()
    }
}

pub struct TextView<'a> {
    pub frame: Rectangle,
    pub text: &'a str,
    pub style: TextRunStyle,
    pub view_style: TextViewStyle,
}

impl<'a> TextView<'a> {
    pub const fn new(frame: Rectangle, text: &'a str, style: TextRunStyle) -> Self {
        Self {
            frame,
            text,
            style,
            view_style: TextViewStyle::new(),
        }
    }

    pub fn with_view_style(mut self, view_style: TextViewStyle) -> Self {
        self.view_style = view_style;
        self
    }

    pub fn draw<D>(&self, display: &mut D)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let spans = [TextSpan::new(self.text, self.style)];
        draw_text_view(display, self.frame, &spans, &self.view_style);
    }
}

pub struct RichTextView<'a> {
    pub frame: Rectangle,
    pub spans: &'a [TextSpan<'a>],
    pub view_style: TextViewStyle,
}

impl<'a> RichTextView<'a> {
    pub const fn new(frame: Rectangle, spans: &'a [TextSpan<'a>]) -> Self {
        Self {
            frame,
            spans,
            view_style: TextViewStyle::new(),
        }
    }

    pub fn with_view_style(mut self, view_style: TextViewStyle) -> Self {
        self.view_style = view_style;
        self
    }

    pub fn draw<D>(&self, display: &mut D)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        draw_text_view(display, self.frame, self.spans, &self.view_style);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Cursor {
    span: usize,
    byte: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FragmentKind {
    Word,
    Space,
    Newline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fragment {
    kind: FragmentKind,
    start: Cursor,
    end: Cursor,
    width: i32,
    height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LineLayout {
    start: Cursor,
    end: Cursor,
    width: i32,
    height: i32,
}

pub fn draw_text_view<D>(
    display: &mut D,
    frame: Rectangle,
    spans: &[TextSpan<'_>],
    view_style: &TextViewStyle,
) where
    D: DrawTarget<Color = Rgb565>,
{
    draw_shell(display, frame, view_style);
    let content = view_style.insets.inset_rect(frame);
    if content.size.width == 0 || content.size.height == 0 || spans.is_empty() {
        return;
    }

    let lines = layout_lines(spans, view_style, content.size.width as i32);
    if lines.is_empty() {
        return;
    }

    let spacing = view_style.line_spacing as i32;
    let total_height = lines
        .iter()
        .map(|line| line.height)
        .sum::<i32>()
        + spacing * (lines.len().saturating_sub(1) as i32);
    let available_height = content.size.height as i32;
    let offset_y = match view_style.vertical_alignment {
        TextVerticalAlignment::Top => 0,
        TextVerticalAlignment::Center => ((available_height - total_height).max(0)) / 2,
        TextVerticalAlignment::Bottom => (available_height - total_height).max(0),
    };

    let mut clipped = display.clipped(&content);
    let mut cursor_y = content.top_left.y + offset_y;
    for line in lines {
        let offset_x = match view_style.alignment {
            TextAlignment::Leading => 0,
            TextAlignment::Center => ((content.size.width as i32 - line.width).max(0)) / 2,
            TextAlignment::Trailing => (content.size.width as i32 - line.width).max(0),
        };
        draw_line(
            &mut clipped,
            spans,
            line,
            Point::new(content.top_left.x + offset_x, cursor_y),
        );
        cursor_y += line.height + spacing;
    }
}

fn draw_shell<D>(display: &mut D, frame: Rectangle, style: &TextViewStyle)
where
    D: DrawTarget<Color = Rgb565>,
{
    if style.background.is_none() && style.border.is_none() {
        return;
    }

    let mut primitive = PrimitiveStyleBuilder::new();
    if let Some(background) = style.background {
        primitive = primitive.fill_color(background);
    }
    if let Some(border) = style.border {
        primitive = primitive
            .stroke_color(border)
            .stroke_width(style.border_width.max(1));
    }

    RoundedRectangle::with_equal_corners(
        frame,
        Size::new(style.corner_radius, style.corner_radius),
    )
    .into_styled(primitive.build())
    .draw(display)
    .ok();
}

fn layout_lines(
    spans: &[TextSpan<'_>],
    view_style: &TextViewStyle,
    max_width: i32,
) -> Vec<LineLayout, MAX_LAYOUT_LINES> {
    let mut lines = Vec::new();
    let mut cursor = Cursor::default();
    let mut line_start = cursor;
    let mut line_end = cursor;
    let mut line_width = 0;
    let mut line_height = 0;
    let mut saw_content = false;
    let mut pending_space = None;

    while let Some(fragment) = next_fragment(spans, cursor) {
        cursor = fragment.end;
        match fragment.kind {
            FragmentKind::Newline => {
                push_line(&mut lines, line_start, line_end, line_width, line_height.max(fragment.height));
                line_start = cursor;
                line_end = cursor;
                line_width = 0;
                line_height = 0;
                saw_content = false;
                pending_space = None;
            }
            FragmentKind::Space => {
                if !saw_content {
                    line_start = fragment.end;
                } else if matches!(view_style.wrap, TextWrap::SingleLine) {
                    line_width += fragment.width;
                    line_height = line_height.max(fragment.height);
                    line_end = fragment.end;
                } else {
                    pending_space = Some(fragment);
                }
            }
            FragmentKind::Word => {
                let pending_width = pending_space.map(|space| space.width).unwrap_or(0);
                let next_width = line_width + pending_width + fragment.width;
                if matches!(view_style.wrap, TextWrap::Multiline)
                    && saw_content
                    && max_width > 0
                    && next_width > max_width
                {
                    push_line(&mut lines, line_start, line_end, line_width, line_height);
                    line_start = fragment.start;
                    line_end = fragment.end;
                    line_width = fragment.width;
                    line_height = fragment.height;
                    saw_content = true;
                    pending_space = None;
                    continue;
                }

                if let Some(space) = pending_space.take() {
                    line_width += space.width;
                    line_height = line_height.max(space.height);
                }
                if !saw_content {
                    line_start = fragment.start;
                }
                line_width += fragment.width;
                line_height = line_height.max(fragment.height);
                line_end = fragment.end;
                saw_content = true;

                if matches!(view_style.wrap, TextWrap::SingleLine) && max_width > 0 && line_width >= max_width {
                    break;
                }
            }
        }
    }

    if saw_content || (lines.is_empty() && line_start != cursor) {
        push_line(&mut lines, line_start, line_end, line_width, line_height.max(1));
    }
    lines
}

fn push_line(
    lines: &mut Vec<LineLayout, MAX_LAYOUT_LINES>,
    start: Cursor,
    end: Cursor,
    width: i32,
    height: i32,
) {
    let _ = lines.push(LineLayout {
        start,
        end,
        width: width.max(0),
        height: height.max(1),
    });
}

fn next_fragment(spans: &[TextSpan<'_>], start: Cursor) -> Option<Fragment> {
    let (first, style, mut end) = next_char(spans, start)?;
    if first == '\n' {
        return Some(Fragment {
            kind: FragmentKind::Newline,
            start,
            end,
            width: 0,
            height: style.font.line_height(),
        });
    }

    let whitespace = first.is_whitespace();
    let mut width = style.font.advance();
    let mut height = style.font.line_height();
    while let Some((ch, next_style, next)) = next_char(spans, end) {
        if ch == '\n' || ch.is_whitespace() != whitespace {
            break;
        }
        width += next_style.font.advance();
        height = height.max(next_style.font.line_height());
        end = next;
    }

    Some(Fragment {
        kind: if whitespace {
            FragmentKind::Space
        } else {
            FragmentKind::Word
        },
        start,
        end,
        width,
        height,
    })
}

fn draw_line<D>(display: &mut D, spans: &[TextSpan<'_>], line: LineLayout, origin: Point)
where
    D: DrawTarget<Color = Rgb565>,
{
    let text_style = TextStyleBuilder::new().baseline(Baseline::Top).build();
    let mut cursor = line.start;
    let mut pen = origin;

    while cursor != line.end {
        let span = &spans[cursor.span];
        let end = if cursor.span == line.end.span {
            line.end.byte
        } else {
            span.text.len()
        };
        if end > cursor.byte {
            let text = &span.text[cursor.byte..end];
            let style = MonoTextStyleBuilder::new()
                .font(span.style.font.mono())
                .text_color(span.style.color)
                .build();
            Text::with_text_style(text, pen, style, text_style)
                .draw(display)
                .ok();
            pen.x += text.chars().count() as i32 * span.style.font.advance();
        }
        if cursor.span == line.end.span {
            break;
        }
        cursor = Cursor {
            span: cursor.span + 1,
            byte: 0,
        };
    }
}

fn next_char(spans: &[TextSpan<'_>], mut cursor: Cursor) -> Option<(char, TextRunStyle, Cursor)> {
    while cursor.span < spans.len() {
        let span = &spans[cursor.span];
        if cursor.byte >= span.text.len() {
            cursor.span += 1;
            cursor.byte = 0;
            continue;
        }
        let text = &span.text[cursor.byte..];
        let ch = text.chars().next()?;
        let next = Cursor {
            span: cursor.span,
            byte: cursor.byte + ch.len_utf8(),
        };
        return Some((ch, span.style, next));
    }
    None
}
