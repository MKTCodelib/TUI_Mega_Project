use std::io;
use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, terminal};
use ratatui::{

    DefaultTerminal, buffer::Buffer, layout::{Rect, VerticalAlignment::Bottom}, style::Stylize, text::Line, widgets::{Block, Paragraph, Widget},

};

pub trait App {

    fn name(&self) -> &str;
    fn draw(&self, area: Rect, buf: &mut Buffer);
    fn handle_key(&mut self, key: KeyEvent) -> bool;
}

#[derive(Default)]

pub struct Launcher {

    apps: Vec<Box<dyn App>>,
    selected: Option<usize>,
    should_quit: bool,
}

impl Launcher{

    pub fn new() -> Self{

        Self::default()

    }

    #[cfg(test)]
    fn with_apps(apps: Vec<Box<dyn App>>) -> Self{

        let selected = if apps.is_empty() {None} else {Some(0)};
        Self{
            apps,
            selected,
            should_quit: false,

        }

    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()>{

        while !self.should_quit {

            terminal.draw(|frame| {

                let area = frame.area();
                self.draw(area, frame.buffer_mut());

            })?;

            if let Event::Key(key) = event::read()?{

                if key.kind == KeyEventKind::Press{

                    self.handle_key(key);

                }

            }

        }
        Ok(())

    }

    fn draw(&self, area: Rect, buf: &mut Buffer){
        //Adding a brick basically?
        let shell = Block::bordered()
        .title(Line::from("The Super App".bold()).centered())
        .title_bottom(Line::from("<Q> to quit the app | <Tab> to switch apps").centered());
        let inner = shell.inner(area);
        shell.render(area, buf);
        match self.selected.and_then(|index| self.apps.get(index)) {

            Some(app) => app.draw(inner, buf),
            None => {

                let empty = vec![
                    //Line is literally adding a line to the list
                    Line::from("No apps added yet".red().bold()),
                    Line::from(""),
                    Line::from("Level 00, the S.H.E.L.L."),
                    Line::from("Level 01, S.N.A.K.E."),


                ];
                //So paragraph is just rendering more than one line of chars?
                Paragraph::new(empty).centered().render(inner, buf);
                //inner basically means inside of it and buf just leaves buffer space for them to
                //not touch.
            }

        }

    }

    fn handle_key(&mut self, key: KeyEvent){
        //Does match just makes so program chechs if key pressed every frame?
        match key.code{
            //keycode is just telling that "THIS KEY"?
            //and "|" is literally if this too do the same
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab => self.select_next(),
            KeyCode::BackTab => self.select_previous(),
            _ => {

                if let Some(app) = self.current_app_mut(){

                    if app.handle_key(key) {

                        self.should_quit = true;

                    }

                }

            }

        }

    }
    fn select_next(&mut self){
        //So "&mut self" is a sthereotype
        if self.apps.is_empty() {

            self.selected = None;
            return;

        }

        let next = match self.selected {

            Some(index) => (index + 1) % self.apps.len(),
            //That one for the formula of moving the choice box?
            None => 0,
            //So Some is being other then zero and None is being 0


        };
        self.selected = Some(next);

    }

    //so we are just stopping it from giving an error but I might add a sliding one next where when
    //substraction happens it kills the top one and moves it to the bottom tho we need a number
    //limit how much of them can fit in the box and other then that making it a function would make
    //adding new options easier cuz we would just be adding new entities in it to calculate
    fn select_previous(&mut self){
        //okay okay but what &mut self does?? I'm curious now
        if self.apps.is_empty(){

            self.selected = None;
            return;
            //well this was similar to python in some ways


        }

        let previous = match self.selected{
            //what match does?
            Some(index) => (index + self.apps.len() -1) % self.apps.len(),
            //len is just lenght of the given thing
            None => 0,

        };
        self.selected = Some(previous);
        //okay I take my words back I dont unerstand "Some"


    }

    fn current_app_mut(&mut self) -> Option<&mut Box<dyn App>>{

        let index = self.selected?;
        //also we cant just do x = y we have to use let to change something in the code before the
        //launch
        //self.apps.get_mut(index) -> At first try (rn) I think this will not compile cuz no "," or
        //";".
        self.apps.get_mut(index)


    }



}
//Nothing to think here, just a useful command, I dont know if I will write something like this in
//short tearm but gonna work on this in future

fn main() -> color_eyre::Result<()>{

    color_eyre::install()?;
    ratatui::run(|terminal| Launcher::new().run(terminal))?;
    Ok(())

}

#[cfg(test)]
//is this thing kinda the same thing that we do for python program to run via terminal? like the
//"--" things?

mod tests {

    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    struct FakeApp {

        name: &'static str,
        quit_on: KeyCode,

    }

