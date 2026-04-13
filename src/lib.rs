//! `faststep` is a UIKit-inspired UI framework for embedded targets built on
//! [`embedded-graphics`](https://docs.rs/embedded-graphics).
//!
//! The crate is organized around three layers:
//!
//! - [`UiView`] and [`UiSystem`] define the reusable application-facing view tree.
//! - [`StackView`], [`TabView`], [`SplitView`], [`AlertHost`], [`ScrollView`],
//!   and [`ListView`] provide common widget and container behavior.
//! - [`DisplayPort`], [`UiRuntimeDriver`], and [`UiRuntimePresenter`] adapt the
//!   framework to concrete OEM hardware or simulators.
//!
//! The preferred entry point for new applications is [`run_ui_system`]. It lets
//! an application keep `main` thin while `faststep` owns the update, touch, and
//! presentation loop.
//!
//! # Architecture
//!
//! A minimal `faststep` application looks like this:
//!
//! 1. Build a root view that implements [`UiView`].
//! 2. Provide a [`DisplayPort`] plus a runtime driver and presenter.
//! 3. Configure [`FsTheme`] and [`I18n`] at startup.
//! 4. Run the system with [`run_ui_system`].
//!
//! # Widgets and Containers
//!
//! `faststep` ships with reusable controls and layout helpers:
//!
//! - [`Button`] for tap and highlight handling
//! - [`ImageView`] for bitmap presentation with alignment and insets
//! - [`TextView`] and [`RichTextView`] for single-line and multiline text
//! - [`ScrollView`] for inertial scrolling and scroll indicators
//! - [`ListView`] for data-driven rows with highlight and selection state
//! - [`StackView`], [`TabView`], and [`SplitView`] for container behavior
//! - [`AlertHost`] and [`ModalHost`] for framework-owned modal presentation
//!
//! # docs.rs Examples
//!
//! The crate includes compile-checked examples for the major widget families in
//! the `examples/` directory. docs.rs is configured to scrape those examples and
//! attach them to the relevant API pages.
//!
//! - `examples/buttons.rs`
//! - `examples/text_and_image.rs`
//! - `examples/scroll_and_list.rs`
//! - `examples/containers.rs`
//! - `examples/alerts.rs`
//! - `examples/runtime_shell.rs`
//!
//! # Compatibility
//!
//! [`UiApp`] remains exported as a compatibility layer for older code, but new
//! work should prefer [`UiSystem`] and the foundation APIs.
#![no_std]
#![warn(missing_docs)]

mod alert;
mod alert_host;
mod alert_layout;
mod animation;
mod app;
mod button;
mod button_touch;
mod canvas;
mod containers;
mod events;
mod foundation;
mod i18n;
mod image_view;
mod insets;
mod list;
mod list_velocity;
mod list_view;
mod modal;
mod platform;
mod runtime;
mod scroll_view;
mod stack;
mod stack_header;
mod stack_view;
mod system;
mod tabs;
mod text_view;
mod theme;
mod view;

pub use alert::{AlertAction, AlertButtonRole, AlertKind, AlertSpec, AlertView};
pub use alert_host::{AlertHost, AlertHostError, AlertHostResponse};
pub use animation::{Animation, Curve, lerp_i32, lerp_u8};
pub use app::{
    AppNavigation, AppRedraw, AppTouchResult, StackMotion, UiApp, ViewDelegate, ViewResponse,
};
pub use button::{Button, ButtonKind, ButtonSpec};
pub use button_touch::{ButtonTouchResponse, ButtonTouchState};
pub use canvas::UiCanvas;
pub use containers::{AlertConfiguration, SplitAxis, SplitLayout, SplitView, StackView, TabView};
pub use events::{TouchEvent, TouchPhase};
pub use foundation::{
    ChildView, UiView, ViewEnvironment, ViewEvent, ViewKind, ViewProperties, ViewRedraw,
    ViewRegistration,
};
pub use i18n::{I18n, LocaleTable, Localized, Translation};
pub use image_view::{ImageAlignment, ImageView, ImageViewStyle};
pub use insets::EdgeInsets;
pub use list::{ScrollListState, ScrollViewState};
pub use list_view::{
    ListActivity, ListDataSource, ListDelegate, ListEvent, ListItem, ListRow, ListRowState,
    ListSelection, ListView,
};
pub use modal::ModalHost;
pub use platform::{DisplayPort, FrameClock, TouchPort};
pub use runtime::{UiRuntimeDriver, UiRuntimeError, UiRuntimePresenter, run_ui_system};
pub use scroll_view::{ScrollBar, ScrollView};
pub use stack::{StackError, StackLayers, StackNav};
pub use stack_view::{NavHeaderAction, NavView};
pub use system::UiSystem;
pub use tabs::{TabBar, TabSpec};
pub use text_view::{
    RichTextView, TextAlignment, TextFont, TextRunStyle, TextSpan, TextVerticalAlignment, TextView,
    TextViewStyle, TextWrap, draw_text_view,
};
pub use theme::FsTheme;
pub use view::{Layer, ModalLayer};
