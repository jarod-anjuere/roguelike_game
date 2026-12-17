use crossterm::execute;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, Clear, ClearType, size, disable_raw_mode, enable_raw_mode};
use crossterm::cursor::{MoveTo, SetCursorStyle};
use crossterm::style::{Color, Print, PrintStyledContent, SetForegroundColor, Stylize};
use crossterm::event::{poll, read, Event, KeyCode, KeyEventKind};
use std::time::Duration;
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};
use std::io::{empty, stdout};


const NB_FLOORS : usize = 10;
const VISION : u8 = 8;
const N : usize = 3;
const M : usize = 3;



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
    Lose,
}



#[derive(Debug, Copy, Clone, PartialEq)]
struct Position<T> {
    x : T,
    y : T,
}



#[derive(Debug, Clone, Copy, PartialEq)]
struct Room {
    floor : u8,
    monster : Monster,
    has_trap : bool,
    is_end : bool,
}
impl Room {
    fn generate(floor : u8) -> Self {
        
    }
}


 
#[derive(Debug, Clone, PartialEq)]
struct Dungeon {
    rooms : Vec<Room>,
    adjacences : Vec<Vec<usize>>,
}
impl Dungeon {
    fn generate(state : &mut GameState) -> Self {

        fn random_list<'a>(rng : &mut StdRng, tab : &mut Vec<(usize,usize)>) {
            let n = tab.len();
            let mut temp;
            let mut rand;
            for i in 1..n{
                rand = rng.random_range(0..=i);
                temp = tab[i];
                tab[i] = tab[rand];
                tab[rand] = temp;
            }
        }   

        fn kruskal(d : &mut Dungeon, tab : Vec<(usize,usize)>) {

            fn cycle_dfs(d : &Dungeon) -> bool {
                let n = d.rooms.len();
                let mut visited = vec![false;n];
                fn explore(d : &Dungeon, tab : &mut [bool], i : usize) -> bool {
                    if !tab[i] {
                        let mut cycle = false;
                        tab[i] = true;
                        for j in &d.adjacences[i] {
                            if explore(d, tab, *j) {cycle = true;}
                        }
                        cycle
                    }
                    else{
                        true
                    }
                }
                let mut ret = false;
                for i in 0..n {
                    if explore(d,&mut visited, i) {ret = true}
                };
                ret
            }

            for (i,j) in tab {
                d.adjacences[i].push(j);
                d.adjacences[j].push(i);
                if cycle_dfs(d) {
                    let _ = d.adjacences[i].pop();
                    let _ = d.adjacences[j].pop();
                }
            }
        }

        let rooms : Vec<Room> = Vec::new();

        //creer rooms

        let nb_rooms = rooms.len();
        let adjacences = vec![vec![];nb_rooms]; 
        let mut tab : Vec<(usize,usize)> = Vec::new();
        for i in 0..nb_rooms{
            for j in 0..i{
                if rooms[i].floor == rooms[j].floor || rooms[i].floor - rooms[j].floor == 1 || rooms[j].floor - rooms[i].floor == 1 {
                    tab.push((i,j));
                }
            }
        }
        random_list(&mut state.rng, &mut tab);
        let mut dungeon = Dungeon {
            rooms,
            adjacences,
        };
        kruskal(&mut dungeon, tab);

        //ajouter quelques couloirs

        dungeon
    }
}



