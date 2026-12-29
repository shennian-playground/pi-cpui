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
    pub italic: bool,
    pub underline: bool,
    pub wide_spacer: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { ch: ' ', fg: 0xe8e8e8, bg: 0x1a1a1a, bold: false, italic: false, underline: false, wide_spacer: false }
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
    pub wrapped: Vec<bool>,
    pub scrollback: Vec<Vec<Cell>>,
    pub scrollback_wrapped: Vec<bool>,
    pub clipboard: Option<String>,
    pub cx: usize,
    pub cy: usize,
    fg: u32,
    bg: u32,
    bold: bool,
    italic: bool,
    underline: bool,
    reverse: bool,
    saved: (usize, usize),
    pub alt: bool,
    main_cells: Vec<Vec<Cell>>,
    main_cursor: (usize, usize),
    pub cursor_visible: bool,
    pub app_cursor: bool,
    pub bracketed_paste: bool,
    pub mouse: bool,
    insert_mode: bool,
    scroll_top: usize,
    scroll_bottom: usize,
    pub title: String,
    pub responses: Vec<u8>,
    last_char: char,
}

impl Grid {
    fn new(cols: usize, rows: usize) -> Self {
        Grid {
            cols,
            rows,
            cells: vec![vec![Cell::default(); cols]; rows],
            wrapped: vec![false; rows],
            scrollback: Vec::new(),
            scrollback_wrapped: Vec::new(),
            clipboard: None,
            cx: 0,
            cy: 0,
            fg: 0xe8e8e8,
            bg: 0x1a1a1a,
            bold: false,
            italic: false,
            underline: false,
            reverse: false,
            saved: (0, 0),
            alt: false,
            main_cells: Vec::new(),
            main_cursor: (0, 0),
            cursor_visible: true,
            app_cursor: false,
            bracketed_paste: false,
            mouse: false,
            insert_mode: false,
            scroll_top: 0,
            scroll_bottom: rows.saturating_sub(1),
            title: String::new(),
            responses: Vec::new(),
            last_char: ' ',
        }
    }
    fn blank(&self) -> Cell {
        Cell { ch: ' ', fg: self.fg, bg: self.bg, bold: false, italic: false, underline: false, wide_spacer: false }
    }
    fn scroll_up(&mut self, n: usize) {
        let (top, bottom) = (self.scroll_top, self.scroll_bottom.min(self.rows - 1));
        for _ in 0..n.min(bottom + 1 - top) {
            let row = self.cells.remove(top);
            let wrapped = self.wrapped.remove(top);
            if top == 0 && !self.alt {
                self.scrollback.push(row);
                self.scrollback_wrapped.push(wrapped);
                if self.scrollback.len() > 2000 {
                    self.scrollback.remove(0);
                    self.scrollback_wrapped.remove(0);
                }
            }
            self.cells.insert(bottom, vec![self.blank(); self.cols]);
            self.wrapped.insert(bottom, false);
        }
    }
    fn scroll_down(&mut self, n: usize) {
        let (top, bottom) = (self.scroll_top, self.scroll_bottom.min(self.rows - 1));
        for _ in 0..n.min(bottom + 1 - top) {
            self.cells.remove(bottom);
            self.wrapped.remove(bottom);
            self.cells.insert(top, vec![self.blank(); self.cols]);
            self.wrapped.insert(top, false);
        }
    }
    fn set_alternate(&mut self, on: bool, save_cursor: bool, clear: bool) {
        if on == self.alt {
            return;
        }
        if on {
            if save_cursor {
                self.main_cursor = (self.cx, self.cy);
            }
            self.main_cells = std::mem::replace(
                &mut self.cells,
                vec![vec![Cell::default(); self.cols]; self.rows],
            );
            self.alt = true;
            self.wrapped = vec![false; self.rows];
            if clear {
                self.cx = 0;
                self.cy = 0;
            }
        } else {
            self.cells = std::mem::replace(&mut self.main_cells, Vec::new());
            if self.cells.len() != self.rows {
                self.cells = vec![vec![Cell::default(); self.cols]; self.rows];
            }
            self.alt = false;
            self.wrapped = vec![false; self.rows];
            if save_cursor {
                self.cx = self.main_cursor.0.min(self.cols - 1);
                self.cy = self.main_cursor.1.min(self.rows - 1);
            }
        }
    }
    fn newline(&mut self) {
        if self.cy == self.scroll_bottom.min(self.rows - 1) {
            self.scroll_up(1);
        } else if self.cy + 1 < self.rows {
            self.cy += 1;
        }
    }
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        if self.alt {
            // Alt screen: plain crop/pad (full-screen apps redraw).
            let mut cells = vec![vec![Cell::default(); cols]; rows];
            for (y, row) in self.cells.iter().enumerate().take(rows) {
                for (x, cell) in row.iter().enumerate().take(cols) {
                    cells[y][x] = *cell;
                }
            }
            self.cells = cells;
            self.wrapped = vec![false; rows];
            self.cols = cols;
            self.rows = rows;
            self.cx = self.cx.min(cols.saturating_sub(1));
            self.cy = self.cy.min(rows.saturating_sub(1));
            self.scroll_bottom = rows.saturating_sub(1);
            return;
        }
        // Reflow (after winc reflow.rs): join soft-wrapped rows into
        // logical lines across scrollback+screen, rewrap at new width,
        // cursor follows its cell; shrink pushes top into scrollback,
        // grow pulls back.
        let mut all: Vec<(Vec<Cell>, bool)> = Vec::new();
        for (i, row) in self.scrollback.iter().enumerate() {
            all.push((row.clone(), self.scrollback_wrapped.get(i).copied().unwrap_or(false)));
        }
        let screen_start = all.len();
        for (i, row) in self.cells.iter().enumerate() {
            all.push((row.clone(), self.wrapped.get(i).copied().unwrap_or(false)));
        }
        let cursor_abs = screen_start + self.cy;
        let mut logical: Vec<Vec<Cell>> = Vec::new();
        let mut cursor_logical = (0usize, 0usize);
        let mut cur: Vec<Cell> = Vec::new();
        for (i, (row, wrapped)) in all.iter().enumerate() {
            if i == cursor_abs {
                cursor_logical = (logical.len(), cur.len() + self.cx);
            }
            cur.extend(row.iter().copied());
            if !wrapped {
                // trim trailing blanks of logical line
                while cur.last().map(|c| c.ch == ' ' && !c.wide_spacer).unwrap_or(false) {
                    cur.pop();
                }
                logical.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            logical.push(cur);
        }
        let mut out: Vec<(Vec<Cell>, bool)> = Vec::new();
        let mut new_cursor = (0usize, 0usize);
        for (li, line) in logical.iter().enumerate() {
            if line.is_empty() {
                if li == cursor_logical.0 {
                    new_cursor = (out.len(), 0);
                }
                out.push((vec![Cell::default(); cols], false));
                continue;
            }
            let mut pos = 0usize;
            loop {
                let take = (line.len() - pos).min(cols);
                let mut row: Vec<Cell> = line[pos..pos + take].to_vec();
                row.resize(cols, Cell::default());
                let more = pos + take < line.len();
                if li == cursor_logical.0
                    && cursor_logical.1 >= pos
                    && cursor_logical.1 < pos + take.max(1)
                {
                    new_cursor = (out.len(), (cursor_logical.1 - pos).min(cols - 1));
                }
                out.push((row, more));
                pos += take;
                if !more {
                    break;
                }
            }
        }
        // split into scrollback + screen (last `rows` lines are screen,
        // but keep cursor visible)
        let total = out.len();
        let screen_begin = total.saturating_sub(rows).min(new_cursor.0);
        let mut scrollback = Vec::new();
        let mut scrollback_wrapped = Vec::new();
        for (row, w) in out.iter().take(screen_begin) {
            scrollback.push(row.clone());
            scrollback_wrapped.push(*w);
        }
        if scrollback.len() > 2000 {
            let excess = scrollback.len() - 2000;
            scrollback.drain(..excess);
            scrollback_wrapped.drain(..excess);
        }
        let mut cells: Vec<Vec<Cell>> = out[screen_begin..].iter().map(|(r, _)| r.clone()).collect();
        let mut wrapped: Vec<bool> = out[screen_begin..].iter().map(|(_, w)| *w).collect();
        while cells.len() < rows {
            cells.push(vec![Cell::default(); cols]);
            wrapped.push(false);
        }
        cells.truncate(rows);
        wrapped.truncate(rows);
        self.scrollback = scrollback;
        self.scrollback_wrapped = scrollback_wrapped;
        self.cells = cells;
        self.wrapped = wrapped;
        self.cols = cols;
        self.rows = rows;
        self.cy = (new_cursor.0 - screen_begin).min(rows - 1);
        self.cx = new_cursor.1.min(cols - 1);
        self.scroll_top = 0;
        self.scroll_bottom = rows - 1;
    }
}

