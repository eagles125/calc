use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060.0, 760.0])
            .with_min_inner_size([860.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "程序员计算器",
        options,
        Box::new(|_cc| Box::<CalcApp>::default()),
    )
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Base {
    Hex,
    Dec,
    Oct,
    Bin,
}

impl Default for Base {
    fn default() -> Self {
        Base::Dec
    }
}


impl Base {
    fn radix(self) -> u32 {
        match self {
            Base::Hex => 16,
            Base::Dec => 10,
            Base::Oct => 8,
            Base::Bin => 2,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Base::Hex => "HEX",
            Base::Dec => "DEC",
            Base::Oct => "OCT",
            Base::Bin => "BIN",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Width {
    Qword,
    Dword,
    Word,
    Byte,
}

impl Default for Width {
    fn default() -> Self {
        Width::Qword
    }
}


impl Width {
    fn bits(self) -> u32 {
        match self {
            Width::Qword => 64,
            Width::Dword => 32,
            Width::Word => 16,
            Width::Byte => 8,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Width::Qword => "QWORD",
            Width::Dword => "DWORD",
            Width::Word => "WORD",
            Width::Byte => "BYTE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
}

#[derive(Default)]
struct CalcApp {
    input: String,
    base: Base,
    width: Width,
    acc: u64,
    pending: Option<Op>,
    last_was_equals: bool,
}

impl CalcApp {
    fn mask(&self) -> u64 {
        let bits = self.width.bits();
        if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        }
    }

    fn parse_input(&self) -> u64 {
        if self.input.is_empty() {
            return 0;
        }
        u64::from_str_radix(&self.input, self.base.radix()).unwrap_or(0) & self.mask()
    }

    fn current_value(&self) -> u64 {
        if self.input.is_empty() {
            self.acc
        } else {
            self.parse_input()
        }
    }

    fn format_raw(&self, value: u64) -> String {
        match self.base {
            Base::Hex => format!("{:X}", value),
            Base::Dec => value.to_string(),
            Base::Oct => format!("{:o}", value),
            Base::Bin => format!("{:b}", value),
        }
    }

    fn format_display(&self, value: u64, base: Base) -> String {
        match base {
            Base::Hex => format!("{:X}", value),
            Base::Dec => group_by(value.to_string(), 3, ','),
            Base::Oct => format!("{:o}", value),
            Base::Bin => group_by(format!("{:b}", value), 4, ' '),
        }
    }

    fn set_input_from_value(&mut self, value: u64) {
        let masked = value & self.mask();
        self.input = self.format_raw(masked);
    }



    fn push_digit(&mut self, ch: char) {
        if self.last_was_equals {
            self.input.clear();
            self.acc = 0;
            self.pending = None;
            self.last_was_equals = false;
        }
        if self.input == "0" {
            self.input.clear();
        }
        self.input.push(ch);
        let _ = self.parse_input();
    }

    fn backspace(&mut self) {
        self.input.pop();
    }

    fn clear_entry(&mut self) {
        self.input.clear();
    }

    fn apply_pending(&mut self, rhs: u64) {
        let masked_rhs = rhs & self.mask();
        let result = if let Some(op) = self.pending {
            compute(self.acc, masked_rhs, op, self.width)
        } else {
            masked_rhs
        };
        self.acc = result & self.mask();
    }

    fn press_op(&mut self, op: Op) {
        let rhs = self.parse_input();
        self.apply_pending(rhs);
        self.pending = Some(op);
        self.input.clear();
        self.last_was_equals = false;
    }

    fn equals(&mut self) {
        if self.pending.is_none() {
            return;
        }
        let rhs = self.parse_input();
        self.apply_pending(rhs);
        self.pending = None;
        self.set_input_from_value(self.acc);
        self.last_was_equals = true;
    }

    fn unary_not(&mut self) {
        let value = self.current_value();
        let result = (!value) & self.mask();
        self.set_input_from_value(result);
        self.acc = result;
        self.pending = None;
        self.last_was_equals = false;
    }

    fn toggle_sign(&mut self) {
        let value = self.current_value() & self.mask();
        let result = (!value).wrapping_add(1) & self.mask();
        self.set_input_from_value(result);
        self.acc = result;
        self.pending = None;
        self.last_was_equals = false;
    }


    fn set_base(&mut self, base: Base) {
        if self.base == base {
            return;
        }
        let value = self.parse_input();
        self.base = base;
        self.set_input_from_value(value);
    }

    fn set_width(&mut self, width: Width) {
        if self.width == width {
            return;
        }
        let value = self.current_value() & width_mask(width);
        self.width = width;
        self.acc = value & self.mask();
        self.set_input_from_value(value);
    }

    fn sanitize_input_for_current_base(&mut self) {
        self.input = sanitize_input(&self.input, self.base, self.width);
    }
}


impl eframe::App for CalcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::light();
        style.spacing.item_spacing = egui::vec2(4.0, 4.0);
        style.spacing.button_padding = egui::vec2(10.0, 8.0);
        ctx.set_style(style);

        egui::TopBottomPanel::top("header")
            .exact_height(210.0)
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(250, 250, 250)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("☰  程序员").size(24.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(self.width.label());
                    });
                });

                let mut edit_input = self.input.clone();
                let edit = egui::TextEdit::singleline(&mut edit_input)
                    .font(egui::TextStyle::Heading)
                    .hint_text("0")
                    .desired_width(f32::INFINITY);
                if ui.add_sized([ui.available_width(), 40.0], edit).changed() {
                    self.input = sanitize_input(&edit_input, self.base, self.width);
                    self.last_was_equals = false;
                }

                self.sanitize_input_for_current_base();
                let now_value = self.current_value() & self.mask();
                let display = self.format_display(now_value, self.base);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(display).size(38.0).strong());
                });

                for base in [Base::Hex, Base::Dec, Base::Oct, Base::Bin] {
                    let line_value = self.format_display(now_value, base);
                    let selected = self.base == base;
                    let label = format!("{}    {}", base.label(), line_value);
                    ui.horizontal(|ui| {
                        if selected {
                            ui.colored_label(egui::Color32::from_rgb(0, 120, 215), "▌");
                        } else {
                            ui.label(" ");
                        }
                        if ui.selectable_label(selected, label).clicked() {
                            self.set_base(base);
                            self.sanitize_input_for_current_base();
                        }
                    });
                }
            });

        egui::TopBottomPanel::top("mode_bar")
            .exact_height(52.0)
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(250, 250, 250)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("◫");
                    ui.label("◌");
                    ui.add_space(8.0);
                    ui.label("按位");
                    ui.label("∨");
                    ui.add_space(10.0);
                    ui.label("位移位");
                    ui.label("∨");
                    ui.add_space(16.0);
                    for width in [Width::Qword, Width::Dword, Width::Word, Width::Byte] {
                        let selected = self.width == width;
                        if ui.selectable_label(selected, width.label()).clicked() {
                            self.set_width(width);
                            self.sanitize_input_for_current_base();
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label("MS");
                    });
                });
                ui.separator();
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(250, 250, 250)))
            .show(ctx, |ui| {
                let cols = 5.0;
                let bw = ((ui.available_width() - (cols - 1.0) * 4.0) / cols).max(72.0);
                let bh = ((ui.available_height() - 5.0 * 4.0) / 6.0).clamp(30.0, 62.0);

                let rows = [
                    ["A", "<<", ">>", "CE", "⌫"],
                    ["B", "(", ")", "%", "÷"],
                    ["C", "7", "8", "9", "×"],
                    ["D", "4", "5", "6", "−"],
                    ["E", "1", "2", "3", "+"],
                    ["F", "+/-", "0", ".", "="],
                ];

                egui::Grid::new("calc-grid")
                    .num_columns(5)
                    .spacing([4.0, 4.0])
                    .show(ui, |ui| {
                        for row in rows {
                            for label in row {
                                let enabled = match label {
                                    "A" | "B" | "C" | "D" | "E" | "F" => self.base == Base::Hex,
                                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                                        is_digit_allowed(label.chars().next().unwrap(), self.base)
                                    }
                                    "(" | ")" | "." => false,
                                    _ => true,
                                };

                                let mut text = egui::RichText::new(label).size(20.0);
                                if label == "=" {
                                    text = text.color(egui::Color32::WHITE);
                                }

                                let mut button = egui::Button::new(text).min_size(egui::vec2(bw, bh));
                                if label == "=" {
                                    button = button.fill(egui::Color32::from_rgb(0, 95, 184));
                                }

                                if ui.add_enabled(enabled, button).clicked() {
                                    match label {
                                        "A" | "B" | "C" | "D" | "E" | "F" | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                                            let ch = label.chars().next().unwrap();
                                            self.push_digit(ch);
                                        }
                                        "<<" => self.press_op(Op::Shl),
                                        ">>" => self.press_op(Op::Shr),
                                        "CE" => self.clear_entry(),
                                        "⌫" => self.backspace(),
                                        "%" => self.press_op(Op::Mod),
                                        "÷" => self.press_op(Op::Div),
                                        "×" => self.press_op(Op::Mul),
                                        "−" => self.press_op(Op::Sub),
                                        "+" => self.press_op(Op::Add),
                                        "=" => self.equals(),
                                        "+/-" => self.toggle_sign(),
                                        _ => {}
                                    }
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
    }
}






fn compute(lhs: u64, rhs: u64, op: Op, width: Width) -> u64 {
    let bits = width.bits();
    let mask = width_mask(width);
    match op {
        Op::Add => lhs.wrapping_add(rhs) & mask,
        Op::Sub => lhs.wrapping_sub(rhs) & mask,
        Op::Mul => lhs.wrapping_mul(rhs) & mask,
        Op::Div => {
            if rhs == 0 {
                0
            } else {
                lhs / rhs
            }
        }
        Op::Mod => {
            if rhs == 0 {
                0
            } else {
                lhs % rhs
            }
        }
        Op::And => lhs & rhs,
        Op::Or => lhs | rhs,
        Op::Xor => lhs ^ rhs,
        Op::Shl => {
            let shift = (rhs as u32).min(bits - 1);
            (lhs << shift) & mask
        }
        Op::Shr => {
            let shift = (rhs as u32).min(bits - 1);
            (lhs >> shift) & mask
        }
    }
}

fn width_mask(width: Width) -> u64 {
    let bits = width.bits();
    if bits == 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

fn group_by(mut input: String, group: usize, sep: char) -> String {
    if input.len() <= group {
        return input;
    }
    let mut out = String::new();
    let mut count = 0;
    while let Some(ch) = input.pop() {
        if count > 0 && count % group == 0 {
            out.push(sep);
        }
        out.push(ch);
        count += 1;
    }
    out.chars().rev().collect()
}

fn sanitize_input(input: &str, base: Base, width: Width) -> String {
    let max_len = match (base, width) {
        (Base::Hex, Width::Qword) => 16,
        (Base::Hex, Width::Dword) => 8,
        (Base::Hex, Width::Word) => 4,
        (Base::Hex, Width::Byte) => 2,
        (Base::Dec, Width::Qword) => 20,
        (Base::Dec, Width::Dword) => 10,
        (Base::Dec, Width::Word) => 5,
        (Base::Dec, Width::Byte) => 3,
        (Base::Oct, Width::Qword) => 22,
        (Base::Oct, Width::Dword) => 11,
        (Base::Oct, Width::Word) => 6,
        (Base::Oct, Width::Byte) => 3,
        (Base::Bin, Width::Qword) => 64,
        (Base::Bin, Width::Dword) => 32,
        (Base::Bin, Width::Word) => 16,
        (Base::Bin, Width::Byte) => 8,
    };

    input
        .chars()
        .filter_map(|ch| {
            let up = ch.to_ascii_uppercase();
            if is_digit_allowed(up, base) {
                Some(up)
            } else {
                None
            }
        })
        .take(max_len)
        .collect()
}

fn is_digit_allowed(ch: char, base: Base) -> bool {
    match base {
        Base::Hex => ch.is_ascii_hexdigit(),
        Base::Dec => ch.is_ascii_digit(),
        Base::Oct => ch >= '0' && ch <= '7',
        Base::Bin => ch == '0' || ch == '1',
    }
}

