use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Gauge},
    Terminal,
};
use std::{io, fs, path::PathBuf};

fn main() -> io::Result<()> {
    // 1. Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 2. Cargar canciones de ./musica
    let mut songs: Vec<String> = vec![];
    if let Ok(entries) = fs::read_dir("musica") {
        for e in entries.flatten() {
            if let Some(name) = e.file_name().to_str() {
                if name.ends_with(".mp3") {
                    songs.push(name.to_string());
                }
            }
        }
    }
    if songs.is_empty() {
        songs.push("No hay mp3 en ./musica - pone alguno bro".to_string());
    }

    let mut selected = 0;
    let mut playing = false;
    let mut progress: u16 = 0;

    // 3. Loop principal
    loop {
        terminal.draw(|f| {
            let size = f.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3), // Header Aero
                    Constraint::Min(0),    // Lista
                    Constraint::Length(5), // Player abajo
                ])
                .split(size);

            // HEADER AERO - azul vidrio
            let header = Paragraph::new("  ♫  AERO PLAYER  •  Windows 2000 Vibes")
                .style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD))
                .block(Block::default().borders(Borders::ALL).style(Style::default().bg(Color::Rgb(0, 120, 215))));
            f.render_widget(header, chunks[0]);

            // LISTA
            let items: Vec<ListItem> = songs.iter().enumerate().map(|(i, s)| {
                let style = if i == selected {
                    Style::default().fg(Color::White).bg(Color::Rgb(0, 150, 255)).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Rgb(200, 230, 255))
                };
                ListItem::new(format!("  {} {}", if i == selected { "▶" } else { " " }, s)).style(style)
            }).collect();

            let list = List::new(items)
                .block(Block::default().title("  Biblioteca  ").borders(Borders::ALL).style(Style::default().bg(Color::Rgb(10, 30, 60))));
            f.render_widget(list, chunks[1]);

            // PLAYER ABAJO
            let player_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(1), Constraint::Length(2)])
                .split(chunks[2]);

            let status = if playing { "⏸  Pausar [ESPACIO]" } else { "▶  Play [ESPACIO]" };
            let info = Paragraph::new(format!("  {}  |  {}  |  ↑↓ moverse  Enter = elegir  Q = salir", status, songs[selected]))
                .style(Style::default().fg(Color::White))
                .block(Block::default().borders(Borders::ALL).style(Style::default().bg(Color::Rgb(0, 90, 180))));
            f.render_widget(info, player_chunks[0]);

            let gauge = Gauge::default()
                .block(Block::default().borders(Borders::ALL))
                .gauge_style(Style::default().fg(Color::Rgb(0, 200, 255)).bg(Color::Black))
                .percent(progress);
            f.render_widget(gauge, player_chunks[1]);
        })?;

        // Teclas
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Down => {
                        if selected < songs.len() - 1 { selected += 1; }
                    },
                    KeyCode::Up => {
                        if selected > 0 { selected -= 1; }
                    },
                    KeyCode::Char(' ') => { playing = !playing; },
                    KeyCode::Enter => { playing = true; progress = 0; },
                    _ => {}
                }
            }
        }
        if playing && progress < 100 { progress += 1; }
    }

    // Restore
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
