# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A GPUI desktop application workspace — GPUI is the UI framework from [Zed Industries](https://github.com/zed-industries/zed). The `gpui-component` library from [longbridge](https://github.com/longbridge/gpui-component) provides higher-level UI components (Sidebar, Root, Button, Theme, etc.).

## Build & Run

```bash
cargo build              # Debug build
cargo run                # Build and run
cargo check              # Fast compile check (no codegen)
cargo clippy             # Lint
cargo fmt                # Format
cargo test               # Run all tests
```

## Workspace Structure

```
gpui-example/
├── Cargo.toml                  # [workspace] + [workspace.dependencies]
├── crates/
│   ├── app/                    # Entry point + page views
│   │   └── src/
│   │       ├── main.rs         # Window setup, layout (sidebar + page router)
│   │       └── pages/
│   │           ├── mod.rs      # Page enum + from_id() routing
│   │           ├── dashboard.rs
│   │           ├── analytics.rs
│   │           ├── users.rs
│   │           └── settings.rs
│   ├── sidebar/                # Reusable AppSidebar + NavItem
│   │   └── src/lib.rs
│   └── components/             # Reusable UI: PageHeader, StatCard
│       └── src/lib.rs
├── .rules / .rules-vi          # Coding guidelines
├── AGENTS.md                   # GPUI framework reference (authoritative)
└── CLAUDE.md
```

Dependencies use workspace inheritance: `gpui.workspace = true`, `sidebar = { path = "../sidebar" }`.

## Architecture Patterns

### Page Routing

Sidebar selection drives page rendering via observe + notify:

1. User clicks `SidebarMenuItem` → `AppSidebar.selected` updated → `cx.notify()`
2. `Example` observes the sidebar entity: `cx.observe(&sidebar, |_, _, cx| cx.notify())`
3. `Example::render()` reads `sidebar.read(cx).selected`, converts via `Page::from_id()`, renders the matching page entity

### Adding a New Page

1. Create `crates/app/src/pages/newpage.rs` — struct implementing `Render`
2. Add `pub mod newpage;` + `NewPage` variant + `from_id` mapping in `pages/mod.rs`
3. Add `NavItem::new("newpage", "New Page", IconName::...)` in `main.rs` sidebar items
4. Add `Page::NewPage => { ... }` match arm in `Example::render_page()`

The page constructor should take no arguments (`::new()`) so `cx.new(|_| PageName::new())` works consistently across all arms.

### Reusable Component Pattern

Use `#[derive(IntoElement)]` + `impl RenderOnce`:

```rust
#[derive(IntoElement)]
pub struct MyComponent { ... }

impl RenderOnce for MyComponent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().child(...)
    }
}
// Usage: .child(MyComponent::new(...))
```

## GPUI Component API Notes

The actual crate API differs from the documentation website (`https://longbridge.github.io/gpui-component/`). Trust compiler errors over docs.

### Sidebar Constructor Signatures

| Component | Constructor |
|-----------|------------|
| `Sidebar::new(id)` | 1 arg: element ID string |
| `SidebarHeader::new()` | 0 args |
| `SidebarFooter::new()` | 0 args |
| `SidebarGroup::new(label)` | 1 arg: label text |
| `SidebarMenu::new()` | 0 args |
| `SidebarMenuItem::new(label)` | 1 arg: label text |

### IconName

Comes from `gpui_component::IconName` (not `gpui`). Variants are generated at compile time from SVG files shipped in `gpui-component-assets`. Known working variants: `LayoutDashboard`, `User`, `Settings`, `ChartPie`, `Heart`, `Inbox`, `Check`, `Calendar`, `Bell`, `Home`, `Folder`, `Search`.

### Focus and Key Events

- `cx.focus_handle()` returns a `FocusHandle` — call in constructor or render method
- `.track_focus(&focus_handle)` + `.on_key_down(cx.listener(...))` to capture keystrokes
- `KeyDownEvent.keystroke` is `Keystroke` type, not `&str` — use `format!("{}", event.keystroke)` to get a String

### Element Builder Methods

- `.w()` takes `DefiniteLength` — use `px(value: f32)` e.g. `.w(px(200.0))`
- `.text_color()` takes `Hsla` — use `hsla(h, s, l, a)` or `rgb(0xRRGGBB)`
- `.when(cond, |el| ...)` — may not be available; use `if` with mutable variable instead
- `.when_some(opt, |el, val| ...)` — not available; use `if let`
- `.overflow_y_scroll()` — not available on Div
- `.grid()` / `.grid_cols()` — use `.flex()` instead

## AGENTS.md

Contains the authoritative GPUI framework reference (Context, Entity, Window, Render, concurrency, actions, events). Always consult it when writing GPUI code.

## macOS Runtime Logs

When running via `cargo run`, these logs are normal and harmless:
- `getApplicationProperty: called with invalid property` — no Info.plist in dev builds
- `error messaging the mach port for IMKCFRunLoopWakeUpReliable` — Input Method Kit noise
