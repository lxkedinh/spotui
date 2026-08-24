use std::collections::HashMap;

use crate::{
    event::{AppEvent, Event, EventHandler},
    music::{StreamingProvider, spotify::SpotifyProvider},
};
use config::Config;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

/// Application.
pub struct App {
    /// Is the application running?
    pub running: bool,
    pub show_controls: bool,
    /// Event handler.
    pub events: EventHandler,
    pub config: HashMap<String, String>,
    pub provider: StreamingProvider,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub async fn new() -> Self {
        let config = Config::builder()
            .add_source(config::File::with_name("settings"))
            .build()
            .expect("Missing \"settings.json\" configuration file")
            .try_deserialize::<HashMap<String, String>>()
            .expect("Could not parse settings configuration file");

        // Initialize the music provider client for the respective streaming service
        let provider = match config["streamingService"].as_str() {
            "Spotify" => StreamingProvider::Spotify(SpotifyProvider::new().await),
            _ => panic!("Unsupported music streaming provider"),
        };

        Self {
            running: true,
            show_controls: false,
            events: EventHandler::new(),
            config: config,
            provider: provider,
        }
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Quit => self.quit(),
                    AppEvent::ToggleControls => self.toggle_controls(),
                    AppEvent::TogglePlayback => self.provider.toggle_playback().await?,
                    AppEvent::Skip => self.provider.skip().await?,
                    AppEvent::Rewind => self.provider.rewind().await?,
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Char('\\') => self.events.send(AppEvent::ToggleControls),
            // Other handlers you could add here.
            KeyCode::Char(' ') => self.events.send(AppEvent::TogglePlayback),
            KeyCode::Char('<') => self.events.send(AppEvent::Skip),
            KeyCode::Char('>') => self.events.send(AppEvent::Rewind),
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn toggle_controls(&mut self) {
        self.show_controls = !self.show_controls;
    }
}
