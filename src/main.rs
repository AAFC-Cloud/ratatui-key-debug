use std::{
    io::stdout,
    time::{Duration, Instant},
};

use ratatui::{
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind},
        execute,
    },
    style::Stylize,
    symbols,
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget},
};

#[cfg(windows)]
mod windows;

enum Input {
    Normal(Event),
    #[cfg(windows)]
    Raw(String),
}

#[cfg(not(windows))]
fn next() -> std::io::Result<Option<Input>> {
    if event::poll(Duration::from_millis(50))? {
        return event::read().map(Input::Normal).map(Some);
    }
    Ok(None)
}

#[cfg(windows)]
use windows::next;

fn main() {
    let mut terminal = ratatui::init();
    execute!(stdout(), EnableMouseCapture).unwrap();

    terminal.clear().unwrap();
    let mut key_events: Vec<(Instant, event::KeyEvent)> = Vec::new();
    let mut visible_events: Vec<(Instant, ratatui::text::Span, String)> = Vec::new();
    loop {
        if let Some(input) = next().unwrap() {
            let now = Instant::now();
            let normal = "Crossterm  ".cyan();
            match input {
                Input::Normal(Event::Key(key)) => {
                    key_events.push((now, key));
                    visible_events.push((now, normal, format!("{key:?}")));
                }
                Input::Normal(Event::Mouse(mouse)) => {
                    visible_events.push((now, normal, format!("{mouse:?}")))
                }
                Input::Normal(Event::Resize(width, height)) => {
                    visible_events.push((now, normal, format!("Resize({width}, {height})")))
                }
                #[cfg(windows)]
                Input::Raw(details) => {
                    visible_events.push((now, "Win32 only ".yellow().bold(), details))
                }
                _ => {}
            }
        }
        // if esc hit 3 times in last 1.5 seconds, exit
        if key_events
            .iter()
            .rev()
            .filter(|(time, key)| {
                key.code == ratatui::crossterm::event::KeyCode::Esc
                    && time.elapsed().as_millis() < 1500
                    && key.kind == KeyEventKind::Press
            })
            .count()
            >= 3
        {
            break;
        }

        terminal
            .draw(|f| {
                Paragraph::new(
                    visible_events
                        .iter()
                        .rev()
                        .take(f.area().height.saturating_sub(4) as usize)
                        .map(|(time, source, event)| {
                            Line::from(vec![
                                source.clone(),
                                format!(
                                    "{:>14} ago: {}",
                                    humantime::format_duration(Duration::from_millis(
                                        time.elapsed().as_millis() as u64
                                    ))
                                    .to_string(),
                                    event
                                )
                                .into(),
                            ])
                        })
                        .collect::<Vec<_>>(),
                )
                .block(
                    Block::bordered()
                        .title("Key Events (Hit Esc 3 times to exit)")
                        .border_set(symbols::border::ROUNDED)
                        .padding(Padding::uniform(1)),
                )
                .render(f.area(), f.buffer_mut());
            })
            .unwrap();
    }
    execute!(stdout(), DisableMouseCapture).unwrap();
    ratatui::restore();
}
