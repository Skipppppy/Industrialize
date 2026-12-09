#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
pub const _logo: &str = r#"ooooo                   .o8                           .             o8o            oooo   o8o        prototype
`888'                  "888                         .o8             `"'            `888   `"'                       
 888  ooo. .oo.    .oooo888  oooo  oooo   .oooo.o .o888oo oooo d8b oooo   .oooo.    888  oooo    oooooooo  .ooooo.  
 888  `888P"Y88b  d88' `888  `888  `888  d88(  "8   888   `888""8P `888  `P  )88b   888  `888   d'""7d8P  d88' `88b 
 888   888   888  888   888   888   888  `"Y88b.    888    888      888   .oP"888   888   888     .d8P'   888ooo888 
 888   888   888  888   888   888   888  o.  )88b   888 .  888      888  d8(  888   888   888   .d8P'  .P 888    .o 
o888o o888o o888o `Y8bod88P"  `V88V"V8P' 8""888P'   "888" d888b    o888o `Y888""8o o888o o888o d8888888P  `Y8bod8P`
=================================================================================================================== "#;

pub fn _draw_main_menu(
    _frame: &mut ratatui::Frame<'_>,
    _block: &ratatui::widgets::Block<'_>,
    _output: &[String],
    _input: &str,
    _scroll: i32,
    _cursor_visible: bool,
) {
    let _areas = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Min(0)])
        .split(_frame.area());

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

    _frame.render_widget(ratatui::widgets::Paragraph::new(_logo), _layout[1]);

    _frame.render_widget(
        ratatui::widgets::Paragraph::new(_output.join("\n")).scroll((_scroll as u16, 0)),
        _content[1].inner(ratatui::layout::Margin {
            vertical: 0,
            horizontal: 1,
        }),
    );

    _frame.render_widget(&*_block, _areas[0]);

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

    _frame.render_widget(ratatui::widgets::Paragraph::new(_prompt), _input_layout[1]);
}
