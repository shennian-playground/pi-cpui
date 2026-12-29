//! Right-panel terminal tab: portable-pty process + vte VT parsing into a
//! cell grid with scrollback (approach after winc-pty: VT parse, screen
//! grid, scrollback; implementation original, GPL code not used).

use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};

#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: u32,
    pub bg: u32,
    pub bold: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { ch: ' ', fg: 0xe8e8e8, bg: 0x1a1a1a, bold: false }
    }
}

const PALETTE: [u32; 16] = [
    0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5,
    0x666666, 0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xffffff,
];

fn color256(n: u8) -> u32 {
    if (n as usize) < 16 {
        return PALETTE[n as usize];
    }
    if n >= 232 {
        let v = 8 + (n - 232) as u32 * 10;
        return (v << 16) | (v << 8) | v;
    }
    let n = n - 16;
    let conv = |v: u8| if v == 0 { 0 } else { 55 + v as u32 * 40 };
    (conv(n / 36) << 16) | (conv((n / 6) % 6) << 8) | conv(n % 6)
}

pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Vec<Cell>>,
    pub scrollback: Vec<Vec<Cell>>,
    pub cx: usize,
    pub cy: usize,
    fg: u32,
    bg: u32,
    bold: bool,
    saved: (usize, usize),
}

impl Grid {
    fn new(cols: usize, rows: usize) -> Self {
        Grid {
            cols,
            rows,
            cells: vec![vec![Cell::default(); cols]; rows],
            scrollback: Vec::new(),
            cx: 0,
            cy: 0,
            fg: 0xe8e8e8,
            bg: 0x1a1a1a,
            bold: false,
            saved: (0, 0),
        }
    }
    fn blank(&self) -> Cell {
        Cell { ch: ' ', fg: self.fg, bg: self.bg, bold: false }
    }
    fn scroll_up(&mut self, n: usize) {
        for _ in 0..n.min(self.rows) {
            let row = self.cells.remove(0);
            self.scrollback.push(row);
            if self.scrollback.len() > 2000 {
                self.scrollback.remove(0);
            }
            self.cells.push(vec![self.blank(); self.cols]);
        }
    }
    fn newline(&mut self) {
        if self.cy + 1 >= self.rows {
            self.scroll_up(1);
        } else {
            self.cy += 1;
        }
    }
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        let mut cells = vec![vec![Cell::default(); cols]; rows];
        for (y, row) in self.cells.iter().enumerate().take(rows) {
            for (x, cell) in row.iter().enumerate().take(cols) {
                cells[y][x] = *cell;
            }
        }
        self.cells = cells;
        self.cols = cols;
        self.rows = rows;
        self.cx = self.cx.min(cols.saturating_sub(1));
        self.cy = self.cy.min(rows.saturating_sub(1));
    }
}

