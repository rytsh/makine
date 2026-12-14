use super::{App, Target, View};
use crate::gpu_lab::{self, Image, Run};
use crate::theme;
use egui::{vec2, Color32, RichText, Ui};
use makine_lang::{tr, trf};

const COLORS: [Color32; 4] = [theme::COPPER_BRIGHT, theme::BUS, theme::GOOD, theme::WARN];

#[derive(Default)]
pub(super) struct Lab {
    pub(super) launched: bool,
    open: bool,
    run: Option<Run>,
    error: Option<String>,
    erase: bool,
    revision: u64,
}

fn grid(ui: &mut Ui, image: &Image, cell: f32, color: Color32, edit: bool) -> Option<(usize, u8)> {
    let sense = if edit {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(cell * 8.), sense);
    for (y, row) in image.iter().enumerate() {
        for x in 0..8 {
            let pos = rect.min + vec2(x as f32, y as f32) * cell;
            let fill = if row & (1 << x) != 0 {
                color
            } else {
                theme::RAISED
            };
            ui.painter().rect_filled(
                egui::Rect::from_min_size(pos, egui::Vec2::splat(cell - 1.)),
                1.,
                fill,
            );
        }
    }
    if edit && (response.is_pointer_button_down_on() || response.clicked()) {
        let pos = (response.interact_pointer_pos()? - rect.min) / cell;
        if (0.0..8.).contains(&pos.x) && (0.0..8.).contains(&pos.y) {
            return Some((pos.y as usize, 1 << pos.x as usize));
        }
    }
    None
}

impl App {
    pub(super) fn gpu_button(&mut self, ui: &mut Ui) {
        if ui.button(tr!("GPU atölyesi", "GPU workshop")).clicked() {
            self.gpu.open = true;
        }
    }

    fn dispatch(&mut self, single: bool) -> Result<(), String> {
        if self.gpu.run.as_ref().is_none_or(Run::done) {
            let chip = gpu_lab::compile(&self.progress)?;
            self.gpu.run = Some(Run::new(&self.progress.gpu, chip)?);
            self.gpu.revision = self.library_revision;
        }
        let run = self.gpu.run.as_mut().unwrap();
        loop {
            run.step(&self.progress.gpu.masks)?;
            if single || run.done() {
                return Ok(());
            }
        }
    }

