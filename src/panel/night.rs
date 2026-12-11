use std::time::Duration;

use amane::{Animation, Color, Easing, Layer, LayerWindow, Parent, Rectangle, Service, Zone};

// how strong the warm tint is at its fullest, 0 is none and 1 is solid orange
const STRENGTH: f32 = 0.22;

const FADE_MS: u64 = 500;

/*
 * night mode: a warm orange window over the whole screen, so whites turn amber and
 * the blue light drops. it only draws, every click goes through to what's underneath
 */
pub struct Night {
    on: bool,

    // 0 is clear, 1 is the full tint, so switching it fades instead of jumping
    fade: Animation,
}

impl Service for Night {
    fn new() -> Self {
        Self {
            on: false,
            fade: Animation::new(0.0)
                .duration(Duration::from_millis(FADE_MS))
                .easing(Easing::Out),
        }
    }

    // it only changes through the button, so there is nothing to poll
    fn listen() {}
}

pub fn on() -> bool {
    Night::read().on
}

pub fn toggle() {
    let mut night = Night::write();

    let on = !night.on;

    night.on = on;
    night.fade.to(if on { 1.0 } else { 0.0 });
}

pub fn view() -> LayerWindow {
    let night = Night::read();

    let on = night.on;
    let amount = night.fade.value();

    drop(night);

    LayerWindow::new()
        .width(amane::Full)
        .height(amane::Full)
        .layer(Layer::Overlay)
        // covers the bar too, not just what's below it
        .space(Zone::Ignore)
        .namespace("night")
        .click_through()
        // still shown while it fades out, then no window at all
        .visible(on || amount > 0.001)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Color::rgb(255, 130, 30))
                .opacity(amount * STRENGTH),
        )
}