impl vte::Perform for Grid {
    fn print(&mut self, ch: char) {
        if self.cx >= self.cols {
            self.cx = 0;
            self.newline();
        }
        let cell = Cell { ch, fg: self.fg, bg: self.bg, bold: self.bold };
        self.cells[self.cy][self.cx] = cell;
        self.cx += 1;
    }
    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' | 0x0b | 0x0c => self.newline(),
            b'\r' => self.cx = 0,
            b'\t' => self.cx = ((self.cx / 8) + 1) * 8,
            0x08 => self.cx = self.cx.saturating_sub(1),
            _ => {}
        }
        self.cx = self.cx.min(self.cols.saturating_sub(1).max(0));
        if byte == b'\t' && self.cx >= self.cols {
            self.cx = self.cols - 1;
        }
    }
    fn csi_dispatch(&mut self, params: &vte::Params, _intermediates: &[u8], _ignore: bool, action: char) {
        let ps: Vec<i64> = params.iter().map(|p| p.first().copied().unwrap_or(0) as i64).collect();
        let p = |i: usize, def: i64| -> i64 {
            ps.get(i).copied().filter(|v| *v != 0).unwrap_or(def)
        };
        match action {
            'A' => self.cy = self.cy.saturating_sub(p(0, 1) as usize),
            'B' => self.cy = (self.cy + p(0, 1) as usize).min(self.rows - 1),
            'C' => self.cx = (self.cx + p(0, 1) as usize).min(self.cols - 1),
            'D' => self.cx = self.cx.saturating_sub(p(0, 1) as usize),
            'E' => {
                self.cy = (self.cy + p(0, 1) as usize).min(self.rows - 1);
                self.cx = 0;
            }
            'F' => {
                self.cy = self.cy.saturating_sub(p(0, 1) as usize);
                self.cx = 0;
            }
            'G' => self.cx = (p(0, 1) as usize).saturating_sub(1).min(self.cols - 1),
            'd' => self.cy = (p(0, 1) as usize).saturating_sub(1).min(self.rows - 1),
            'H' | 'f' => {
                self.cy = (p(0, 1) as usize).saturating_sub(1).min(self.rows - 1);
                self.cx = (p(1, 1) as usize).saturating_sub(1).min(self.cols - 1);
            }
            'J' => match ps.first().copied().unwrap_or(0) {
                0 => {
                    for x in self.cx..self.cols {
                        self.cells[self.cy][x] = self.blank();
                    }
                    for y in self.cy + 1..self.rows {
                        self.cells[y] = vec![self.blank(); self.cols];
                    }
                }
                1 => {
                    for y in 0..self.cy {
                        self.cells[y] = vec![self.blank(); self.cols];
                    }
                    for x in 0..=self.cx.min(self.cols - 1) {
                        self.cells[self.cy][x] = self.blank();
                    }
                }
                _ => {
                    self.cells = vec![vec![self.blank(); self.cols]; self.rows];
                }
            },
            'K' => match ps.first().copied().unwrap_or(0) {
                0 => {
                    for x in self.cx..self.cols {
                        self.cells[self.cy][x] = self.blank();
                    }
                }
                1 => {
                    for x in 0..=self.cx.min(self.cols - 1) {
                        self.cells[self.cy][x] = self.blank();
                    }
                }
                _ => self.cells[self.cy] = vec![self.blank(); self.cols],
            },
            'S' => self.scroll_up(p(0, 1) as usize),
            'm' => {
                if ps.is_empty() {
                    self.fg = 0xe8e8e8;
                    self.bg = 0x1a1a1a;
                    self.bold = false;
                }
                let mut i = 0;
                while i < ps.len() {
                    match ps[i] {
                        0 => {
                            self.fg = 0xe8e8e8;
                            self.bg = 0x1a1a1a;
                            self.bold = false;
                        }
                        1 => self.bold = true,
                        22 => self.bold = false,
                        30..=37 => self.fg = PALETTE[(ps[i] - 30) as usize],
                        38 => {
                            if ps.get(i + 1) == Some(&5) {
                                if let Some(n) = ps.get(i + 2) {
                                    self.fg = color256(*n as u8);
                                }
                                i += 2;
                            } else if ps.get(i + 1) == Some(&2) {
                                let (r, g, b) = (
                                    ps.get(i + 2).copied().unwrap_or(0) as u32,
                                    ps.get(i + 3).copied().unwrap_or(0) as u32,
                                    ps.get(i + 4).copied().unwrap_or(0) as u32,
                                );
                                self.fg = (r << 16) | (g << 8) | b;
                                i += 4;
                            }
                        }
                        39 => self.fg = 0xe8e8e8,
                        40..=47 => self.bg = PALETTE[(ps[i] - 40) as usize],
                        48 => {
                            if ps.get(i + 1) == Some(&5) {
                                if let Some(n) = ps.get(i + 2) {
                                    self.bg = color256(*n as u8);
                                }
                                i += 2;
                            } else if ps.get(i + 1) == Some(&2) {
                                let (r, g, b) = (
                                    ps.get(i + 2).copied().unwrap_or(0) as u32,
                                    ps.get(i + 3).copied().unwrap_or(0) as u32,
                                    ps.get(i + 4).copied().unwrap_or(0) as u32,
                                );
                                self.bg = (r << 16) | (g << 8) | b;
                                i += 4;
                            }
                        }
                        49 => self.bg = 0x1a1a1a,
                        90..=97 => self.fg = PALETTE[(ps[i] - 90 + 8) as usize],
                        100..=107 => self.bg = PALETTE[(ps[i] - 100 + 8) as usize],
                        _ => {}
                    }
                    i += 1;
                }
            }
            's' => self.saved = (self.cx, self.cy),
            'u' => {
                self.cx = self.saved.0.min(self.cols - 1);
                self.cy = self.saved.1.min(self.rows - 1);
            }
            _ => {}
        }
    }
    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, byte: u8) {
        match byte {
            b'M' => self.cy = self.cy.saturating_sub(1),
            b'D' => self.newline(),
            b'E' => {
                self.cx = 0;
                self.newline();
            }
            b'7' => self.saved = (self.cx, self.cy),
            b'8' => {
                self.cx = self.saved.0.min(self.cols - 1);
                self.cy = self.saved.1.min(self.rows - 1);
            }
            _ => {}
        }
    }
}

pub struct Terminal {
    pub id: String,
    pub cwd: String,
    pub grid: Grid,
    parser: vte::Parser,
    writer: Box<dyn Write + Send>,
    master: Box<dyn portable_pty::MasterPty + Send>,
    rx: Receiver<Vec<u8>>,
    pub exited: bool,
}

impl Terminal {
    pub fn spawn(id: String, cwd: String, cols: u16, rows: u16) -> Result<Terminal, String> {
        let pty = portable_pty::native_pty_system();
        let pair = pty
            .openpty(portable_pty::PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| e.to_string())?;
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let mut cmd = portable_pty::CommandBuilder::new(&shell);
        cmd.cwd(&cwd);
        cmd.env("TERM", "xterm-256color");
        let mut child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let (tx, rx) = channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
            let _ = child.wait();
        });
        Ok(Terminal {
            id,
            cwd,
            grid: Grid::new(cols as usize, rows as usize),
            parser: vte::Parser::new(),
            writer,
            master: pair.master,
            rx,
            exited: false,
        })
    }
    /// Drain pending output into the grid. Returns true if anything arrived.
    pub fn pump(&mut self) -> bool {
        let mut any = false;
        while let Ok(bytes) = self.rx.try_recv() {
            any = true;
            self.parser.advance(&mut self.grid, &bytes);
        }
        any
    }
    pub fn write(&mut self, bytes: &[u8]) {
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }
    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols as usize != self.grid.cols || rows as usize != self.grid.rows {
            let _ = self.master.resize(portable_pty::PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
            self.grid.resize(cols as usize, rows as usize);
        }
    }
}
