pub mod chats;
pub mod detail;
pub mod feed;
pub mod filters;
pub mod login;
pub mod logout;
pub mod refresh;
pub mod search;
pub mod themes;
pub mod widgets;

use ratatui::Frame;

use crate::app::{App, Screen};

pub fn draw(frame: &mut Frame, app: &mut App) {
    match app.screen {
        Screen::Login => login::draw(frame, app),
        Screen::Detail => {
            detail::draw(frame, app);
            if app.theme_picker_open {
                themes::draw(frame, app);
            }
        }
        Screen::Feed => {
            feed::draw(frame, app);
            if app.filter_picker_open {
                filters::draw(frame, app);
            }
            if app.theme_picker_open {
                themes::draw(frame, app);
            }
            if app.refresh_picker_open {
                refresh::draw(frame, app);
            }
            if app.logout_confirm_open {
                logout::draw(frame, app);
            }
            if app.feed_search_open {
                search::draw(frame, app);
            }
        }
        Screen::Chats => {
            chats::draw(frame, app);
            if app.theme_picker_open {
                themes::draw(frame, app);
            }
            if app.logout_confirm_open {
                logout::draw(frame, app);
            }
            if app.chat_search_open {
                search::draw(frame, app);
            }
        }
    }
}