impl vte::Perform for Grid {
    fn print(&mut self, ch: char) {
        use unicode_width::UnicodeWidthChar;
        let w = ch.width().unwrap_or(0).min(2);
        if w == 0 {
            return;
        }
        if self.cx + w > self.cols {
            self.wrapped[self.cy] = true;
            self.cx = 0;
            self.newline();
        }
        if self.insert_mode {
            let row = &mut self.cells[self.cy];
            for _ in 0..w {
                row.insert(self.cx, Cell::default());
                row.truncate(self.cols);
            }
        }
        let (fg, bg) = if self.reverse { (self.bg, self.fg) } else { (self.fg, self.bg) };
        self.cells[self.cy][self.cx] = Cell {
            ch,
            fg,
            bg,
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
            wide_spacer: false,
        };
        if w == 2 && self.cx + 1 < self.cols {
            self.cells[self.cy][self.cx + 1] = Cell {
                ch: ' ',
                fg,
                bg,
                bold: self.bold,
                italic: self.italic,
                underline: self.underline,
                wide_spacer: true,
            };
        }
        self.last_char = ch;
        self.cx += w;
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
        let private = _intermediates.contains(&b'?');
        if private && (action == 'h' || action == 'l') {
            let on = action == 'h';
            for mode in &ps {
                match mode {
                    1 => self.app_cursor = on,
                    25 => self.cursor_visible = on,
                    47 => self.set_alternate(on, false, false),
                    1047 => self.set_alternate(on, false, true),
                    1048 => {
                        if on {
                            self.saved = (self.cx, self.cy);
                        } else {
                            self.cx = self.saved.0.min(self.cols - 1);
                            self.cy = self.saved.1.min(self.rows - 1);
                        }
                    }
                    1049 => self.set_alternate(on, true, true),
                    2004 => self.bracketed_paste = on,
                    1000 | 1002 | 1003 => self.mouse = on,
                    _ => {}
                }
            }
            return;
        }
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
                        3 => self.italic = true,
                        4 => self.underline = true,
                        7 => self.reverse = true,
                        22 => self.bold = false,
                        23 => self.italic = false,
                        24 => self.underline = false,
                        27 => self.reverse = false,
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
            'L' => {
                let n = p(0, 1) as usize;
                if self.cy >= self.scroll_top && self.cy <= self.scroll_bottom {
                    for _ in 0..n.min(self.scroll_bottom + 1 - self.cy) {
                        self.cells.remove(self.scroll_bottom.min(self.rows - 1));
                        self.cells.insert(self.cy, vec![self.blank(); self.cols]);
                    }
                }
            }
            'M' => {
                let n = p(0, 1) as usize;
                if self.cy >= self.scroll_top && self.cy <= self.scroll_bottom {
                    for _ in 0..n.min(self.scroll_bottom + 1 - self.cy) {
                        self.cells.remove(self.cy);
                        self.cells.insert(self.scroll_bottom.min(self.rows - 1), vec![self.blank(); self.cols]);
                    }
                }
            }
            'P' => {
                let n = p(0, 1) as usize;
                let (cx, cols, blank) = (self.cx, self.cols, self.blank());
                let row = &mut self.cells[self.cy];
                for _ in 0..n.min(cols - cx) {
                    if cx < row.len() {
                        row.remove(cx);
                        row.push(blank);
                    }
                }
            }
            '@' => {
                let n = p(0, 1) as usize;
                let (cx, cols, blank) = (self.cx, self.cols, self.blank());
                let row = &mut self.cells[self.cy];
                for _ in 0..n {
                    row.insert(cx, blank);
                    row.truncate(cols);
                }
            }
            'X' => {
                let n = p(0, 1) as usize;
                for x in self.cx..(self.cx + n).min(self.cols) {
                    self.cells[self.cy][x] = self.blank();
                }
            }
            'T' => self.scroll_down(p(0, 1) as usize),
            'I' => {
                for _ in 0..p(0, 1) {
                    self.cx = (((self.cx / 8) + 1) * 8).min(self.cols - 1);
                }
            }
            'Z' => {
                for _ in 0..p(0, 1) {
                    self.cx = if self.cx == 0 { 0 } else { ((self.cx - 1) / 8) * 8 };
                }
            }
            'b' => {
                let ch = self.last_char;
                for _ in 0..p(0, 1) {
                    self.print(ch);
                }
            }
            'c' => {
                if _intermediates.contains(&b'>') {
                    self.responses.extend_from_slice(b"\x1b[>1;10;0c");
                } else {
                    self.responses.extend_from_slice(b"\x1b[?62;22c");
                }
            }
            'n' => match ps.first().copied().unwrap_or(0) {
                5 => self.responses.extend_from_slice(b"\x1b[0n"),
                6 => {
                    let r = format!("\x1b[{};{}R", self.cy + 1, self.cx + 1);
                    self.responses.extend_from_slice(r.as_bytes());
                }
                _ => {}
            },
            'r' => {
                let top = (p(0, 1) as usize).saturating_sub(1);
                let bottom = (p(1, self.rows as i64) as usize).saturating_sub(1).min(self.rows - 1);
                if top < bottom {
                    self.scroll_top = top;
                    self.scroll_bottom = bottom;
                    self.cx = 0;
                    self.cy = 0;
                }
            }
            'h' | 'l' => {
                if ps.contains(&4) {
                    self.insert_mode = action == 'h';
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
    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        if params.len() >= 2 && (params[0] == b"0" || params[0] == b"2") {
            self.title = String::from_utf8_lossy(params[1]).to_string();
        }
        if params.len() >= 3 && params[0] == b"52" {
            // OSC 52: params[1] = selection, params[2] = base64 (1MiB cap)
            if params[2].len() <= 1 << 20 && params[2] != b"?" {
                if let Some(text) = decode_base64(params[2]) {
                    self.clipboard = Some(text);
                }
            }
        }
    }
    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, byte: u8) {
        match byte {
            b'M' => {
                if self.cy == self.scroll_top {
                    self.scroll_down(1);
                } else {
                    self.cy = self.cy.saturating_sub(1);
                }
            }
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
        if let Some(text) = self.grid.clipboard.take() {
            if let Ok(mut child) = std::process::Command::new("xclip")
                .args(["-selection", "clipboard"])
                .stdin(std::process::Stdio::piped())
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
            }
        }
        if !self.grid.responses.is_empty() {
            let resp = std::mem::take(&mut self.grid.responses);
            self.write(&resp);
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


fn decode_base64(data: &[u8]) -> Option<String> {
    let val = |b: u8| -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let clean: Vec<u8> = data.iter().copied().filter(|b| !b.is_ascii_whitespace() && *b != b'=').collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        let mut acc = 0u32;
        for (i, b) in chunk.iter().enumerate() {
            acc |= val(*b)? << (18 - 6 * i);
        }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 {
            out.push((acc >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(acc as u8);
        }
    }
    String::from_utf8(out).ok()
}
