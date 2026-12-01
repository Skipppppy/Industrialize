use crossterm::event;
use std::time::{Duration, Instant};

const _logo: &str = r#"ooooo                   .o8                           .             o8o            oooo   o8o        prototype
`888'                  "888                         .o8             `"'            `888   `"'                       
 888  ooo. .oo.    .oooo888  oooo  oooo   .oooo.o .o888oo oooo d8b oooo   .oooo.    888  oooo    oooooooo  .ooooo.  
 888  `888P"Y88b  d88' `888  `888  `888  d88(  "8   888   `888""8P `888  `P  )88b   888  `888   d'""7d8P  d88' `88b 
 888   888   888  888   888   888   888  `"Y88b.    888    888      888   .oP"888   888   888     .d8P'   888ooo888 
 888   888   888  888   888   888   888  o.  )88b   888 .  888      888  d8(  888   888   888   .d8P'  .P 888    .o 
o888o o888o o888o `Y8bod88P"  `V88V"V8P' 8""888P'   "888" d888b    o888o `Y888""8o o888o o888o d8888888P  `Y8bod8P`
=================================================================================================================== "#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut _output = Vec::<String>::new();
    let mut _input = String::new();
    let mut _scroll: i32 = 0;

    crossterm::execute!(std::io::stdout(), event::EnableMouseCapture)?;

    let _result = ratatui::run(|terminal| -> std::io::Result<()> {
        let mut _cursor_visible = true;
        let mut _last_blink = Instant::now();
        let _block = ratatui::widgets::Block::bordered();

        loop {
            if event::poll(Duration::from_millis(16))? {
                match event::read()? {
                    event::Event::Key(_key) => {
                        if _key.kind == event::KeyEventKind::Press {
                            match _key.code {
                                event::KeyCode::Char(_char) => {
                                    if _input.chars().count() < 205 {
                                        _input.push(_char);
                                    }
                                }
                                event::KeyCode::Backspace => {
                                    _input.pop();
                                }
                                event::KeyCode::Up => {
                                    _scroll = _scroll.saturating_add(3);
                                }
                                event::KeyCode::Down => {
                                    _scroll = _scroll.saturating_sub(3);
                                }
                                event::KeyCode::Enter => {
                                    if !_input.is_empty() {
                                        _output.push(format!("> {}", _input));

                                        if _output.len() > 100 {
                                            _output.remove(0);
                                        }

                                        _input.clear();
                                        _scroll = i32::MAX;
                                    }
                                }
                                event::KeyCode::Esc => {}
                                _ => {}
                            }
                        }
                    }
                    event::Event::Mouse(_mouse) => match _mouse.kind {
                        event::MouseEventKind::ScrollUp => {
                            _scroll = _scroll.saturating_add(3);
                        }
                        event::MouseEventKind::ScrollDown => {
                            _scroll = _scroll.saturating_sub(3);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }

            if _last_blink.elapsed() >= Duration::from_millis(500) {
                _cursor_visible = !_cursor_visible;
                _last_blink = Instant::now();
            }

            let _history_height = terminal.size()?.height.saturating_sub(11) as usize;
            let _max_scroll = _output.len().saturating_sub(_history_height);

            _scroll = _scroll.clamp(0, _max_scroll as i32);

            terminal.draw(|frame| {
                let _areas =
                    ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Min(0)])
                        .split(frame.area());

                let _inner = _block.inner(_areas[0]);

                let _content = ratatui::layout::Layout::vertical([
                    ratatui::layout::Constraint::Length(8),
                    ratatui::layout::Constraint::Min(0),
                    ratatui::layout::Constraint::Length(1),
                ])
                .split(_inner);

                let _layout = ratatui::layout::Layout::horizontal([
                    ratatui::layout::Constraint::Length(1),
                    ratatui::layout::Constraint::Min(0),
                ])
                .split(_content[0]);

                frame.render_widget(ratatui::widgets::Paragraph::new(_logo), _layout[1]);

                frame.render_widget(
                    ratatui::widgets::Paragraph::new(_output.join("\n"))
                        .scroll((_scroll as u16, 0)),
                    _content[1].inner(ratatui::layout::Margin {
                        vertical: 0,
                        horizontal: 1,
                    }),
                );

                frame.render_widget(&_block, _areas[0]);

                let _prompt = if _cursor_visible {
                    format!("> {}_", _input)
                } else {
                    format!("> {} ", _input)
                };

                let _input_layout = ratatui::layout::Layout::horizontal([
                    ratatui::layout::Constraint::Length(1),
                    ratatui::layout::Constraint::Min(0),
                ])
                .split(_content[2]);

                frame.render_widget(ratatui::widgets::Paragraph::new(_prompt), _input_layout[1]);
            })?;
        }
    });

    crossterm::execute!(std::io::stdout(), event::DisableMouseCapture)?;

    _result?;

    Ok(())
}
