use embedded_graphics::{draw_target::DrawTarget, pixelcolor::Rgb565, primitives::Rectangle};

use crate::{ViewEnvironment, ViewEvent, ViewRedraw};

/// One item currently visible in a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListItem<ItemId> {
    /// Application-defined item identifier.
    pub id: ItemId,
    /// Zero-based index in the data source.
    pub index: usize,
    /// Frame used to draw the row.
    pub frame: Rectangle,
}

/// Lightweight row selection payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListSelection<ItemId> {
    /// Application-defined item identifier.
    pub id: ItemId,
    /// Zero-based index in the data source.
    pub index: usize,
}

/// Visual row state supplied to [`ListDelegate::draw_row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ListRowState {
    /// Whether the row is selected.
    pub selected: bool,
    /// Whether the row is highlighted by touch.
    pub highlighted: bool,
}

/// Row payload passed to list delegates for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListRow<ItemId> {
    /// Item identity and geometry.
    pub item: ListItem<ItemId>,
    /// Current row state.
    pub state: ListRowState,
}

/// Interaction mode returned by [`crate::ListView::handle_touch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListActivity {
    /// No visible change occurred.
    None,
    /// Highlight or selection state changed.
    Interactive,
    /// The list is scrolling or animating.
    Motion,
}

/// Result of a list interaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListEvent<Message> {
    /// Redraw request for the host view.
    pub redraw: ViewRedraw,
    /// Whether the interaction was captured.
    pub captured: bool,
    /// Optional delegate message.
    pub message: Option<Message>,
    /// List interaction mode.
    pub activity: ListActivity,
}

impl<Message> ListEvent<Message> {
    /// Returns a no-op list event.
    pub const fn none() -> Self {
        Self {
            redraw: ViewRedraw::None,
            captured: false,
            message: None,
            activity: ListActivity::None,
        }
    }

    /// Converts the list event into a generic view event.
    pub fn into_view_event(self) -> ViewEvent<Message> {
        ViewEvent {
            redraw: self.redraw,
            captured: self.captured,
            message: self.message,
        }
    }
}

/// Data source used by [`crate::ListView`].
pub trait ListDataSource {
    /// Application-defined item identifier.
    type ItemId: Copy + Eq;

    /// Returns the number of rows.
    fn item_count(&self) -> usize;

    /// Returns the stable identifier for `index`.
    fn item_id(&self, index: usize) -> Self::ItemId;

    /// Returns the height for `index`.
    fn item_height(&self, index: usize) -> u32;
}

/// Delegate responsible for drawing list rows and reacting to row changes.
pub trait ListDelegate<'text, ItemId> {
    /// Application-defined message emitted by delegate callbacks.
    type Message: Copy;

    /// Draws one row.
    fn draw_row<D>(&self, display: &mut D, row: ListRow<ItemId>, env: &ViewEnvironment<'_, 'text>)
    where
        D: DrawTarget<Color = Rgb565>;

    /// Called when a row highlight state changes.
    fn did_highlight_item(
        &mut self,
        _selection: ListSelection<ItemId>,
        _highlighted: bool,
    ) -> Option<Self::Message> {
        None
    }

    /// Called when a row is selected.
    fn did_select_item(&mut self, _selection: ListSelection<ItemId>) -> Option<Self::Message> {
        None
    }
}
