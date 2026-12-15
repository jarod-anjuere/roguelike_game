use crossterm::execute;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, Clear, ClearType, size, disable_raw_mode, enable_raw_mode};
use crossterm::cursor::{MoveTo, SetCursorStyle};
use crossterm::style::{Color, Print, PrintStyledContent, SetForegroundColor, Stylize};
use crossterm::event::{poll, read, Event, KeyCode, KeyEventKind};
use std::time::Duration;
use std::io::stdout;


#[derive(Debug, Copy, Clone, PartialEq)]
enum Menu {
    Play,
    Quit,
    Null,
}

const MENU_OPTIONS: [Menu;2] = [Menu::Play, Menu::Quit];
const NB_MENU: usize = MENU_OPTIONS.len();



#[derive(Debug, Copy, Clone, PartialEq)]
enum Screen {
    Menu,
    Playing,
}



struct GameState {
    screen : Screen,
    sel : usize,
    choice : Menu,
}
impl GameState {
    fn init_state() -> Self {
        GameState {
            screen : Screen::Menu,
            sel : 0,
            choice : Menu::Null,
        }
    }
}



fn draw(stdout: &mut std::io::Stdout, state : &GameState) -> std::io::Result<()> {
    execute!(stdout, Clear(ClearType::All))?;
    match state.screen {

        Screen::Menu => {
            execute!(stdout, SetForegroundColor(crossterm::style::Color::White), MoveTo(0, 0), Print("Bienvenue sur Rogue"))?;
            for (i, option) in MENU_OPTIONS.iter().enumerate() {
                let (cursor, color) =
                    if i == state.sel { ('>', crossterm::style::Color::Red) }
                    else { (' ', crossterm::style::Color::White) };
                execute!(stdout, SetForegroundColor(color), MoveTo(0, (i+2) as u16), Print(format!("{} {:?} ", cursor, option)))?;
            }
        },
        
        Screen::Playing => {
            
        },

    }
    Ok(())
}



fn update(state : &mut GameState) -> std::io::Result<()> {
    process_event(state)?;
    match state.screen {

        Screen::Menu => {
            match state.choice {
                Menu::Play => state.screen = Screen::Playing,
                _ => ()
            };
        },
        
        Screen::Playing => {
            
        },

    }    
    Ok(())
}


fn process_event(state : &mut GameState) -> std::io::Result<()> {
    if let Ok(event) = read() {
        match event {
            Event::Key(key) => {
                match key.code {
                    KeyCode::Up => state.sel = (state.sel + NB_MENU - 1) % NB_MENU,
                    KeyCode::Down => state.sel = (state.sel + 1) % NB_MENU,
                    KeyCode::Enter => state.choice = MENU_OPTIONS[state.sel],
                    KeyCode::Char('q') => state.choice = Menu::Quit,
                    _ => {} 
                }
            }
            _ => {}
        }
    }
    Ok(())
}


fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let mut state = GameState::init_state();

    loop {
        draw(&mut stdout, &state)?;
        update(&mut state)?;
        if state.choice == Menu::Quit {
            break
        }
    }

    execute!(stdout, crossterm::terminal::LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
