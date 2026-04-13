# faststep

`faststep` is an embedded UI foundation for Rust targets using `embedded-graphics`.

The intended model is UIKit-like:

- `main` should stay thin and hand off to `faststep`
- an OEM adapter builds the display/touch/backlight side
- `faststep` runs the update/input/present loop
- the app points the system at a concrete root view implementation
- views configure themselves with titles, alpha, hidden state, clipping, and child views
- container views such as `StackView`, `TabView`, `SplitView`, and `AlertHost` own navigation/state mechanics
- controls such as `Button` own their pressed/highlighted touch state inside the framework
- `ScrollView` owns scrolling mechanics and scroll-indicator behavior
- data-driven views such as `ListView` build on `ScrollView` and get their content from datasource and delegate protocols
- OEM integration is handled through traits such as `DisplayPort`, `UiRuntimeDriver`, and `UiRuntimePresenter`

## Primary API

- `UiSystem`: framework entry point created in `main`
- `UiView`: root/custom view contract
- `ViewRegistration`: per-view setup object for title, alpha, hidden, clipping, and child registration
- `DisplayPort`: OEM display abstraction
- `UiRuntimeDriver`: OEM timing and touch polling abstraction
- `UiRuntimePresenter`: OEM presentation/scheduling abstraction
- `run_ui_system(...)`: framework-owned runtime loop
- `StackView`, `TabView`, `SplitView`, `AlertHost`: container/state helpers
- `Button`: stateful control view for tap/highlight behavior
- `ImageView`: reusable image host with alignment, insets, and optional shell styling
- `TextView`, `RichTextView`: reusable single-line and multiline text views with mono-font styling
- `ScrollView`: shared scrolling primitive with UIKit-style scroll indicator behavior
- `ListView`, `ListDataSource`, `ListDelegate`, `ListRowState`: UIKit-style list contracts
- `FsTheme`: global semantic palette configured once at startup
- `UiCanvas`: draw surface contract for framework-owned overlays such as alerts

## Quick Start

```rust
use embedded_graphics::pixelcolor::Rgb565;
use faststep::{FsTheme, I18n, run_ui_system};

let display = MyDisplayPort::new();
let theme = FsTheme::default()
    .with_accent(Rgb565::new(5, 24, 29), Rgb565::new(31, 63, 31))
    .with_status_colors(
        Rgb565::new(7, 40, 12),
        Rgb565::new(31, 43, 5),
        Rgb565::new(26, 13, 10),
        Rgb565::new(31, 63, 31),
    );
let root = RootView::with_theme(theme);
let i18n = I18n::new("en", "en", LOCALES);
let driver = MyBoardDriver::new();
let presenter = MyPresenter::new();

run_ui_system(
    display,
    root,
    theme,
    i18n,
    driver,
    presenter,
)
.unwrap();
```

The default palette is light and neutral: whites and greys for structure, blue for primary/confirm actions, amber for warnings, and red for destructive/error actions.

The root view is where composition starts. During `configure(...)`, it can register child views and publish view metadata:

```rust
registration.set_title(Localized::new("root.title", "Devices"));
registration.set_alpha(255);
registration.set_hidden(false);
registration.add_child(
    ChildView::new(ViewId::DevicesList, list_frame).with_kind(ViewKind::List)
)?;
```

Alerts are now presentation-owned by `faststep`. The app provides an alert spec and calls `present(...)`; the library owns backdrop fade, panel motion, drawing, touch capture, and dismissal timing:

```rust
let mut alerts = AlertHost::<ScreenAlert, 2>::new();

alerts.present(
    ScreenAlert::DeleteConfirm,
    AlertSpec::confirm(
        Localized::new("delete.title", "Delete item?"),
        Localized::new("delete.body", "This action cannot be undone."),
    ),
)?;
```

The view layer now also includes reusable leaf views:

```rust
use embedded_graphics::{pixelcolor::Rgb565, prelude::Point, primitives::Rectangle};
use faststep::{
    EdgeInsets, RichTextView, TextRunStyle, TextSpan, TextViewStyle, TextWrap,
};

let status = [
    TextSpan::new("Device ", TextRunStyle::body(Rgb565::BLACK)),
    TextSpan::new("Online", TextRunStyle::body_strong(Rgb565::GREEN)),
];

let view = RichTextView::new(
    Rectangle::new(Point::new(16, 16), embedded_graphics::geometry::Size::new(160, 52)),
    &status,
)
.with_view_style(
    TextViewStyle::new()
        .with_wrap(TextWrap::Multiline)
        .with_insets(EdgeInsets::all(4)),
);
```

`ScrollView` and `ListView` keep the scrollbar hidden on touch-down. The indicator is revealed only after drag slop is crossed and scrolling actually starts, then fades out after motion ends.

## Documentation

- Developer guide: [docs/DEVELOPER_GUIDE.md](docs/DEVELOPER_GUIDE.md)
- Widget catalog: [docs/WIDGET_CATALOG.md](docs/WIDGET_CATALOG.md)
- UIKit-style example: [examples/uikit_root.rs](examples/uikit_root.rs)

## Example Index

- [examples/buttons.rs](examples/buttons.rs): `Button`, `ButtonKind`, `ButtonSpec`, touch handling
- [examples/text_and_image.rs](examples/text_and_image.rs): `ImageView`, `TextView`, `RichTextView`, text/image styling
- [examples/scroll_and_list.rs](examples/scroll_and_list.rs): `ScrollView`, `ListView`, datasource and delegate contracts
- [examples/containers.rs](examples/containers.rs): `SplitView`, `StackView`, `TabView`
- [examples/alerts.rs](examples/alerts.rs): `AlertSpec`, `AlertView`, `AlertHost`, `ModalHost`
- [examples/runtime_shell.rs](examples/runtime_shell.rs): `UiRuntimeDriver`, `UiRuntimePresenter`, `run_ui_system(...)`
- [examples/root_delegate.rs](examples/root_delegate.rs): compatibility `UiApp` API
- [examples/uikit_root.rs](examples/uikit_root.rs): `UiSystem` and `UiView` root composition

These examples are intended to be readable on docs.rs. The crate manifest enables example scraping so item pages can link back to real example code.

## Compatibility

The older `UiApp` API is still exported so current demos continue to build, but it is now a compatibility layer. New work should start from `UiSystem`, `UiView`, and the container/data-source foundation APIs.
