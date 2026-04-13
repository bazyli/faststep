use embedded_graphics::{
    draw_target::{DrawTarget, DrawTargetExt},
    pixelcolor::Rgb565,
    prelude::Point,
    primitives::Rectangle,
};

use crate::{
    ButtonTouchState, FsTheme, I18n, Layer, Localized, NavHeaderAction, StackNav, TouchEvent,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppRedraw {
    None,
    StackMotion,
    Interactive,
    Full,
}

impl AppRedraw {
    pub const fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::Full, _) | (_, Self::Full) => Self::Full,
            (Self::StackMotion, _) | (_, Self::StackMotion) => Self::StackMotion,
            (Self::Interactive, _) | (_, Self::Interactive) => Self::Interactive,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppNavigation<ViewId> {
    Push(ViewId),
    Pop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewResponse<ViewId> {
    pub redraw: AppRedraw,
    pub navigation: Option<AppNavigation<ViewId>>,
    pub captured: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppTouchResult {
    pub redraw: AppRedraw,
    pub captured: bool,
}

impl<ViewId> ViewResponse<ViewId> {
    pub const fn none() -> Self {
        Self {
            redraw: AppRedraw::None,
            navigation: None,
            captured: false,
        }
    }

    pub const fn redraw(redraw: AppRedraw) -> Self {
        Self {
            redraw,
            navigation: None,
            captured: false,
        }
    }

    pub fn push(view: ViewId) -> Self {
        Self {
            redraw: AppRedraw::None,
            navigation: Some(AppNavigation::Push(view)),
            captured: true,
        }
    }

    pub const fn pop() -> Self {
        Self {
            redraw: AppRedraw::None,
            navigation: Some(AppNavigation::Pop),
            captured: true,
        }
    }

    pub fn with_redraw(mut self, redraw: AppRedraw) -> Self {
        self.redraw = self.redraw.merge(redraw);
        self
    }

    pub const fn with_capture(mut self, captured: bool) -> Self {
        self.captured = captured;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackMotion {
    pub header: Rectangle,
    pub body: Rectangle,
    pub overlay: Rectangle,
}

pub trait ViewDelegate<'a, ViewId> {
    fn title(&self, view: ViewId) -> Localized<'a>;

    fn draw_view<D>(
        &self,
        view: ViewId,
        display: &mut D,
        frame: Rectangle,
        theme: &FsTheme,
        i18n: &I18n<'a>,
    ) where
        D: DrawTarget<Color = Rgb565>;

    fn draw_layer<D>(
        &self,
        view: ViewId,
        display: &mut D,
        frame: Rectangle,
        animated: bool,
        theme: &FsTheme,
        i18n: &I18n<'a>,
    ) where
        D: DrawTarget<Color = Rgb565>,
    {
        let _ = animated;
        self.draw_view(view, display, frame, theme, i18n);
    }

    fn handle_view_touch(
        &mut self,
        view: ViewId,
        touch: TouchEvent,
        frame: Rectangle,
        theme: &FsTheme,
        i18n: &I18n<'a>,
    ) -> ViewResponse<ViewId>;

    fn tick(
        &mut self,
        _view: ViewId,
        _dt_ms: u32,
        _frame: Rectangle,
        _theme: &FsTheme,
        _i18n: &I18n<'a>,
    ) -> ViewResponse<ViewId> {
        ViewResponse::none()
    }

    fn clear_touch_state(&mut self) {}
}

pub struct UiApp<'a, ViewId, Delegate, const STACK_DEPTH: usize> {
    theme: FsTheme,
    i18n: I18n<'a>,
    stack: StackNav<ViewId, STACK_DEPTH>,
    nav_touch: ButtonTouchState<NavHeaderAction>,
    delegate: Delegate,
}

impl<'a, ViewId, Delegate, const STACK_DEPTH: usize> UiApp<'a, ViewId, Delegate, STACK_DEPTH>
where
    ViewId: Copy,
    Delegate: ViewDelegate<'a, ViewId>,
{
    pub fn new(root: ViewId, delegate: Delegate, theme: FsTheme, i18n: I18n<'a>) -> Self {
        Self {
            theme,
            i18n,
            stack: StackNav::new(root),
            nav_touch: ButtonTouchState::new(),
            delegate,
        }
    }

    pub const fn delegate(&self) -> &Delegate {
        &self.delegate
    }

    pub fn delegate_mut(&mut self) -> &mut Delegate {
        &mut self.delegate
    }

    pub const fn theme(&self) -> &FsTheme {
        &self.theme
    }

    pub fn theme_mut(&mut self) -> &mut FsTheme {
        &mut self.theme
    }

    pub const fn i18n(&self) -> &I18n<'a> {
        &self.i18n
    }

    pub fn i18n_mut(&mut self) -> &mut I18n<'a> {
        &mut self.i18n
    }

    pub fn active_view(&self) -> ViewId {
        self.stack.top()
    }

    pub fn is_animating(&self) -> bool {
        self.stack.is_animating()
    }

    pub fn content_frame(&self, bounds: Rectangle) -> Rectangle {
        self.nav_view(bounds).body
    }

    pub fn active_view_dirty(&self, bounds: Rectangle) -> Rectangle {
        self.content_frame(bounds)
    }

    pub fn tick(&mut self, dt_ms: u32, bounds: Rectangle) -> AppRedraw {
        if self.stack.advance(dt_ms) {
            return AppRedraw::StackMotion;
        }
        let body = self.content_frame(bounds);
        let response = self
            .delegate
            .tick(self.stack.top(), dt_ms, body, &self.theme, &self.i18n);
        self.apply_response(response)
    }

    pub fn handle_touch(&mut self, touch: TouchEvent, bounds: Rectangle) -> AppRedraw {
        self.handle_touch_result(touch, bounds).redraw
    }

    pub fn handle_touch_result(&mut self, touch: TouchEvent, bounds: Rectangle) -> AppTouchResult {
        if self.is_animating() {
            return AppTouchResult {
                redraw: AppRedraw::None,
                captured: false,
            };
        }

        let nav = self.nav_view(bounds);
        let chrome = nav.handle_touch(&mut self.nav_touch, touch);
        if chrome.action == Some(NavHeaderAction::Back) {
            self.clear_touch_state();
            return AppTouchResult {
                redraw: self
                    .stack
                    .pop()
                    .map(|_| AppRedraw::StackMotion)
                    .unwrap_or(AppRedraw::None),
                captured: true,
            };
        }
        if chrome.captured {
            return AppTouchResult {
                redraw: if chrome.redraw {
                    AppRedraw::Interactive
                } else {
                    AppRedraw::None
                },
                captured: true,
            };
        }

        let response = self.delegate.handle_view_touch(
            self.stack.top(),
            touch,
            nav.body,
            &self.theme,
            &self.i18n,
        );
        AppTouchResult {
            redraw: self.apply_response(response),
            captured: response.captured || response.navigation.is_some(),
        }
    }

    pub fn draw<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let nav = self.nav_view(bounds);
        nav.draw_chrome(display, &self.theme, &self.i18n, &self.nav_touch);
        self.draw_layer(display, nav.layers.base);
        if let Some(overlay) = nav.layers.overlay {
            self.draw_layer(display, overlay);
        }
    }

    pub fn draw_interactive<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let nav = self.nav_view(bounds);
        nav.draw_chrome(display, &self.theme, &self.i18n, &self.nav_touch);
        self.delegate
            .draw_view(self.stack.top(), display, nav.body, &self.theme, &self.i18n);
    }

    pub fn draw_active_view<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        let nav = self.nav_view(bounds);
        self.delegate
            .draw_view(self.stack.top(), display, nav.body, &self.theme, &self.i18n);
    }

    pub fn stack_motion(&self, bounds: Rectangle) -> Option<StackMotion> {
        let nav = self.nav_view(bounds);
        nav.layers.overlay.map(|overlay| StackMotion {
            header: nav.header,
            body: nav.body,
            overlay: overlay.translated_frame(),
        })
    }

    pub fn draw_stack_motion_header<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        self.nav_view(bounds)
            .draw_chrome(display, &self.theme, &self.i18n, &self.nav_touch);
    }

    pub fn draw_stack_motion_base<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        self.draw_layer(display, self.nav_view(bounds).layers.base);
    }

    pub fn draw_stack_motion_overlay<D>(&self, display: &mut D, bounds: Rectangle)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        if let Some(overlay) = self.nav_view(bounds).layers.overlay {
            self.draw_layer(display, overlay);
        }
    }

    pub fn clear_touch_state(&mut self) {
        self.nav_touch.clear();
        self.delegate.clear_touch_state();
    }

    fn nav_view(&self, bounds: Rectangle) -> crate::NavView<'a, ViewId> {
        self.stack
            .nav_view(bounds, |view| self.delegate.title(view))
    }

    fn draw_layer<D>(&self, display: &mut D, layer: Layer<ViewId>)
    where
        D: DrawTarget<Color = Rgb565>,
    {
        if layer.offset == Point::zero() {
            self.delegate.draw_layer(
                layer.key,
                display,
                layer.frame,
                false,
                &self.theme,
                &self.i18n,
            );
            return;
        }

        let mut translated = display.translated(layer.offset);
        let mut clipped = translated.clipped(&layer.frame);
        self.delegate.draw_layer(
            layer.key,
            &mut clipped,
            layer.frame,
            true,
            &self.theme,
            &self.i18n,
        );
    }

    fn apply_response(&mut self, response: ViewResponse<ViewId>) -> AppRedraw {
        let mut redraw = response.redraw;
        match response.navigation {
            Some(AppNavigation::Push(view)) => {
                self.clear_touch_state();
                if self.stack.push(view).is_ok() {
                    redraw = redraw.merge(AppRedraw::StackMotion);
                }
            }
            Some(AppNavigation::Pop) => {
                self.clear_touch_state();
                if self.stack.pop().is_ok() {
                    redraw = redraw.merge(AppRedraw::StackMotion);
                }
            }
            None => {}
        }
        redraw
    }
}