    impl FakeApp {
        fn new(name: &'static str, quit_on: KeyCode) -> Self {
            Self { name, quit_on }
        }
    }

    impl App for FakeApp {

        fn name(&self) -> &str {

            self.name

        }


        fn draw(&self, area: Rect, buf: &mut Buffer) {//this was just a outo complete block, I think it is common rather then created uniquely

            Paragraph::new(self.name).render(area, buf);
        }

        fn handle_key(&mut self, key: KeyEvent) -> bool { // this one too

            key.code == self.quit_on

        }

    }

    fn press(code: KeyCode) -> KeyEvent {

        KeyEvent::new(code, KeyModifiers::NONE)

    }

    fn render_to_string(launcher: &Launcher, witdh: u16, height: u16) -> String {

        let area = Rect::new(0, 0, witdh, height);
        let mut buf = Buffer::empty(area);
        launcher.draw(area, &mut buf);
        buf.content().iter().map(|cell| cell.symbol()).collect()

    }

    #[test]
    fn empty_launcher_explains_itself() {

        let launcher = Launcher::new();
        let screen = render_to_string(&launcher, 60, 12);

        assert!(screen.contains("The Super App"));
        assert!(screen.contains("No apps added yet"));
        assert_eq!(launcher.selected, None);

    }
    #[test]
    fn q_and_escape_request_quit(){

        for code in [KeyCode::Char('q'), KeyCode::Esc] {

            let mut launcher = Launcher::new();
            launcher.handle_key(press(code));
            assert!(launcher.should_quit, "{code:?} should quit");


        }

    }
    #[test] //ANOTHER ONE?????
    fn tab_cycles_only_when_apps_exist() {

        let mut empty = Launcher::new();
        empty.handle_key(press(KeyCode::Tab));
        assert_eq!(empty.selected, None);

        let apps: Vec<Box<dyn App>> = vec![

            Box::new(FakeApp::new("Fake singular", KeyCode::Char('1'))),
            //just copy and paste it and change one to two
            Box::new(FakeApp::new("Fake double", KeyCode::Char('2'))),

        ];
        let mut launcher = Launcher::with_apps(apps);

        assert_eq!(launcher.selected, Some(0));
        launcher.handle_key(press(KeyCode::Tab));
        assert_eq!(launcher.selected, Some(1));
        launcher.handle_key(press(KeyCode::Tab));
        assert_eq!(launcher.selected, Some(0));
        launcher.handle_key(press(KeyCode::Tab));
        assert_eq!(launcher.selected, Some(1));

    }
    #[test]// I am tired boss
    fn selected_app_recieve_and_quit() {// I'm not writing that

        let apps: Vec<Box<dyn App>> = vec![Box::new(FakeApp::new("FAKE", KeyCode::Char('x')))];
        let mut launcher = Launcher::with_apps(apps);

        launcher.handle_key(press(KeyCode::Char('x')));
        assert!(

            launcher.should_quit,
            "Fake app shouldve asked to be terminated"

        );

    }
    #[test]//I'm going crazy
    fn selected_app_is_rendered_in_the_shell() {

        let apps: Vec<Box<dyn App>> = vec![Box::new(FakeApp::new("FAKE", KeyCode::Char('x')))];
        let launcher = Launcher::with_apps(apps);

        let screen = render_to_string(&launcher, 60, 12);
        assert!(screen.contains("The Super App"));
        assert!(screen.contains("FAKE"));

    }

}

//It's finally fucking done...
