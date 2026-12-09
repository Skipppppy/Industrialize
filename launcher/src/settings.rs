#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
use crossterm::event;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Clone)]
pub struct GraphicsOptions {
    pub _fps_limit: usize,
    pub _resolution: usize,
    pub _brightness: u8,
    pub _antialiasing: usize,
    pub _fullscreen: bool,
}

impl Default for GraphicsOptions {
    fn default() -> Self {
        Self {
            _fps_limit: 0,
            _resolution: 0,
            _brightness: 100,
            _antialiasing: 2,
            _fullscreen: false,
        }
    }
}

pub const _fps_options: [&str; 7] = ["VSYNC", "∞", "30", "60", "120", "144", "240"];
pub const _resolution_options: [&str; 5] =
    ["800x600", "1024x768", "1280x720", "1920x1080", "2560x1440"];
pub const _antialiasing_options: [&str; 4] = ["OFF", "2x", "4x", "8x"];
pub const _settings_columns: usize = 3;
pub fn _get_settings_count(_graphics: &GraphicsOptions) -> usize {
    _get_settings(_graphics).len()
}

pub fn _get_settings_rows(_settings_len: usize, _columns_count: usize) -> usize {
    if _columns_count == 0 {
        return 0;
    }

    _settings_len.div_ceil(_columns_count)
}

pub fn _move_selection(
    mut _next_index: usize,
    _settings_len: usize,
    _direction: event::KeyCode,
    _rows: usize,
) -> usize {
    if _settings_len == 0 || _rows == 0 {
        return 0;
    }

    if _next_index >= _settings_len {
        _next_index = 0;
    }

    let _column = _next_index / _rows;
    let _row = _next_index % _rows;
    let _column_start = _column * _rows;
    let _column_len = _settings_len - _column_start;
    let _column_len = _column_len.min(_rows);

    match _direction {
        event::KeyCode::Up => {
            if _row == 0 {
                _next_index = _column_start + _column_len - 1;
            } else {
                _next_index -= 1;
            }
        }
        event::KeyCode::Down => {
            if _row + 1 >= _column_len {
                _next_index = _column_start;
            } else {
                _next_index += 1;
            }
        }
        event::KeyCode::Left | event::KeyCode::Right => {
            let _columns_count = _settings_len.div_ceil(_rows);

            let _target_column = if _direction == event::KeyCode::Left {
                if _column == 0 {
                    _columns_count - 1
                } else {
                    _column - 1
                }
            } else if _column + 1 >= _columns_count {
                0
            } else {
                _column + 1
            };

            let _target_start = _target_column * _rows;
            let _target_len = (_settings_len - _target_start).min(_rows);
            let _target_row = _row.min(_target_len - 1);

            _next_index = _target_start + _target_row;
        }
        _ => {}
    }

    _next_index
}

pub fn _change_setting(_graphics: &mut GraphicsOptions, _selected: usize, _direction: i8) {
    match _selected {
        0 => _cycle_index(&mut _graphics._fps_limit, _fps_options.len(), _direction),
        1 => _cycle_index(
            &mut _graphics._resolution,
            _resolution_options.len(),
            _direction,
        ),
        2 => {
            if _direction < 0 {
                if _graphics._brightness <= 50 {
                    _graphics._brightness = 150;
                } else {
                    _graphics._brightness -= 25;
                }
            } else if _graphics._brightness >= 150 {
                _graphics._brightness = 50;
            } else {
                _graphics._brightness += 25;
            }
        }
        3 => _cycle_index(
            &mut _graphics._antialiasing,
            _antialiasing_options.len(),
            _direction,
        ),
        4 => {
            _graphics._fullscreen = !_graphics._fullscreen;
        }
        _ => {}
    }
}

pub fn _get_settings(_graphics: &GraphicsOptions) -> Vec<(&'static str, String)> {
    vec![
        ("FPS LIMIT", _fps_options[_graphics._fps_limit].to_string()),
        (
            "RESOLUTION",
            _resolution_options[_graphics._resolution].to_string(),
        ),
        ("BRIGHTNESS", format!("{}%", _graphics._brightness)),
        (
            "ANTI-ALIASING",
            _antialiasing_options[_graphics._antialiasing].to_string(),
        ),
        (
            "FULLSCREEN",
            if _graphics._fullscreen { "ON" } else { "OFF" }.to_string(),
        ),
    ]
}

pub fn _cycle_index(_value: &mut usize, _length: usize, _direction: i8) {
    if _direction < 0 {
        *_value = (*_value + _length - 1) % _length;
    } else {
        *_value = (*_value + 1) % _length;
    }
}

pub fn _draw_settings_menu(
    _frame: &mut ratatui::Frame<'_>,
    _block: &ratatui::widgets::Block<'_>,
    _graphics: &GraphicsOptions,
    _selected_option: usize,
) {
    let _settings = _get_settings(_graphics);
    let _columns_count = _settings_columns.max(1);
    let _rows = _get_settings_rows(_settings.len(), _columns_count);

    let _column_width = _settings
        .iter()
        .map(|(_name, _value)| format!("> {} [{}]", _name, _value).len())
        .max()
        .unwrap_or(1) as u16;

    let _terminal = _frame.area();
    let _width =
        (_column_width * _columns_count as u16 + _columns_count.saturating_sub(1) as u16 * 2 + 2)
            .min(_terminal.width);
    let _height = (_rows + 2) as u16;
    let _height = _height.min(_terminal.height);

    let _area = ratatui::layout::Rect {
        x: _terminal.x + _terminal.width.saturating_sub(_width) / 2,
        y: _terminal.y + _terminal.height.saturating_sub(_height) / 2,
        width: _width,
        height: _height,
    };

    let _inner = _block.inner(_area);

    _frame.render_widget(_block.clone(), _area);

    let _column_constraints =
        vec![ratatui::layout::Constraint::Length(_column_width); _columns_count];

    let _column_areas = ratatui::layout::Layout::horizontal(_column_constraints)
        .spacing(2)
        .flex(ratatui::layout::Flex::Center)
        .split(_inner);

    for _column in 0.._columns_count {
        let _lines = _settings
            .iter()
            .enumerate()
            .skip(_column * _rows)
            .take(_rows)
            .map(|(_index, (_name, _value))| {
                let _selected = _index == _selected_option;
                let _prefix = if _selected { "> " } else { "  " };

                ratatui::text::Line::from(ratatui::text::Span::styled(
                    format!("{}{} [{}]", _prefix, _name, _value),
                    ratatui::style::Style::default().fg(ratatui::style::Color::White),
                ))
            })
            .collect::<Vec<_>>();

        let _paragraph = ratatui::widgets::Paragraph::new(_lines);

        _frame.render_widget(_paragraph, _column_areas[_column]);
    }
}