    pub(super) fn gpu_window(&mut self, ctx: &egui::Context) {
        let mut open = self.gpu.open;
        if !open {
            return;
        }
        let mut launch = None;
        let mut load = None;
        egui::Window::new(tr!("GPU atölyesi", "GPU workshop"))
            .id(egui::Id::unique("gpu-workshop"))
            .open(&mut open)
            .default_width(560.)
            .default_height(720.)
            .scroll([true, true])
            .show(ctx, |ui| {
                ui.set_width(550.);
                ui.strong(if self.progress.solved("MatMul") {
                    tr!("MatMul · Testi geçen kendi devren", "MatMul · Your last passing circuit")
                } else {
                    tr!("MatMul · Örnek devre", "MatMul · Example circuit")
                });
                ui.label(tr!("Çiz, dört yuvaya örnek kaydet, sonra yeni bir çizimi karşılaştır.",
                    "Draw and save examples in the four slots, then compare a new drawing."));
                let before = self.progress.gpu.clone();
                let p = &mut self.progress.gpu;
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(160.);
                        ui.label(tr!("Giriş · 8×8", "Input · 8×8"));
                        if let Some((y, bit)) = grid(ui, &p.input, 20., theme::SIGNAL, true) {
                            if self.gpu.erase { p.input[y] &= !bit; } else { p.input[y] |= bit; }
                        }
                        ui.horizontal(|ui| {
                            ui.toggle_value(&mut self.gpu.erase, tr!("Silgi", "Eraser"));
                            if ui.button(tr!("Temizle", "Clear")).clicked() { p.input = [0; 8]; }
                        });
                    });
                    ui.vertical(|ui| {
                        ui.set_width(190.);
                        ui.label(tr!("Program", "Program"));
                        ui.add(egui::TextEdit::multiline(&mut p.code).code_editor().desired_rows(5).desired_width(175.).char_limit(2048));
                        ui.collapsing(tr!("Komutlar", "Commands"), |ui| {
                            ui.label(tr!("Her satıra bir komut. Ön işlemler ana bilgisayarda, MATCH devrede çalışır.",
                                "One command per line. The host preprocesses; MATCH runs on the circuit."));
                            ui.monospace(tr!("ROT     saat yönünde 90°\nMIRROR  yatay çevir\nINV     bitleri tersle\nSHIFT 1 -2  sağa 1, yukarı 2\nMATCH   8 satırı işle",
                                "ROT     clockwise 90°\nMIRROR  flip horizontally\nINV     invert bits\nSHIFT 1 -2  right 1, up 2\nMATCH   process 8 rows"));
                        });
                    });
                    ui.vertical(|ui| {
                        ui.label(tr!("İşlenen görüntü", "Working image"));
                        let img = self.gpu.run.as_ref().map_or(&p.input, |r| &r.image);
                        grid(ui, img, 18., theme::BUS, false);
                    });
                });
                ui.separator();
                ui.horizontal_top(|ui| {
                    for (k, color) in COLORS.iter().enumerate() {
                        ui.push_id(k, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(123.);
                                ui.horizontal(|ui| {
                                    ui.colored_label(*color, format!("{}.", k+1));
                                    ui.add(egui::TextEdit::singleline(&mut p.names[k]).desired_width(84.).char_limit(16));
                                });
                                grid(ui, &p.masks[k], 12., *color, false);
                                ui.horizontal(|ui| {
                                    if ui.button(tr!("Al", "Load")).clicked() { p.input = p.masks[k]; }
                                    if ui.button(tr!("Kaydet", "Save")).on_hover_text(tr!("Çizimi bu yuvaya yaz", "Replace this slot with the drawing")).clicked() { p.masks[k] = p.input; }
                                });
                            });
                        });
                    }
                });
                if *p != before || self.gpu.revision != self.library_revision {
                    self.gpu.run = None;
                    self.gpu.error = None;
                    self.gpu.revision = self.library_revision;
                    if *p != before { self.save_soon(); }
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let run = ui.button(tr!("Çalıştır", "Run")).clicked();
                    let step = ui.button(tr!("Tek adım", "Step")).clicked();
                    if run || step {
                        self.gpu.error = self.dispatch(step).err();
                    }
                    if ui.button(tr!("Başa dön", "Rewind")).clicked() {
                        self.gpu.run = None;
                        self.gpu.error = None;
                    }
                    if let Some(r) = &self.gpu.run {
                        ui.weak(trf!("Adım {} · {}/8 satır · {} NAND", "Step {} · {}/8 rows · {} NAND", r.pc, r.trace.len(), r.chip.gate_count()));
                    }
                });
                if let Some(e) = &self.gpu.error { ui.colored_label(theme::BAD, e); }
                let Some(r) = &self.gpu.run else { return };
                let p = &self.progress.gpu;
                if r.done() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr!("CPU + GPU ile çalıştır", "Run on CPU + GPU")).clicked() {
                            launch = Some(r.assembly(&p.masks));
                        }
                        if ui.button(tr!("RISC-V kodunu kopyala", "Copy RISC-V source")).clicked() {
                            ctx.copy_text(r.assembly(&p.masks));
                        }
                        ui.weak(if self.turbo || !self.progress.solved("Cpu") {
                            tr!("CPU: RISC-V emülatörü", "CPU: RISC-V emulator")
                        } else {
                            tr!("CPU: kendi RISC-V işlemcin", "CPU: your RISC-V processor")
                        });
                    });
                    let scores = r.scores();
                    let best = scores.into_iter().fold(0., f32::max);
                    for (k, score) in scores.iter().enumerate() {
                        let name = &p.names[k];
                        let text = format!("{}. {name}   {:.1}%   ({}/{})", k+1, 100.*score, r.hits[k], r.sizes[k]);
                        ui.add(egui::ProgressBar::new(*score).fill(COLORS[k].gamma_multiply(0.55)).text(RichText::new(text).strong()));
                    }
                    ui.label(tr!("Benzerlik = 2 × ortak piksel / (çizim + şablon). Parantez: ortak / şablon.",
                        "Similarity = 2 × shared pixels / (drawing + template). In brackets: shared / template."));
                    if best == 0. {
                        ui.strong(tr!("Ortak piksel yok.", "No shared pixels."));
                    } else {
                        let names = (0..4).filter(|&k| scores[k] == best).map(|k| format!("{}. {}", k+1, p.names[k])).collect::<Vec<_>>().join(", ");
                        ui.strong(trf!("En yakın: {names}", "Closest: {names}"));
                    }
                }
                if !r.trace.is_empty() {
                    ui.monospace(" #    A         B      OUT");
                    for (y, (inputs, out)) in r.trace.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.monospace(format!(" {y}    {:08X}  {:04X}   {out:08X}", inputs[0], inputs[1]));
                            if matches!(self.target, Target::Level(l) if matches!(l.chip, "Dot8" | "MatVec4" | "MatMul")) && self.view == View::Editor
                                && ui.button(tr!("Devreye yükle", "Load into circuit")).clicked() {
                                load = Some(match self.level.chip {
                                    "Dot8" => [inputs[0] & 255, inputs[1] & 255],
                                    "MatVec4" => [inputs[0], inputs[1] & 255],
                                    _ => *inputs,
                                });
                            }
                        });
                    }
                }
            });
        if let Some(inputs) = load {
            self.inputs = inputs.to_vec();
            self.run();
            open = false;
        }
        if let Some(src) = launch {
            if self.load_program("matrix.s", src.as_bytes()) {
                self.gpu.launched = true;
                self.view = View::Computer;
                open = false;
            }
        }
        self.gpu.open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn turbo_switch_reboots_the_loaded_image_and_preserves_gpu() {
        let mut p = crate::store::Progress::default();
        for l in makine_levels::levels() {
            p.solutions
                .insert(l.chip.into(), makine_levels::reference::reference(l.chip));
        }
        let mut app = App::new(p, None);
        let image = makine_rv::asm::assemble(
            "li t0, 0x10000020\nli t1, 0xFF070301\nsw t1, 0(t0)\nli t1, 0xFF01\nsw t1, 4(t0)\nlw a0, 8(t0)\nebreak",
        )
        .unwrap();
        let mut c = app.new_computer(crate::computer::Engine::Reference(
            makine_rv::emu::Cpu::new(),
        ));
        // As with an ELF file, the active image has no saved assembly source.
        c.load_program(vec![(0, image.bytes)], 0).unwrap();
        app.computer = Some(c);
        app.turbo = true;
        for turbo in [false, true] {
            app.set_turbo(turbo);
            let c = app.computer.as_mut().unwrap();
            assert_eq!(
                matches!(c.engine, crate::computer::Engine::Reference(_)),
                turbo
            );
            assert_eq!(c.machine.gpu.as_ref().unwrap().count, 0);
            for _ in 0..10 {
                if c.machine.peek_ram(c.pc()) == makine_rv::isa::EBREAK {
                    break;
                }
                c.step_n(1).unwrap();
            }
            assert_eq!(c.registers().unwrap()[10], 0x83211111);
            assert_eq!(c.machine.gpu.as_ref().unwrap().count, 1);
        }
        let c = app.computer.as_mut().unwrap();
        c.load_program(vec![(4, vec![0; 4])], 4).unwrap();
        app.set_turbo(false);
        assert!(app.turbo && app.status.is_some());
        assert_eq!(app.computer.as_ref().unwrap().pc(), 4);
    }

    #[test]
    fn workshop_to_computer_from_fresh_profile() {
        let mut app = App::new(crate::store::Progress::default(), None);
        app.progress.guide_done = true;
        app.view = View::Home;
        let app = Rc::new(RefCell::new(app));
        let a = app.clone();
        let mut h = egui_kittest::Harness::builder()
            .with_size(vec2(1280., 900.))
            .build_ui(move |ui| a.borrow_mut().ui(ui));
        h.run_steps(3);
        h.get_by_label("GPU atölyesi").click();
        h.run_steps(5);
        h.get_by_label("Tek adım").click();
        h.run_steps(3);
        assert_eq!(app.borrow().gpu.run.as_ref().unwrap().trace.len(), 1);
        h.get_by_label("Çalıştır").click();
        h.run_steps(3);
        h.get_by_label("CPU + GPU ile çalıştır").click();
        h.run_steps(4);
        let app = app.borrow();
        assert!(app.view == View::Computer);
        assert_eq!(app.computer.as_ref().unwrap().machine.frames, 1);
        assert!(app.progress.solutions.is_empty());
    }
}
