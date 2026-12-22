use super::*;
use egui::{Key, Ui};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Action {
    Smart,
    StackOrFiles,
    Files,
    Pages,
    Zoom,
    Rotate,
    Off,
}
impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Smart => "Stack or zoom",
            Self::StackOrFiles => "Stack or files",
            Self::Files => "Image files",
            Self::Pages => "Stack frames",
            Self::Zoom => "Zoom",
            Self::Rotate => "Rotate",
            Self::Off => "Disabled",
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Click {
    Fullscreen,
    Size,
    Inspector,
    Play,
    Previous,
    Next,
    PrevFrame,
    NextFrame,
    Off,
}
impl Click {
    fn label(self) -> &'static str {
        match self {
            Self::Fullscreen => "Fullscreen",
            Self::Size => "Fit / 100%",
            Self::Inspector => "Inspector",
            Self::Play => "Play / pause",
            Self::PrevFrame => "Previous frame",
            Self::NextFrame => "Next frame",
            Self::Previous => "Previous file",
            Self::Next => "Next file",
            Self::Off => "Disabled",
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Binding {
    pub action: Action,
    pub reverse: bool,
}
impl Binding {
    pub fn resolve(&self, d: isize, count: usize) -> (Action, isize) {
        let action = match self.action {
            Action::Smart | Action::StackOrFiles if count > 1 => Action::Pages,
            Action::StackOrFiles => Action::Files,
            Action::Smart => Action::Zoom,
            x => x,
        };
        (action, if self.reverse { -d } else { d })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Map {
    pub pairs: [Binding; 6],
    pub clicks: [Click; 2],
}
// Release the same button even if Control was released first.
pub fn control_click(events: &mut [egui::Event], active: &mut bool) {
    use egui::{Event, PointerButton};
    for event in events {
        if let Event::PointerButton {
            button,
            pressed,
            modifiers,
            ..
        } = event
        {
            if *button == PointerButton::Primary {
                if *pressed {
                    *active = modifiers.ctrl && !modifiers.mac_cmd;
                }
                if *active {
                    *button = PointerButton::Secondary;
                    *active = *pressed;
                }
            }
        }
    }
}
pub const WHEEL: usize = 0;
pub const CTRL_WHEEL: usize = 1;
pub const SIDE: usize = 5;
const INPUTS: [&str; 6] = [
    "Mouse wheel",
    if cfg!(target_os = "macos") {
        "⌘ + wheel"
    } else {
        "Ctrl + wheel"
    },
    "Left / Right",
    "Up / Down",
    "Page Up / Down",
    "Back / Forward",
];
const KEYS: [(Key, Key); 3] = [
    (Key::ArrowLeft, Key::ArrowRight),
    (Key::ArrowUp, Key::ArrowDown),
    (Key::PageUp, Key::PageDown),
];
impl Default for Map {
    fn default() -> Self {
        use Action::*;
        Self {
            pairs: [Smart, Zoom, Files, Pages, Pages, Files].map(|action| Binding {
                action,
                reverse: false,
            }),
            clicks: [Click::Fullscreen, Click::Fullscreen],
        }
    }
}
impl Map {
    pub fn editor(&mut self, ui: &mut Ui) {
        ui.label("Stack frames move within a file. Image files switch files.");
        ui.add_space(6.);
        egui::Grid::new("input-map")
            .spacing([12., 5.])
            .show(ui, |ui| {
                for title in ["INPUT", "ACTION", "REVERSE"] {
                    ui.small(title);
                }
                ui.end_row();
                for (i, label) in INPUTS.iter().enumerate() {
                    let binding = &mut self.pairs[i];
                    ui.label(*label);
                    egui::ComboBox::from_id_salt(("pair", i))
                        .width(136.)
                        .selected_text(binding.action.label())
                        .show_ui(ui, |ui| {
                            for a in [
                                Action::Smart,
                                Action::Files,
                                Action::Pages,
                                Action::StackOrFiles,
                                Action::Zoom,
                                Action::Rotate,
                                Action::Off,
                            ] {
                                ui.selectable_value(&mut binding.action, a, a.label());
                            }
                        });
                    ui.add_enabled(
                        binding.action != Action::Off,
                        egui::Checkbox::without_text(&mut binding.reverse),
                    );
                    ui.end_row();
                }
                for (i, label) in ["Middle click", "Double click"].iter().enumerate() {
                    ui.label(*label);
                    egui::ComboBox::from_id_salt(("click", i))
                        .width(136.)
                        .selected_text(self.clicks[i].label())
                        .show_ui(ui, |ui| {
                            for a in [
                                Click::Fullscreen,
                                Click::Size,
                                Click::Inspector,
                                Click::Play,
                                Click::PrevFrame,
                                Click::NextFrame,
                                Click::Previous,
                                Click::Next,
                                Click::Off,
                            ] {
                                ui.selectable_value(&mut self.clicks[i], a, a.label());
                            }
                        });
                    ui.end_row();
                }
            });
        ui.add_space(10.);
        ui.small("Stack or files: frames in stacks, files for single images.");
        ui.small("Stack or zoom: step through stacks, zoom single images.");
        ui.add_space(10.);
        ui.horizontal(|ui| {
            if ui
                .button("Stack wheel")
                .on_hover_text("Frames in stacks, files for single images")
                .clicked()
            {
                self.pairs[WHEEL] = Binding {
                    action: Action::StackOrFiles,
                    reverse: false,
                };
            }
            if ui
                .button("File wheel")
                .on_hover_text(if cfg!(target_os = "macos") {
                    "Browse files, ⌘ + wheel to zoom"
                } else {
                    "Browse files, Ctrl + wheel to zoom"
                })
                .clicked()
            {
                self.pairs[WHEEL] = Binding {
                    action: Action::Files,
                    reverse: false,
                };
                self.pairs[CTRL_WHEEL] = Binding {
                    action: Action::Zoom,
                    reverse: false,
                };
            }
            if ui.button("Restore defaults").clicked() {
                *self = Self::default()
            }
        });
    }
    pub fn help(&self, ui: &mut Ui) {
        for (i, b) in self.pairs.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [166., 20.],
                    egui::Label::new(egui::RichText::new(INPUTS[i]).color(crate::ui::accent(ui))),
                );
                ui.label(format!(
                    "{}{}",
                    b.action.label(),
                    if b.reverse { " (reversed)" } else { "" }
                ));
            });
        }
        for (label, c) in ["Middle click", "Double click"].iter().zip(self.clicks) {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [166., 20.],
                    egui::Label::new(egui::RichText::new(*label).color(crate::ui::accent(ui))),
                );
                ui.label(c.label());
            });
        }
    }
}
impl App {
    pub fn wheel_ready(&mut self, index: usize, delta: f32, continuous: bool) -> bool {
        if !cfg!(target_os = "macos")
            || !continuous
            || matches!(
                self.pref.input.pairs[index].resolve(1, self.count).0,
                Action::Zoom
            )
        {
            self.wheel_rest = 0.;
            return true;
        }
        if self.wheel_rest.signum() != delta.signum() {
            self.wheel_rest = 0.;
        }
        self.wheel_rest += delta;
        if self.wheel_rest.abs() < 30. {
            return false;
        }
        self.wheel_rest %= 30.;
        true
    }
    pub fn handle_pair(&mut self, index: usize, d: isize, anchor: Vec2, amount: f32) {
        let (action, d) = self.pref.input.pairs[index].resolve(d, self.count);
        match action {
            Action::Files => self.next_file(d),
            Action::Pages => self.step(d),
            Action::Zoom => self.view.magnify((-d as f32 * amount).exp(), anchor),
            Action::Rotate => self.view.rotate(d > 0),
            _ => {}
        }
    }
    pub fn mapped_keys(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.command || i.modifiers.alt) {
            return;
        }
        for (i, (prev, next)) in KEYS.into_iter().enumerate() {
            let d = ctx
                .input(|input| input.key_pressed(next) as isize - input.key_pressed(prev) as isize);
            if d != 0 {
                self.handle_pair(i + 2, d, Vec2::ZERO, 0.18);
                return;
            }
        }
    }
    pub fn mapped_click(&mut self, index: usize, f: &Frame, sz: Vec2) {
        match self.pref.input.clicks[index] {
            Click::Fullscreen => self.fullscreen(),
            Click::Size => {
                let s = self.view.scale(f, sz);
                if s == 1. {
                    self.view.fit()
                } else {
                    self.view.actual_pixels();
                }
            }
            Click::Inspector => self.inspector ^= true,
            Click::Play => self.toggle_play(),
            Click::Previous => self.next_file(-1),
            Click::Next => self.next_file(1),
            Click::PrevFrame => self.step(-1),
            Click::NextFrame => self.step(1),
            _ => {}
        }
    }
}
