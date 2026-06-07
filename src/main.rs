use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListState, Paragraph},
};
use std::{fs, sync::mpsc, thread};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

#[derive(Debug)]
pub struct App {
    running: bool,
    list_state: ListState,
    query: String,
    preview_scroll: u16,
    items: Vec<String>,
    filtered: Vec<String>,
    item_rx: mpsc::Receiver<String>,
}

fn walk_dir_lazy(path: &str, tx: &mpsc::Sender<String>) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let full_path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if matches!(name.as_str(), "target" | ".git" | "node_modules") {
            continue;
        }

        let display = full_path.to_string_lossy().to_string();
        if full_path.is_dir() {
            walk_dir_lazy(&display, tx);
        } else {
            if tx.send(display).is_err() {
                return; // stop jika receiver sudah drop
            }
        }
    }
}

impl App {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();

        // Spawn thread untuk scan di background
        thread::spawn(move || {
            walk_dir_lazy("./", &tx);
        });

        Self {
            running: false,
            list_state: ListState::default().with_selected(Some(0)),
            query: String::from(""),
            preview_scroll: 0,
            items: Vec::new(),
            filtered: Vec::new(),
            item_rx: rx,
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            let mut changed = false;
            while let Ok(item) = self.item_rx.try_recv() {
                self.items.push(item);
                changed = true;
            }
            if changed {
                self.update_filtered();
            }

            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }
        Ok(())
    }

    fn update_filtered(&mut self) {
        self.filtered = self
            .items
            .iter()
            .filter(|i| i.to_lowercase().contains(&self.query.to_lowercase()))
            .cloned()
            .collect();
        self.list_state.select(Some(0));
        self.preview_scroll = 0;
    }

    fn render(&mut self, frame: &mut Frame) {
        let preview_content = self
            .list_state
            .selected()
            .and_then(|i| self.filtered.get(i))
            .cloned()
            .unwrap_or_default();

        let preview_text = if preview_content.is_empty() {
            String::from("No file selected")
        } else {
            match fs::metadata(&preview_content) {
                Ok(meta) if meta.len() > 2 * 1024 * 1024 => {
                    String::from("File too large to preview (> 2MB)")
                }
                Ok(meta) if meta.is_dir() => String::from("Directory"),
                Ok(_) => fs::read_to_string(&preview_content)
                    .unwrap_or_else(|_| String::from("Cannot read file (binary?)")),
                Err(_) => String::from("Cannot access file"),
            }
        };

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![Constraint::Min(0), Constraint::Length(3)])
            .split(frame.area());

        let horizontal_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(layout[0]);

        let title = Line::from("r-fuzy").bold().blue().centered();
        let input_title = Line::from(format!("{}/{}", self.filtered.len(), self.items.len()))
            .bold()
            .left_aligned();

        let block = Block::default()
            .title_top(title)
            .borders(Borders::ALL)
            .border_style(Style::default().blue())
            .border_type(BorderType::Rounded);

        let preview_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().blue())
            .border_type(BorderType::Rounded);

        let preview = Paragraph::new(preview_text)
            .scroll((self.preview_scroll, 0))
            .block(preview_block);

        let input = Block::default()
            .title_top(input_title)
            .borders(Borders::ALL)
            .border_style(Style::default().blue())
            .border_type(BorderType::Rounded);

        let input_text = Paragraph::new(format!("> {}", self.query)).block(input);

        let list = List::new(self.filtered.clone())
            .highlight_style(Style::default().reversed())
            .highlight_symbol("> ")
            .block(block);

        frame.render_widget(preview, horizontal_layout[1]);
        frame.render_stateful_widget(list, horizontal_layout[0], &mut self.list_state);
        frame.render_widget(input_text, layout[1]);
    }

    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        if event::poll(std::time::Duration::from_millis(50))? {
            match event::read()? {
                // it's important to check KeyEventKind::Press to avoid handling key release events
                Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        Ok(())
    }

    fn on_key_event(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q')) => self.quit(),
            (_, KeyCode::Down) => self.list_state.select_next(),
            (_, KeyCode::Up) => self.list_state.select_previous(),
            (_, KeyCode::PageDown) => self.preview_scroll = self.preview_scroll.saturating_add(5),
            (_, KeyCode::PageUp) => self.preview_scroll = self.preview_scroll.saturating_sub(5),
            (_, KeyCode::Backspace) => {
                self.query.pop();
                self.update_filtered();
            }
            (_, KeyCode::Char(c)) => {
                self.query.push(c);
                self.update_filtered();
                self.list_state.select(Some(0));
            }
            _ => {}
        }
    }

    fn quit(&mut self) {
        self.running = false;
    }
}
