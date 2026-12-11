use std::thread;
use std::time::Duration;

use amane::{
    Audio, Center, Color, Column, Pointer, Rectangle, Row, ScrollArea, Service, Start, Text,
    Widget, children,
};

use super::NERD_FONT;
use super::slider;
use crate::theme;

// the list's name: amane keeps how far it is scrolled under it
const LIST: &str = "sound-list";

const GAP: f32 = 10.0;
const HEADER_HEIGHT: f32 = 40.0;
const BUTTON_SIZE: f32 = 36.0;

const CARD_HEIGHT: f32 = 52.0;
const CARD_PADDING: f32 = 12.0;
const CARD_GAP: f32 = 6.0;

const BACK: &str = "\u{f004d}";
const CHECK: &str = "\u{f012c}";

// one place the sound can come out: speakers, headphones, an HDMI screen
#[derive(Clone, PartialEq)]
struct Device {
    id: u32,
    name: String,
    active: bool,
}

pub struct Sound {
    devices: Vec<Device>,
}

impl Service for Sound {
    fn new() -> Self {
        Self {
            devices: Vec::new(),
        }
    }

    // a device plugged in while the tab is open shows up within a few seconds
    fn interval() -> Duration {
        Duration::from_secs(5)
    }

    fn update(&mut self) -> bool {
        let devices = list();

        let changed = devices != self.devices;

        self.devices = devices;

        changed
    }
}

/*
 * `wpctl status` prints a tree, and the outputs sit under "Sinks:" like this:
 *
 *  ├─ Sinks:
 *  │  *   60. Built-in Audio Analog Stereo [vol: 0.40]
 *  │      61. HDMI Digital Stereo [vol: 1.00]
 *  ├─ Sources:
 *
 * the star marks the one in use. the video section has its own empty "Sinks:",
 * so reading stops at the first "Sources:"
 */
fn list() -> Vec<Device> {
    let text = amane::output("wpctl status 2>/dev/null");

    let mut devices = Vec::new();

    let mut inside = false;

    for line in text.lines() {
        if line.contains("Sinks:") {
            inside = true;

            continue;
        }

        if !inside {
            continue;
        }

        if line.contains("Sources:") {
            break;
        }

        // the tree's drawing characters and spaces come first
        let line = line.trim_matches(|c: char| c.is_whitespace() || "│├└─".contains(c));

        let active = line.starts_with('*');

        let line = line.trim_start_matches('*').trim();

        let Some((id, rest)) = line.split_once('.') else {
            continue;
        };

        let Ok(id) = id.trim().parse::<u32>() else {
            continue;
        };

        // "[vol: 0.40]" comes after the name
        let name = rest.split(" [vol:").next().unwrap_or(rest).trim();

        if name.is_empty() {
            continue;
        }

        devices.push(Device {
            id,
            name: String::from(name),
            active,
        });
    }

    devices
}

// reads the devices again, waiting a moment first when something just changed
fn reload(wait_ms: u64) {
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(wait_ms));

        let devices = list();

        // copied out on its own line, so the read lock is gone before the write
        let same = Sound::read().devices == devices;

        if !same {
            Sound::write().devices = devices;
        }
    });
}

// opening the tab asks again, so it is never out of date
pub fn refresh() {
    reload(0);
}

fn select(id: u32) {
    amane::spawn(&format!("wpctl set-default {id}"));

    // show the new choice at once, then check what the sound server really did
    {
        let mut sound = Sound::write();

        for device in sound.devices.iter_mut() {
            device.active = device.id == id;
        }
    }

    reload(400);
}

pub fn view(width: f32, height: f32) -> Column {
    let devices = Sound::read().devices.clone();

    let volume = Audio::read().volume();

    let body_height = height - HEADER_HEIGHT - GAP - slider::HEIGHT - GAP;

    let body: Box<dyn Widget> = if devices.is_empty() {
        Box::new(message("No output devices found", width, body_height))
    } else {
        let mut cards: Vec<Box<dyn Widget>> = Vec::new();

        for device in &devices {
            cards.push(Box::new(card(device, width)));
        }

        Box::new(
            Rectangle::new()
                .width(width)
                .height(body_height)
                .child(ScrollArea::new(LIST, Column::new(cards).gap(CARD_GAP))),
        )
    };

    let items: Vec<Box<dyn Widget>> = vec![
        Box::new(header(width)),
        // the same slider as before, now on this page
        Box::new(slider::view(super::VOLUME, volume, width, super::set_volume)),
        body,
    ];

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
        .child(Text::new("Sound output").size(16.0).color(theme::text()));

    Row::new(children![back, title]).gap(GAP).align(Center)
}

fn message(text: &str, width: f32, height: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .align_child(Center, Center)
        .child(Text::new(text).size(14.0).color(theme::muted()))
}

// one device: click it to send the sound there
fn card(device: &Device, width: f32) -> Rectangle {
    let id = device.id;

    let inner = width - CARD_PADDING * 2.0;

    let text_width = inner - 22.0 - 22.0 - GAP * 2.0;

    let marker = if device.active {
        glyph(CHECK, theme::accent())
    } else {
        glyph("", theme::text())
    };

    Rectangle::new()
        .width(width)
        .height(CARD_HEIGHT)
        .radius(14.0)
        .fill(if device.active {
            theme::hover()
        } else {
            theme::surface()
        })
        .padding(CARD_PADDING)
        .cursor(Pointer)
        .on_click(move |_| select(id))
        .align_child(Start, Center)
        .child(
            Row::new(children![
                glyph(super::VOLUME, theme::text()),
                line(&device.name, 14.0, theme::text(), 18.0, text_width),
                marker,
            ])
            .gap(GAP)
            .align(Center),
        )
}

fn glyph(icon: &str, color: Color) -> Rectangle {
    Rectangle::new()
        .width(22.0)
        .height(22.0)
        .align_child(Center, Center)
        .child(Text::new(icon).size(18.0).font(NERD_FONT).tight().color(color))
}

// one line of text in a box, cut off with "..." instead of spilling out
fn line(text: &str, size: f32, color: Color, height: f32, width: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .align_child(Start, Center)
        .child(Text::new(text).size(size).color(color).elide())
}
