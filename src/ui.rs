use std::time::Duration;

use crossterm::event::KeyCode;
use ratatui::{DefaultTerminal, Frame, text::Text};

pub async fn render_ui() -> std::io::Result<()>{
    ratatui::run(terminal_app)?;
    Ok(())
}

fn terminal_app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render_app)?;
        if let Ok(true) = crossterm::event::poll(Duration::from_secs(0)) && let Ok(event) = crossterm::event::read(){
            if let Some(key_event) = event.as_key_press_event() {
                if key_event.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn render_app(frame: &mut Frame) {
    frame.render_widget(Text::from(vec!["Hello world!".into(),"Press 'q' to quit.".into()]), frame.area());
}