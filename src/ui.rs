use derive_setters::Setters;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget, Wrap},
};

use crate::{app::App, music::StreamingProvider};

#[derive(Debug, Default, Setters)]
struct Popup<'a> {
    #[setters(into)]
    title: Line<'a>,
    #[setters(into)]
    content: Text<'a>,
    border_style: Style,
    title_style: Style,
    style: Style,
}

impl Widget for Popup<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // ensure that all cells under the popup are cleared to avoid leaking content
        Clear.render(area, buf);
        let block = Block::new()
            .title(self.title)
            .title_style(self.title_style)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(self.border_style);
        Paragraph::new(self.content)
            .wrap(Wrap { trim: true })
            .style(self.style)
            .block(block)
            .centered()
            .render(area, buf);
    }
}

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let nav_block = Block::bordered()
            .title("navigation")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let player_block = Block::bordered()
            .title("player")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        // TODO: placeholder text to verify app config working for now
        let status_text = match &self.provider {
            StreamingProvider::Spotify(p) => {
                if p.is_playing {
                    "Playing"
                } else {
                    "Paused"
                }
            }
        };
        let paragraph = Paragraph::new(status_text).block(nav_block);

        let [left_area, right_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]).areas(area);

        paragraph.render(left_area, buf);
        player_block.render(right_area, buf);

        if self.show_controls {
            let popup_area = area.centered(Constraint::Percentage(50), Constraint::Percentage(50));

            let popup = Popup::default()
                .content("test")
                .style(Style::new().blue())
                .title("Controls")
                .title_style(Style::new().white().bold())
                .border_style(Style::new().white());

            popup.render(popup_area, buf);
        }
    }
}