#[derive(Debug, Copy, Clone, PartialEq)]
enum MonsterType {
    Bat,
    Kobold,
    Snake,
    Hobgoblin,
    Leprechaun,
    Orc,
    Aquatorn,
    Zombie,
    Troll,
    Phantom,
    Dragon,
}
const MONSTER_TYPES : [MonsterType;11] = [MonsterType::Bat, MonsterType::Kobold, MonsterType::Snake, MonsterType::Hobgoblin, MonsterType::Leprechaun, MonsterType::Orc, MonsterType::Aquatorn, MonsterType::Zombie, MonsterType::Troll, MonsterType::Phantom, MonsterType::Dragon];
const MONSTER_FIRST_FLOOR : [u8;11] = [1, 1, 2, 2, 3, 4, 4, 5, 6, 7, 10];
const MONSTER_HP : [u8;11] = [3, 5, 8, 10, 8, 14, 15, 22, 28, 20, 50];
const MONSTER_ATTACK : [u8;11] = [0, 1, 2, 2, 3, 4, 4, 4, 6, 6, 8];
const MONSTER_DEFENSE : [u8;11] = [2, 1, 2, 2, 3, 3, 4, 1, 4, 5, 6];
//const MONSTER_DAMAGE : [u8;11] = [2, 1, 2, 2, 3, 3, 4, 1, 4, 5, 6]; ?
const MONSTER_XP : [u8;11] = [1, 2, 4, 5, 8, 12, 15, 15, 30, 35, 100];
#[derive(Debug, Copy, Clone, PartialEq)]
enum MonsterState {
    Asleep,
    Hunting,
    Wandering,
    Fleeing,
}
#[derive(Debug, Copy, Clone, PartialEq)]
struct Monster {
    position : Position<u8>,
    m_type : MonsterType,
    state : MonsterState,
    hp : u8,
}
impl Monster {
    fn init() -> Self {
        Monster {
            m_type : MonsterType::Bat,
        }
    }

    fn get_hp(&self) -> u8 {
        
    }

    fn get_attack(&self) -> u8 {
        match self.m_type {
                MonsterType::Bat,
                MonsterType::Kobold,
                MonsterType::Snake,
                MonsterType::Hobgoblin,
                MonsterType::Leprechaun,
                MonsterType::Orc,
                MonsterType::Aquatorn,
                MonsterType::Zombie,
                MonsterType::Troll,
                MonsterType::Phantom,
                MonsterType::Dragon,
        }
    }

    fn get_defense(&self) -> u8 {
        match self.m_type {
                MonsterType::Bat,
                MonsterType::Kobold,
                MonsterType::Snake,
                MonsterType::Hobgoblin,
                MonsterType::Leprechaun,
                MonsterType::Orc,
                MonsterType::Aquatorn,
                MonsterType::Zombie,
                MonsterType::Troll,
                MonsterType::Phantom,
                MonsterType::Dragon,
        }
    }

    fn get_damage(&self) -> u8 {
        match self.m_type {
                MonsterType::Bat,
                MonsterType::Kobold,
                MonsterType::Snake,
                MonsterType::Hobgoblin,
                MonsterType::Leprechaun,
                MonsterType::Orc,
                MonsterType::Aquatorn,
                MonsterType::Zombie,
                MonsterType::Troll,
                MonsterType::Phantom,
                MonsterType::Dragon,
        }
    }

    fn get_xp(&self) -> u8 {
        match self.m_type {
                MonsterType::Bat,
                MonsterType::Kobold,
                MonsterType::Snake,
                MonsterType::Hobgoblin,
                MonsterType::Leprechaun,
                MonsterType::Orc,
                MonsterType::Aquatorn,
                MonsterType::Zombie,
                MonsterType::Troll,
                MonsterType::Phantom,
                MonsterType::Dragon,
        }
    }
}



#[derive(Debug, Copy, Clone, PartialEq)]
enum ItemType {
    Gold,
    Food,
    Potion,
    Scroll,
    Weapon,
    Armor,
    Ring,
    Wand,
}
#[derive(Debug, Copy, Clone, PartialEq)]
struct Item {
    i_type : ItemType,
}
impl Item {
    fn init() -> Self {
        Item {
            i_type : ItemType::Gold,
        }
    }
}



struct Character {
    position : Position<u8>,
    hp : u8,
    strength : u8,
    weapon : u8,
    armor : u8,
    level : u8,
    xp : u8,
    gold : u8,
    food_counter : u8,
    inventory : [Option<Item>;20],
    rings : [Option<Item>;2],
}
impl Character {}



