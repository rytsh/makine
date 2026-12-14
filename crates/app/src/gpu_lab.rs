//! A small image program. The host transforms the input; each MATCH dispatch
//! sends two columns (image and all ones) through the simulated MatMul chip.
use makine_lang::{tr, trf};
use makine_sim::Circuit;
use serde::{Deserialize, Serialize};

pub type Image = [u8; 8];

/// Compile the actual gates, including dependencies, even in fast CPU mode.
pub fn compile(progress: &crate::store::Progress) -> Result<Circuit, String> {
    let c = if progress.solved("MatMul") {
        Circuit::compile(&progress.library(false), "MatMul")
    } else {
        Circuit::compile(makine_levels::cost::best_library(), "MatMul")
    }
    .map_err(|e| e.to_string())?;
    if c.input_count() != 2 || c.output_count() != 1 {
        return Err(tr!("MatMul uçları hatalı.", "Invalid MatMul pins.").into());
    }
    Ok(c)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub input: Image,
    pub masks: [Image; 4],
    pub names: [String; 4],
    pub code: String,
}

impl Default for Project {
    fn default() -> Self {
        let masks = [
            [0, 60, 66, 66, 66, 66, 60, 0],
            [129, 66, 36, 24, 24, 36, 66, 129],
            [24, 24, 24, 255, 255, 24, 24, 24],
            [2, 2, 2, 2, 2, 2, 126, 0],
        ];
        Self {
            input: masks[1],
            masks,
            names: ["O", "X", "+", "L"].map(String::from),
            code: "MATCH".into(),
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    Mirror,
    Rotate,
    Invert,
    Shift(i8, i8),
    Row(usize),
}

fn parse(code: &str) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    for (n, line) in code.lines().enumerate() {
        let text = line.split('#').next().unwrap().trim().to_ascii_uppercase();
        if text.is_empty() {
            continue;
        }
        let line = n + 1;
        let error = || {
            trf!(
                "Satır {line}: geçersiz komut veya parametre.",
                "Line {line}: invalid instruction or argument."
            )
        };
        if ops.len() >= 64 || matches!(ops.last(), Some(Op::Row(_))) {
            return Err(tr!(
                "En fazla 64 komut. MATCH en son gelmeli.",
                "Up to 64 commands. MATCH must come last."
            )
            .into());
        }
        let offset = |s: &str| {
            s.parse::<i8>()
                .ok()
                .filter(|n| (-7..=7).contains(n))
                .ok_or_else(error)
        };
        match text.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["MIRROR"] => ops.push(Op::Mirror),
            ["ROT"] => ops.push(Op::Rotate),
            ["INV"] => ops.push(Op::Invert),
            ["SHIFT", x, y] => ops.push(Op::Shift(offset(x)?, offset(y)?)),
            ["MATCH"] => ops.extend((0..8).map(Op::Row)),
            _ => return Err(error()),
        }
    }
    if !matches!(ops.last(), Some(Op::Row(_))) {
        return Err(tr!("Programı MATCH ile bitir.", "End the program with MATCH.").into());
    }
    Ok(ops)
}

pub struct Run {
    ops: Vec<Op>,
    pub pc: usize,
    pub image: Image,
    pub hits: [u32; 4],
    pub sizes: [u32; 4],
    pub trace: Vec<([u64; 2], u64)>,
    pub chip: Circuit,
}

impl Run {
    /// Only embed input data, never precomputed answers. The RISC-V program
    /// dispatches all eight rows again and does its own reduction and display.
    pub fn assembly(&self, masks: &[Image; 4]) -> String {
        use std::fmt::Write;
        let ink: u32 = self.image.iter().map(|b| b.count_ones()).sum();
        let (program, _) = include_str!("../programs/matrix.s")
            .split_once("# WORKSHOP DATA:")
            .expect("matrix.s needs a workshop data section");
        let mut src = program.to_owned();
        writeln!(src, "ink: .word {ink}\nrows:").unwrap();
        for (y, row) in self.image.iter().enumerate() {
            let a = u32::from_le_bytes(masks.map(|m| m[y]));
            writeln!(src, "    .word 0x{a:08x}, 0xff{row:02x}").unwrap();
        }
        src
    }

    pub fn new(project: &Project, chip: Circuit) -> Result<Self, String> {
        Ok(Self {
            ops: parse(&project.code)?,
            pc: 0,
            image: project.input,
            hits: [0; 4],
            sizes: [0; 4],
            trace: Vec::new(),
            chip,
        })
    }

    pub fn done(&self) -> bool {
        self.pc == self.ops.len()
    }

