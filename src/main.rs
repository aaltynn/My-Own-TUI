use color_eyre::eyre::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState, Padding, Widget};
use ratatui::{style::{Color, Modifier, Style}, DefaultTerminal, Frame};
use ratatui::layout::{Constraint, Layout};
use ratatui::prelude::Stylize;

#[derive(Debug, Default)]
struct TodoList {
    items: Vec<TodoItem>,
    state: ListState,
    is_add_new: bool,
}

#[derive(Debug, Default)]
struct TodoItem {
    is_done: bool,
    description: String,
}


fn main() -> Result<()> {
    let mut state = TodoList::default();
    state.is_add_new = false;
    state.items.push(TodoItem { is_done: false, description: "Description 1".to_string() });
    state.items.push(TodoItem { is_done: false, description: "Description 2".to_string() });
    state.items.push(TodoItem { is_done: true,  description: "Description 3".to_string() });

    if !state.items.is_empty() {
        state.state.select(Some(0));
    }
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal, &mut state);

    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, state: &mut TodoList) -> Result<()> {
    loop {
        terminal.draw(|frame| render(frame, state))?;

        // Input Handling
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Press {
                if state.is_add_new {
                    if let Some(index) = state.state.selected() {
                        match key.code {
                            KeyCode::Char(c) => {
                                state.items[index].description.push(c);
                            }
                            KeyCode::Backspace => {
                                state.items[index].description.pop();
                            }
                            KeyCode::Enter => {
                                state.is_add_new = false;
                                if state.items[index].description.trim().is_empty() {
                                    state.items.remove(index);
                                    state.state.select_previous();
                                }
                            }
                            KeyCode::Esc => {
                                state.is_add_new = false;
                                state.items.remove(index);
                                state.state.select_previous();
                            }
                            _ => {}
                        }
                    }
                } else {
                    if handle_key(key, state) { break; }
                }
            }
        }
    }
    Ok(())
}

fn handle_key(key: KeyEvent, state: &mut TodoList) -> bool {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => { 
            state.state.select_next(); 
        }
        KeyCode::Up | KeyCode::Char('k') => { 
            state.state.select_previous(); 
        }
        KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('A') => {
            state.items.push(TodoItem { is_done: false, description: String::new() });
            state.state.select(Some(state.items.len() - 1));
            state.is_add_new = true;
        }
        KeyCode::Char('e') => {
            if let Some(index) = state.state.selected() {
                if !state.items.is_empty() {
                    let selected_item = &mut state.items[index];
                    selected_item.is_done = !selected_item.is_done;
                }
            }
        }
        KeyCode::Char('q') => {
            return true;
        }
        KeyCode::Char('d') => {
            if let Some(index) = state.state.selected() {
                if !state.items.is_empty() {
                    state.items.remove(index);
                    if state.items.is_empty() {
                        state.state.select(None);
                    } else if index >= state.items.len() {
                        state.state.select_previous();
                    }
                }
            }
        }
        _ => {}
    }
    false
}

fn render(frame: &mut Frame, state: &TodoList) {
    let [border_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(frame.area());
        
    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(border_area);

    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" In-Place Todo List (Enter/Space to Add, 'e' to Toggle, 'd' to Delete, 'q' to Quit) ")
        .fg(Color::Yellow)
        .padding(Padding::uniform(1))
        .render(border_area, frame.buffer_mut());

    let list_items: Vec<ListItem> = state.items.iter().enumerate().map(|(index, item)| {
        let check = if item.is_done { "[x]" } else { "[ ]" };
        
        if Some(index) == state.state.selected() {
            if state.is_add_new {
                ListItem::new(format!("📝 {} {}┃", check, item.description))
                    .style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))
            } else {
                ListItem::new(format!("  {} {}", check, item.description))
                    .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            }
        } else {
            ListItem::new(format!("  {} {}", check, item.description))
        }
    }).collect();

    let list = List::new(list_items)
        .highlight_symbol("> ")
        .highlight_style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));

    frame.render_stateful_widget(list, inner_area, &mut state.state.clone());
}