struct GameState {
    rng : StdRng,
    screen_width : u16,
    screen_height : u16,
    screen : Screen,
    sel : usize,
    choice : Menu,
    quit : bool,
    character : Character,
    dungeon : Dungeon,
}
impl GameState {
    fn init() -> Self {
        if let Ok((screen_width, screen_height)) = size() {
            let seed: u64 = 12345;
            let mut rng: StdRng = StdRng::seed_from_u64(seed);
            GameState {
                rng,
                screen_width,
                screen_height,
                screen : Screen::Menu,
                sel : 0,
                choice : Menu::Null,
                quit : false,
                character : Character::init(),
                dungeon : Dungeon::init(),
            }
        }
        else{
            panic!("An unrecoverable error occurred!");
        }
    }
}




fn process_event(state : &mut GameState) -> std::io::Result<()> {
    if let Ok(event) = read() {
        match event {
            Event::Key(key) => {
                if key.kind == KeyEventKind::Press {
                    match key.code { 
                        KeyCode::Char('m') => state.screen = Screen::Menu, 
                        _ => {} 
                    }
                }
            }
            _ => {}
        };

        match state.screen {

            Screen::Menu => {
                match event {
                    Event::Key(key) => {
                        if key.kind == KeyEventKind::Press {
                            match key.code { 
                                KeyCode::Up => state.sel = (state.sel + NB_MENU - 1) % NB_MENU,
                                KeyCode::Down => state.sel = (state.sel + 1) % NB_MENU,                                
                                KeyCode::Enter => state.choice = MENU_OPTIONS[state.sel],
                                _ => {} 
                            }
                        }
                    }
                    _ => {}
                }
            },
            
            Screen::Playing => {
                match event {
                    Event::Key(key) => {
                        if key.kind == KeyEventKind::Press {
                            match key.code { 
                                // page 421
                                KeyCode::Char('y') => , 
                                KeyCode::Char('k') => , 
                                KeyCode::Char('u') => , 
                                KeyCode::Char('h') => , 
                                KeyCode::Char('l') => , 
                                KeyCode::Char('b') => , 
                                KeyCode::Char('j') => , 
                                KeyCode::Char('n') => , 
                                KeyCode::Char('.') => , 
                                KeyCode::Char(',') => , 
                                KeyCode::Char('d') => , 
                                KeyCode::Char('e') => , 
                                KeyCode::Char('q') => , 
                                KeyCode::Char('r') => , 
                                KeyCode::Char('w') => , 
                                KeyCode::Char('W') => , 
                                KeyCode::Char('T') => , 
                                KeyCode::Char('t') => , 
                                KeyCode::Char('P') => , 
                                KeyCode::Char('R') => , 
                                KeyCode::Char('z') => , 
                                KeyCode::Char('s') => , 
                                _ => {} 
                            }
                        }
                    }
                    _ => {}
                }
            },

            Screen::Lose => {
                match event {
                    Event::Key(key) => {
                        match key.code {

                            _ => {}
                        }
                    }
                    _ => {}
                }          
            },

        }

    }

    Ok(())
}



fn update(state : &mut GameState) -> std::io::Result<()> {
    if let Ok((screen_width, screen_height)) = size() {
        state.screen_width = screen_width;
        state.screen_height = screen_height;
    }
    else{
        panic!("An unrecoverable error occurred!");
    }    
    process_event(state)?;
    match state.screen {

        Screen::Menu => {
            match state.choice {
                Menu::Play => {state.screen = Screen::Playing; state.choice = Menu::Null},
                Menu::Quit => state.quit = true,
                _ => ()
            };
        },
        
        Screen::Playing => {
            
        },

        Screen::Lose => {
            
        },

    }    
    Ok(())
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
            execute!(stdout, SetForegroundColor(crossterm::style::Color::White), MoveTo(0, 0), Print("Bienvenue dans le dongeon"))?;
        },

        Screen::Lose => {
           execute!(stdout, SetForegroundColor(crossterm::style::Color::White), MoveTo(0, 0), Print("Vous avez perdu !!"))?;
        },

    }
    Ok(())
}



fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut state = GameState::init();

    loop {
        update(&mut state)?;
        draw(&mut stdout, &state)?;
        if state.quit {
            break
        }
    }

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