    pub fn step(&mut self, masks: &[Image; 4]) -> Result<(), String> {
        let Some(&op) = self.ops.get(self.pc) else {
            return Ok(());
        };
        let src = self.image;
        match op {
            Op::Mirror => self.image = src.map(u8::reverse_bits),
            Op::Invert => self.image = src.map(|v| !v),
            Op::Rotate => {
                self.image = std::array::from_fn(|y| {
                    (0..8).fold(0, |row, x| row | (((src[7 - x] >> y) & 1) << x))
                });
            }
            Op::Shift(dx, dy) => {
                self.image = std::array::from_fn(|y| {
                    let row = src.get((y as i8 - dy) as usize).copied().unwrap_or(0);
                    if dx < 0 {
                        row >> -dx
                    } else {
                        row << dx
                    }
                });
            }
            Op::Row(y) => {
                let a = u32::from_le_bytes(masks.map(|m| m[y])) as u64;
                let inputs = [a, 0xff00 | src[y] as u64];
                let out = self
                    .chip
                    .eval_values(&inputs)
                    .map_err(|_| tr!("Devre salınıyor.", "Circuit oscillates."))?[0];
                for k in 0..4 {
                    self.hits[k] += ((out >> (4 * k)) & 15) as u32;
                    self.sizes[k] += ((out >> (16 + 4 * k)) & 15) as u32;
                }
                self.trace.push((inputs, out));
            }
        }
        self.pc += 1;
        Ok(())
    }

    /// Sørensen–Dice overlap. Empty drawings and empty slots never win.
    pub fn scores(&self) -> [f32; 4] {
        let ink: u32 = self.image.iter().map(|b| b.count_ones()).sum();
        std::array::from_fn(|k| {
            if ink == 0 || self.sizes[k] == 0 {
                0.0
            } else {
                2.0 * self.hits[k] as f32 / (ink + self.sizes[k]) as f32
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computer::{parse_program, Computer, Engine};
    use crate::store::Progress;
    use makine_rv::emu::Cpu;

    #[test]
    fn transformed_input_and_ties() {
        let mut p = Progress::default();
        p.gpu.input = [1, 0, 0, 0, 0, 0, 0, 128];
        p.gpu.code = "ROT\nMIRROR\nSHIFT 1 1 # clip corner\nMATCH".into();
        p.gpu.masks = [[0, 2, 0, 0, 0, 0, 0, 0]; 4];
        let mut r = Run::new(&p.gpu, compile(&p).unwrap()).unwrap();
        while !r.done() {
            r.step(&p.gpu.masks).unwrap();
        }
        assert_eq!(r.image, p.gpu.masks[0]);
        assert_eq!(r.scores(), [1.; 4]);
        assert_eq!(r.trace[1], ([0x02020202, 0xff02], 0x11111111));
        assert!(parse("SHIFT -8 1\nMATCH").is_err());
        assert!(parse("MATCH\nINV").is_err());
    }

    #[test]
    fn program_runs_on_both_cpu_engines_with_gate_gpu() {
        let mut p = Progress::default();
        for l in makine_levels::levels() {
            p.solutions
                .insert(l.chip.into(), makine_levels::reference::reference(l.chip));
        }
        let mut r = Run::new(&p.gpu, compile(&p).unwrap()).unwrap();
        while !r.done() {
            r.step(&p.gpu.masks).unwrap();
        }
        assert_eq!(r.scores()[1], 1.);
        let src = r.assembly(&p.gpu.masks);
        let (segments, entry) = parse_program("matrix.s", src.as_bytes()).unwrap();
        let standalone = parse_program("matrix.s", include_bytes!("../programs/matrix.s")).unwrap();
        assert_eq!((&segments, entry), (&standalone.0, standalone.1));
        for engine in [
            Engine::Reference(Cpu::new()),
            Computer::circuit_engine(&p.library(true)).unwrap(),
        ] {
            let mut c = Computer::new(engine);
            c.gpu = Some(compile(&p).unwrap());
            c.load_program(segments.clone(), entry).unwrap();
            for _ in 0..40000 {
                if c.machine.frames == 1 {
                    break;
                }
                c.step_n(1).unwrap();
            }
            assert_eq!(c.machine.frames, 1);
            assert_eq!(c.machine.gpu.as_ref().unwrap().count, 8);
            assert!(c.shadow_lost.is_none());
            let expected: String = r
                .scores()
                .iter()
                .enumerate()
                .map(|(i, s)| format!("{}:{:03}%\n", i + 1, (100. * s) as u32))
                .collect();
            assert_eq!(c.machine.console_text(), expected);
            assert_eq!(
                c.machine
                    .framebuffer
                    .iter()
                    .filter(|&&v| v == 0x6eb6e6)
                    .count(),
                200 * 8 + 16 * 9
            );
            c.reset().unwrap();
            assert_eq!(c.machine.gpu.as_ref().unwrap().count, 0);
        }
    }
}
