use heapless::Vec;

use embedded_graphics::primitives::Rectangle;

use crate::{FsTheme, I18n, Localized, TouchEvent, UiCanvas};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewKind {
    Custom,
    Image,
    Text,
    Scroll,
    Stack,
    Tab,
    Split,
    AlertHost,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewProperties<'a> {
    pub title: Option<Localized<'a>>,
    pub alpha: u8,
    pub hidden: bool,
    pub clips_to_bounds: bool,
    pub user_interaction_enabled: bool,
}

impl Default for ViewProperties<'_> {
    fn default() -> Self {
        Self {
            title: None,
            alpha: 255,
            hidden: false,
            clips_to_bounds: false,
            user_interaction_enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildView<'a, ViewId> {
    pub id: ViewId,
    pub kind: ViewKind,
    pub frame: Rectangle,
    pub properties: ViewProperties<'a>,
}

impl<'a, ViewId> ChildView<'a, ViewId> {
    pub const fn new(id: ViewId, frame: Rectangle) -> Self {
        Self {
            id,
            kind: ViewKind::Custom,
            frame,
            properties: ViewProperties {
                title: None,
                alpha: 255,
                hidden: false,
                clips_to_bounds: false,
                user_interaction_enabled: true,
            },
        }
    }

    pub const fn with_kind(mut self, kind: ViewKind) -> Self {
        self.kind = kind;
        self
    }

    pub const fn with_title(mut self, title: Localized<'a>) -> Self {
        self.properties.title = Some(title);
        self
    }

    pub const fn with_alpha(mut self, alpha: u8) -> Self {
        self.properties.alpha = alpha;
        self
    }

    pub const fn with_hidden(mut self, hidden: bool) -> Self {
        self.properties.hidden = hidden;
        self
    }

    pub const fn with_clipping(mut self, clips_to_bounds: bool) -> Self {
        self.properties.clips_to_bounds = clips_to_bounds;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewRegistration<'a, ViewId, const N: usize> {
    frame: Rectangle,
    properties: ViewProperties<'a>,
    children: Vec<ChildView<'a, ViewId>, N>,
}

impl<'a, ViewId, const N: usize> ViewRegistration<'a, ViewId, N> {
    pub fn new(frame: Rectangle) -> Self {
        Self {
            frame,
            properties: ViewProperties::default(),
            children: Vec::new(),
        }
    }

    pub const fn frame(&self) -> Rectangle {
        self.frame
    }

    pub fn set_frame(&mut self, frame: Rectangle) {
        self.frame = frame;
    }

    pub const fn properties(&self) -> &ViewProperties<'a> {
        &self.properties
    }

    pub fn set_title(&mut self, title: Localized<'a>) {
        self.properties.title = Some(title);
    }

    pub fn set_alpha(&mut self, alpha: u8) {
        self.properties.alpha = alpha;
    }

    pub fn set_hidden(&mut self, hidden: bool) {
        self.properties.hidden = hidden;
    }

    pub fn set_clips_to_bounds(&mut self, clips_to_bounds: bool) {
        self.properties.clips_to_bounds = clips_to_bounds;
    }

    pub fn set_user_interaction_enabled(&mut self, enabled: bool) {
        self.properties.user_interaction_enabled = enabled;
    }

    pub fn clear_children(&mut self) {
        self.children.clear();
    }

    pub fn add_child(&mut self, child: ChildView<'a, ViewId>) -> Result<(), ChildView<'a, ViewId>> {
        self.children.push(child)
    }

    pub fn children(&self) -> &[ChildView<'a, ViewId>] {
        self.children.as_slice()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewRedraw {
    None,
    Dirty(Rectangle),
    Full,
}

impl ViewRedraw {
    pub fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::Full, _) | (_, Self::Full) => Self::Full,
            (Self::Dirty(left), Self::Dirty(right)) => Self::Dirty(union_rect(left, right)),
            (Self::Dirty(area), Self::None) | (Self::None, Self::Dirty(area)) => Self::Dirty(area),
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewEvent<Message> {
    pub redraw: ViewRedraw,
    pub captured: bool,
    pub message: Option<Message>,
}

impl<Message> ViewEvent<Message> {
    pub const fn none() -> Self {
        Self {
            redraw: ViewRedraw::None,
            captured: false,
            message: None,
        }
    }

    pub const fn redraw(redraw: ViewRedraw) -> Self {
        Self {
            redraw,
            captured: false,
            message: None,
        }
    }

    pub const fn captured(mut self, captured: bool) -> Self {
        self.captured = captured;
        self
    }

    pub fn message(mut self, message: Message) -> Self {
        self.message = Some(message);
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ViewEnvironment<'env, 'text> {
    pub theme: &'env FsTheme,
    pub i18n: &'env I18n<'text>,
}

pub trait UiView<'text, ViewId, Message, const N: usize> {
    fn configure(&mut self, registration: &mut ViewRegistration<'text, ViewId, N>);

    fn update(
        &mut self,
        _dt_ms: u32,
        _registration: &ViewRegistration<'text, ViewId, N>,
        _env: &ViewEnvironment<'_, 'text>,
    ) -> ViewEvent<Message> {
        ViewEvent::none()
    }

    fn handle_touch(
        &mut self,
        touch: TouchEvent,
        registration: &ViewRegistration<'text, ViewId, N>,
        env: &ViewEnvironment<'_, 'text>,
    ) -> ViewEvent<Message>;

    fn draw<D>(
        &self,
        display: &mut D,
        registration: &ViewRegistration<'text, ViewId, N>,
        env: &ViewEnvironment<'_, 'text>,
    ) where
        D: UiCanvas;
}

fn union_rect(left: Rectangle, right: Rectangle) -> Rectangle {
    let left_x = left.top_left.x.min(right.top_left.x);
    let top_y = left.top_left.y.min(right.top_left.y);
    let left_bottom = left.bottom_right().unwrap_or(left.top_left);
    let right_bottom = right.bottom_right().unwrap_or(right.top_left);
    let right_x = left_bottom.x.max(right_bottom.x);
    let bottom_y = left_bottom.y.max(right_bottom.y);
    Rectangle::with_corners(
        embedded_graphics::prelude::Point::new(left_x, top_y),
        embedded_graphics::prelude::Point::new(right_x, bottom_y),
    )
}
