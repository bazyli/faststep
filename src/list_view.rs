use embedded_graphics::{
    draw_target::{DrawTarget, DrawTargetExt},
    pixelcolor::Rgb565,
    prelude::{Point, Size},
    primitives::Rectangle,
};

use crate::{
    ScrollBar, ScrollView, ScrollViewState, TouchEvent, TouchPhase, ViewEnvironment, ViewEvent,
    ViewRedraw,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListItem<ItemId> {
    pub id: ItemId,
    pub index: usize,
    pub frame: Rectangle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListSelection<ItemId> {
    pub id: ItemId,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ListRowState {
    pub selected: bool,
    pub highlighted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListRow<ItemId> {
    pub item: ListItem<ItemId>,
    pub state: ListRowState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListActivity {
    None,
    Interactive,
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListEvent<Message> {
    pub redraw: ViewRedraw,
    pub captured: bool,
    pub message: Option<Message>,
    pub activity: ListActivity,
}

impl<Message> ListEvent<Message> {
    pub const fn none() -> Self {
        Self {
            redraw: ViewRedraw::None,
            captured: false,
            message: None,
            activity: ListActivity::None,
        }
    }

    pub fn into_view_event(self) -> ViewEvent<Message> {
        ViewEvent {
            redraw: self.redraw,
            captured: self.captured,
            message: self.message,
        }
    }
}

pub trait ListDataSource {
    type ItemId: Copy + Eq;

    fn item_count(&self) -> usize;

    fn item_id(&self, index: usize) -> Self::ItemId;

    fn item_height(&self, index: usize) -> u32;
}

pub trait ListDelegate<'text, ItemId> {
    type Message: Copy;

    fn draw_row<D>(&self, display: &mut D, row: ListRow<ItemId>, env: &ViewEnvironment<'_, 'text>)
    where
        D: DrawTarget<Color = Rgb565>;

    fn did_highlight_item(
        &mut self,
        _selection: ListSelection<ItemId>,
        _highlighted: bool,
    ) -> Option<Self::Message> {
        None
    }

    fn did_select_item(&mut self, _selection: ListSelection<ItemId>) -> Option<Self::Message> {
        None
    }
}

pub struct ListView<DataSource, Delegate> {
    scroll_view: ScrollView,
    data_source: DataSource,
    delegate: Delegate,
    touch_started_inside: bool,
    tap_candidate: bool,
    highlighted_index: Option<usize>,
    selected_index: Option<usize>,
    allows_selection: bool,
}

impl<DataSource, Delegate> ListView<DataSource, Delegate> {
    pub fn new(data_source: DataSource, delegate: Delegate) -> Self {
        Self {
            scroll_view: ScrollView::new(),
            data_source,
            delegate,
            touch_started_inside: false,
            tap_candidate: false,
            highlighted_index: None,
            selected_index: None,
            allows_selection: true,
        }
    }

    pub const fn scroll_view(&self) -> &ScrollView {
        &self.scroll_view
    }

    pub fn scroll_view_mut(&mut self) -> &mut ScrollView {
        &mut self.scroll_view
    }

    pub const fn state(&self) -> &ScrollViewState {
        self.scroll_view.state()
    }

    pub fn state_mut(&mut self) -> &mut ScrollViewState {
        self.scroll_view.state_mut()
    }

    pub const fn data_source(&self) -> &DataSource {
        &self.data_source
    }

    pub fn data_source_mut(&mut self) -> &mut DataSource {
        &mut self.data_source
    }

    pub const fn delegate(&self) -> &Delegate {
        &self.delegate
    }

    pub fn delegate_mut(&mut self) -> &mut Delegate {
        &mut self.delegate
    }

    pub const fn allows_selection(&self) -> bool {
        self.allows_selection
    }

    pub fn set_allows_selection(&mut self, allows_selection: bool) {
        self.allows_selection = allows_selection;
        if !allows_selection {
            self.selected_index = None;
        }
    }
}

impl<DataSource, Delegate> ListView<DataSource, Delegate>
where
    DataSource: ListDataSource,
{
    pub fn content_offset_y(&self) -> i32 {
        self.scroll_view.content_offset_y()
    }

    pub fn content_height(&self) -> u32 {
        (0..self.data_source.item_count())
            .map(|index| self.data_source.item_height(index))
            .sum()
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected_index
            .filter(|index| *index < self.data_source.item_count())
    }

    pub fn selected_item(&self) -> Option<ListSelection<DataSource::ItemId>> {
        self.selection_for_index(self.selected_index()?)
    }

    pub fn highlighted_item(&self) -> Option<ListSelection<DataSource::ItemId>> {
        self.selection_for_index(self.highlighted_index?)
    }

    pub fn set_selected_index(&mut self, index: Option<usize>) -> bool {
        let normalized = index.filter(|index| *index < self.data_source.item_count());
        if self.selected_index == normalized {
            return false;
        }
        self.selected_index = normalized;
        true
    }

    pub fn clear_selection(&mut self) -> bool {
        self.set_selected_index(None)
    }

    pub fn shows_vertical_scroll_indicator(&self) -> bool {
        self.scroll_view.shows_vertical_scroll_indicator()
    }

    pub fn set_shows_vertical_scroll_indicator(&mut self, shows: bool) {
        self.scroll_view.set_shows_vertical_scroll_indicator(shows);
    }

    pub fn scroll_bar(&self, viewport: Rectangle) -> Option<ScrollBar> {
        self.scroll_view.scroll_bar(viewport, self.content_height())
    }

    pub fn scroll_bar_dirty(&self, viewport: Rectangle) -> Option<Rectangle> {
        self.scroll_view
            .scroll_bar_dirty(viewport, self.content_height())
    }

    pub fn motion_content_rect(&self, viewport: Rectangle) -> Rectangle {
        self.scroll_view
            .motion_content_rect(viewport, self.content_height())
    }

    pub fn tick(&mut self, dt_ms: u32, viewport: Rectangle) -> ViewRedraw {
        if self
            .scroll_view
            .tick(dt_ms, self.content_height(), viewport.size.height)
        {
            ViewRedraw::Dirty(viewport)
        } else {
            ViewRedraw::None
        }
    }

    pub fn item_frame(&self, index: usize, viewport: Rectangle) -> Option<Rectangle> {
        if index >= self.data_source.item_count() {
            return None;
        }

        let mut cursor = self.scroll_view.content_offset_y();
        for current in 0..self.data_source.item_count() {
            let height = self.data_source.item_height(current);
            let frame = Rectangle::new(
                Point::new(viewport.top_left.x, viewport.top_left.y + cursor),
                Size::new(viewport.size.width, height),
            );
            if current == index {
                return Some(frame);
            }
            cursor += height as i32;
        }
        None
    }

    pub fn handle_touch<'text>(
        &mut self,
        touch: TouchEvent,
        viewport: Rectangle,
    ) -> ListEvent<Delegate::Message>
    where
        Delegate: ListDelegate<'text, DataSource::ItemId>,
    {
        if !touch.within(viewport) && !self.scroll_view.is_dragging() {
            return ListEvent::none();
        }

        let local_touch = offset_touch(touch, viewport.top_left);
        let touched_index = self.item_index_at_point(touch.point, viewport);
        let was_dragging = self.scroll_view.is_dragging();
        let previous_highlight = self.highlighted_index;
        let previous_selection = self.selected_index;
        let mut activity = ListActivity::None;
        let mut message = None;

        let scrolled = match touch.phase {
            TouchPhase::Start => {
                self.touch_started_inside = touch.within(viewport);
                self.tap_candidate = self.touch_started_inside;
                self.scroll_view.begin_drag(local_touch);
                message = message.or(
                    self.set_highlighted_index(touched_index.filter(|_| self.touch_started_inside))
                );
                false
            }
            TouchPhase::Move => {
                let changed =
                    self.scroll_view
                        .drag(local_touch, self.content_height(), viewport.size.height);
                if changed || self.scroll_view.is_scrolling() {
                    self.tap_candidate = false;
                    message = message.or(self.set_highlighted_index(None));
                } else {
                    let next_highlight = if self.touch_started_inside && touch.within(viewport) {
                        touched_index
                    } else {
                        None
                    };
                    message = message.or(self.set_highlighted_index(next_highlight));
                }
                changed
            }
            TouchPhase::End | TouchPhase::Cancel => {
                let changed = self.scroll_view.end_drag(
                    local_touch,
                    self.content_height(),
                    viewport.size.height,
                );

                if matches!(touch.phase, TouchPhase::End)
                    && self.touch_started_inside
                    && self.tap_candidate
                    && touch.within(viewport)
                {
                    if let Some(index) = touched_index {
                        if self.allows_selection {
                            self.selected_index = Some(index);
                        }
                        if let Some(selection) = self.selection_for_index(index) {
                            message = message.or(self.delegate.did_select_item(selection));
                        }
                    }
                }

                message = message.or(self.set_highlighted_index(None));
                self.touch_started_inside = false;
                self.tap_candidate = false;
                changed
            }
        };

        let visual_state_changed = previous_highlight != self.highlighted_index
            || previous_selection != self.selected_index;
        let motion_active = scrolled || self.scroll_view.is_scrolling();

        if motion_active {
            activity = ListActivity::Motion;
        } else if visual_state_changed {
            activity = ListActivity::Interactive;
        }

        ListEvent {
            redraw: match activity {
                ListActivity::None => ViewRedraw::None,
                ListActivity::Interactive => ViewRedraw::Dirty(viewport),
                ListActivity::Motion => ViewRedraw::Dirty(viewport),
            },
            captured: was_dragging || touch.within(viewport) || self.touch_started_inside,
            message,
            activity,
        }
    }

    pub fn item_at_point(
        &self,
        point: Point,
        viewport: Rectangle,
    ) -> Option<ListSelection<DataSource::ItemId>> {
        self.selection_for_index(self.item_index_at_point(point, viewport)?)
    }

    pub fn draw<'text, D>(
        &self,
        display: &mut D,
        viewport: Rectangle,
        env: &ViewEnvironment<'_, 'text>,
    ) where
        D: DrawTarget<Color = Rgb565>,
        Delegate: ListDelegate<'text, DataSource::ItemId>,
    {
        let mut cursor = self.scroll_view.content_offset_y();
        let mut clipped = display.clipped(&viewport);
        for index in 0..self.data_source.item_count() {
            let height = self.data_source.item_height(index);
            let frame = Rectangle::new(
                Point::new(viewport.top_left.x, viewport.top_left.y + cursor),
                Size::new(viewport.size.width, height),
            );
            if rects_intersect(frame, viewport) {
                self.delegate.draw_row(
                    &mut clipped,
                    ListRow {
                        item: ListItem {
                            id: self.data_source.item_id(index),
                            index,
                            frame,
                        },
                        state: ListRowState {
                            selected: self.selected_index() == Some(index),
                            highlighted: self.highlighted_index == Some(index),
                        },
                    },
                    env,
                );
            }
            cursor += height as i32;
        }
        self.scroll_view
            .draw_scroll_bar(display, viewport, self.content_height(), env.theme);
    }

    fn item_index_at_point(&self, point: Point, viewport: Rectangle) -> Option<usize> {
        if !point_in_rect(point, viewport) {
            return None;
        }

        let mut cursor = self.scroll_view.content_offset_y();
        for index in 0..self.data_source.item_count() {
            let height = self.data_source.item_height(index);
            let frame = Rectangle::new(
                Point::new(viewport.top_left.x, viewport.top_left.y + cursor),
                Size::new(viewport.size.width, height),
            );
            if point_in_rect(point, frame) {
                return Some(index);
            }
            cursor += height as i32;
        }
        None
    }

    fn selection_for_index(&self, index: usize) -> Option<ListSelection<DataSource::ItemId>> {
        (index < self.data_source.item_count()).then_some(ListSelection {
            id: self.data_source.item_id(index),
            index,
        })
    }

    fn set_highlighted_index<'text>(&mut self, next: Option<usize>) -> Option<Delegate::Message>
    where
        Delegate: ListDelegate<'text, DataSource::ItemId>,
    {
        if self.highlighted_index == next {
            return None;
        }

        let previous = self.highlighted_index.take();
        self.highlighted_index = next.filter(|index| *index < self.data_source.item_count());

        let mut message = None;
        if let Some(index) = previous
            && let Some(selection) = self.selection_for_index(index)
        {
            message = message.or(self.delegate.did_highlight_item(selection, false));
        }
        if let Some(index) = self.highlighted_index
            && let Some(selection) = self.selection_for_index(index)
        {
            message = message.or(self.delegate.did_highlight_item(selection, true));
        }
        message
    }
}

fn offset_touch(touch: TouchEvent, top_left: Point) -> TouchEvent {
    TouchEvent::new(
        Point::new(touch.point.x - top_left.x, touch.point.y - top_left.y),
        touch.phase,
        touch.timestamp_ms,
    )
}

fn point_in_rect(point: Point, rect: Rectangle) -> bool {
    let right = rect.top_left.x + rect.size.width as i32;
    let bottom = rect.top_left.y + rect.size.height as i32;
    point.x >= rect.top_left.x && point.x < right && point.y >= rect.top_left.y && point.y < bottom
}

fn rects_intersect(left: Rectangle, right: Rectangle) -> bool {
    let left_right = left.top_left.x + left.size.width as i32;
    let left_bottom = left.top_left.y + left.size.height as i32;
    let right_right = right.top_left.x + right.size.width as i32;
    let right_bottom = right.top_left.y + right.size.height as i32;
    left.top_left.x < right_right
        && left_right > right.top_left.x
        && left.top_left.y < right_bottom
        && left_bottom > right.top_left.y
}
