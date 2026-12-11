use amane::{Center, Column, Full, Pointer, Rectangle, Row, Start, Text, Widget, children};

use super::NERD_FONT;
use super::night;
use super::slider;
use crate::theme;

const GAP: f32 = 10.0;
const HEADER_HEIGHT: f32 = 40.0;
const BUTTON_SIZE: f32 = 36.0;

// the night mode row: a round moon button, and what it does written next to it
const NIGHT_HEIGHT: f32 = 72.0;
const MOON: f32 = 48.0;
const NIGHT_PADDING: f32 = 12.0;

const BACK: &str = "\u{f004d}";

pub fn view(width: f32, _height: f32) -> Column {
    let mut items: Vec<Box<dyn Widget>> = vec![Box::new(header(width))];

    // a laptop's backlight, or the software dimming on a screen that can't be controlled
    if let Some(percent) = super::brightness_level() {
        items.push(Box::new(slider::view(
            super::BRIGHTNESS,
            percent,
            width,
            super::set_brightness,
        )));
    }

    items.push(Box::new(night_row(width)));

    Column::new(items).gap(GAP)
}

// back arrow and title
fn header(width: f32) -> Row {
    let back = Rectangle::new()
        .width(BUTTON_SIZE)
        .height(BUTTON_SIZE)
        .radius(12.0)
        .fill(theme::surface())
        .cursor(Pointer)
        .on_click(|_| super::back())
        .align_child(Center, Center)
        .child(
            Text::new(BACK)
                .size(16.0)
                .font(NERD_FONT)
                .tight()
                .color(theme::text()),
        );

    let title = Rectangle::new()
        .width(width - BUTTON_SIZE - GAP)
        .height(HEADER_HEIGHT)
        .align_child(Start, Center)
        .child(Text::new("Display").size(16.0).color(theme::text()));

    Row::new(children![back, title]).gap(GAP).align(Center)
}

/*
 * the moon is the button: lit while night mode is on. the whole row takes the click,
 * so there is a big target, and the second line says what the next click does
 */
fn night_row(width: f32) -> Rectangle {
    let on = night::on();

    let text_width = width - NIGHT_PADDING * 2.0 - MOON - GAP;

    let moon = Rectangle::new()
        .width(MOON)
        .height(MOON)
        .radius(Full)
        .fill(if on { theme::accent() } else { theme::hover() })
        .align_child(Center, Center)
        .child(
            Text::new(super::NIGHT)
                .size(22.0)
                .font(NERD_FONT)
                .tight()
                .color(if on { theme::on_accent() } else { theme::text() }),
        );

    let names = Column::new(children![
        text_line("Night mode", 15.0, theme::text(), 20.0, text_width),
        text_line(
            if on { "On, click to turn off" } else { "Off, click to turn on" },
            11.0,
            theme::muted(),
            14.0,
            text_width,
        ),
    ])
    .gap(2.0);

    Rectangle::new()
        .width(width)
        .height(NIGHT_HEIGHT)
        .radius(16.0)
        .fill(theme::surface())
        .padding(NIGHT_PADDING)
        .cursor(Pointer)
        .on_click(|_| night::toggle())
        .align_child(Start, Center)
        .child(Row::new(children![moon, names]).gap(GAP).align(Center))
}

// one line of text in a box, cut off with "..." instead of spilling out
fn text_line(text: &str, size: f32, color: amane::Color, height: f32, width: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .align_child(Start, Center)
        .child(Text::new(text).size(size).color(color).elide())
}
