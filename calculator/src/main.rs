mod engine;

use eframe::egui;
use engine::{Calculator, Key, Op};

const BUTTONS: [[(&str, Key); 4]; 5] = [
    [
        ("C", Key::Clear),
        ("±", Key::Negate),
        ("%", Key::Percent),
        ("÷", Key::Op(Op::Divide)),
    ],
    [
        ("7", Key::Digit(7)),
        ("8", Key::Digit(8)),
        ("9", Key::Digit(9)),
        ("×", Key::Op(Op::Multiply)),
    ],
    [
        ("4", Key::Digit(4)),
        ("5", Key::Digit(5)),
        ("6", Key::Digit(6)),
        ("−", Key::Op(Op::Subtract)),
    ],
    [
        ("1", Key::Digit(1)),
        ("2", Key::Digit(2)),
        ("3", Key::Digit(3)),
        ("+", Key::Op(Op::Add)),
    ],
    [
        ("⌫", Key::Backspace),
        ("0", Key::Digit(0)),
        (".", Key::Point),
        ("=", Key::Equals),
    ],
];

const WINDOW_SIZE: [f32; 2] = [320.0, 480.0];
const TEXT_COLOR: egui::Color32 = egui::Color32::WHITE;
const DISPLAY_HEIGHT: f32 = 90.0;
const DISPLAY_FONT_SIZE: f32 = 44.0;
const DISPLAY_FITTING_CHARS: usize = 12;
const BUTTON_FONT_SIZE: f32 = 24.0;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Calculator",
        options,
        Box::new(|creation| {
            creation.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(CalculatorApp::default()))
        }),
    )
}

#[derive(Default)]
struct CalculatorApp {
    calculator: Calculator,
}

impl eframe::App for CalculatorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        for key in keyboard_keys(ui.ctx()) {
            self.calculator.press(key);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            self.show_display(ui);
            self.show_buttons(ui);
        });
    }
}

impl CalculatorApp {
    fn show_display(&self, ui: &mut egui::Ui) {
        let text = self.calculator.display();
        let shrink = DISPLAY_FITTING_CHARS as f32 / text.chars().count() as f32;
        let size = DISPLAY_FONT_SIZE * shrink.min(1.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), DISPLAY_HEIGHT),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| ui.label(egui::RichText::new(text).size(size).monospace().color(TEXT_COLOR)),
        );
    }

    fn show_buttons(&mut self, ui: &mut egui::Ui) {
        let spacing = ui.spacing().item_spacing;
        let columns = BUTTONS[0].len() as f32;
        let rows = BUTTONS.len() as f32;
        let width = (ui.available_width() - (columns - 1.0) * spacing.x) / columns;
        let height = (ui.available_height() - (rows - 1.0) * spacing.y) / rows;
        for row in BUTTONS {
            ui.horizontal(|ui| {
                for (label, key) in row {
                    let text = egui::RichText::new(label).size(BUTTON_FONT_SIZE).color(TEXT_COLOR);
                    let button = egui::Button::new(text).fill(button_fill(key));
                    if ui.add_sized([width, height], button).clicked() {
                        self.calculator.press(key);
                    }
                }
            });
        }
    }
}

fn button_fill(key: Key) -> egui::Color32 {
    match key {
        Key::Op(_) | Key::Equals => egui::Color32::from_rgb(38, 120, 110),
        Key::Digit(_) | Key::Point => egui::Color32::from_gray(55),
        Key::Clear | Key::Negate | Key::Percent | Key::Backspace => egui::Color32::from_gray(90),
    }
}

fn keyboard_keys(ctx: &egui::Context) -> Vec<Key> {
    ctx.input_mut(|input| {
        let mut keys = Vec::new();
        for event in &input.events {
            match event {
                egui::Event::Text(text) => keys.extend(text.chars().filter_map(key_for_char)),
                egui::Event::Key {
                    key, pressed: true, ..
                } => keys.extend(key_for_named_key(*key)),
                _ => {}
            }
        }
        // Otherwise Enter would also click the button that Tab focused.
        input.events.retain(|event| {
            !matches!(event, egui::Event::Key { key, .. } if key_for_named_key(*key).is_some())
        });
        keys
    })
}

fn key_for_char(c: char) -> Option<Key> {
    match c {
        // The French numeric keypad types a comma as its decimal separator.
        ',' => Some(Key::Point),
        _ => Key::from_char(c),
    }
}

fn key_for_named_key(key: egui::Key) -> Option<Key> {
    match key {
        egui::Key::Enter => Some(Key::Equals),
        egui::Key::Escape | egui::Key::Delete => Some(Key::Clear),
        egui::Key::Backspace => Some(Key::Backspace),
        _ => None,
    }
}
