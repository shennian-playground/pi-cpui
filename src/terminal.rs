//! Right-panel terminal tab: portable-pty process + alacritty_terminal
//! emulation core (grid, alt screen, reflow, modes, selection semantics
//! from the mature library instead of a hand-rolled VT layer).

use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver, Sender};

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term, TermMode};
use alacritty_terminal::vte::ansi::{Color, NamedColor, Processor, Rgb};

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

fn to_rgb(color: Color, is_fg: bool) -> u32 {
    match color {
        Color::Spec(Rgb { r, g, b }) => ((r as u32) << 16) | ((g as u32) << 8) | b as u32,
        Color::Indexed(n) => color256(n),
        Color::Named(named) => match named {
            NamedColor::Foreground | NamedColor::BrightForeground => 0xe8e8e8,
            NamedColor::Background => 0x1a1a1a,
            NamedColor::Cursor => 0xe8e8e8,
            NamedColor::Black => PALETTE[0],
            NamedColor::Red => PALETTE[1],
            NamedColor::Green => PALETTE[2],
            NamedColor::Yellow => PALETTE[3],
            NamedColor::Blue => PALETTE[4],
            NamedColor::Magenta => PALETTE[5],
            NamedColor::Cyan => PALETTE[6],
            NamedColor::White => PALETTE[7],
            NamedColor::BrightBlack => PALETTE[8],
            NamedColor::BrightRed => PALETTE[9],
            NamedColor::BrightGreen => PALETTE[10],
            NamedColor::BrightYellow => PALETTE[11],
            NamedColor::BrightBlue => PALETTE[12],
            NamedColor::BrightMagenta => PALETTE[13],
            NamedColor::BrightCyan => PALETTE[14],
            NamedColor::BrightWhite => PALETTE[15],
            _ => {
                if is_fg {
                    0xe8e8e8
                } else {
                    0x1a1a1a
                }
            }
        },
    }
}

struct Listener(Sender<Event>);
impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(event);
    }
}

struct Size {
    cols: usize,
    rows: usize,
}
impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.cols
    }
}

pub struct Terminal {
    pub id: String,
    pub cwd: String,
    term: Term<Listener>,
    parser: Processor,
    writer: Box<dyn Write + Send>,
    master: Box<dyn portable_pty::MasterPty + Send>,
    rx: Receiver<Vec<u8>>,
    events: Receiver<Event>,
    pub title: String,
    pub exited: bool,
    cols: u16,
    rows: u16,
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
        let (etx, events) = channel::<Event>();
        let mut config = Config::default();
        config.scrolling_history = 2000;
        let term = Term::new(
            config,
            &Size { cols: cols as usize, rows: rows as usize },
            Listener(etx),
        );
        Ok(Terminal {
            id,
            cwd,
            term,
            parser: Processor::new(),
            writer,
            master: pair.master,
            rx,
            events,
            title: String::new(),
            exited: false,
            cols,
            rows,
        })
    }

    pub fn pump(&mut self) -> bool {
        let mut any = false;
        while let Ok(bytes) = self.rx.try_recv() {
            any = true;
            self.parser.advance(&mut self.term, &bytes);
        }
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::PtyWrite(text) => self.write(text.as_bytes()),
                Event::ClipboardStore(_, text) => {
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
                Event::Title(title) => self.title = title,
                Event::Exit | Event::ChildExit(_) => self.exited = true,
                _ => {}
            }
        }
        any
    }

    pub fn write(&mut self, bytes: &[u8]) {
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            let _ = self.master.resize(portable_pty::PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
            self.term.resize(Size { cols: cols as usize, rows: rows as usize });
        }
    }

    pub fn app_cursor(&self) -> bool {
        self.term.mode().contains(TermMode::APP_CURSOR)
    }
    pub fn bracketed_paste(&self) -> bool {
        self.term.mode().contains(TermMode::BRACKETED_PASTE)
    }
    pub fn mouse_report(&self) -> bool {
        self.term.mode().intersects(
            TermMode::MOUSE_REPORT_CLICK | TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION,
        )
    }
    pub fn cursor_visible(&self) -> bool {
        self.term.mode().contains(TermMode::SHOW_CURSOR)
    }

    /// Snapshot lines: history + screen, plus cursor (row, col) in
    /// snapshot coordinates.
    pub fn snapshot(&self) -> (Vec<Vec<Cell>>, (usize, usize)) {
        let grid = self.term.grid();
        let history = grid.history_size();
        let rows = grid.screen_lines();
        let cols = grid.columns();
        let mut lines = Vec::with_capacity(history + rows);
        for line in -(history as i32)..rows as i32 {
            let mut row = Vec::with_capacity(cols);
            for col in 0..cols {
                let cell = &grid[Point::new(Line(line), Column(col))];
                let inverse = cell.flags.contains(Flags::INVERSE);
                let (fg, bg) = if inverse {
                    (to_rgb(cell.bg, false), to_rgb(cell.fg, true))
                } else {
                    (to_rgb(cell.fg, true), to_rgb(cell.bg, false))
                };
                row.push(Cell {
                    ch: cell.c,
                    fg,
                    bg,
                    bold: cell.flags.contains(Flags::BOLD),
                    italic: cell.flags.contains(Flags::ITALIC),
                    underline: cell.flags.intersects(Flags::ALL_UNDERLINES),
                    wide_spacer: cell.flags.contains(Flags::WIDE_CHAR_SPACER)
                        || cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER),
                });
            }
            lines.push(row);
        }
        let cursor = grid.cursor.point;
        let cursor_row = history + cursor.line.0.max(0) as usize;
        (lines, (cursor_row, cursor.column.0))
    }
}
