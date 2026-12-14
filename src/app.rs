use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::api::client::MegaplanClient;
use crate::api::entity::{CommentsPage, EntityDetail};
use crate::api::feed::FeedPage;
use crate::api::types::{EntityLink, Notification, NotificationFilter};
use crate::api::ApiError;
use crate::config::Config;
use crate::url::EntityRef;

pub const PAGE_LIMIT: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Login,
    Feed,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginField {
    Host,
    Username,
    Password,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedLoadKind {
    Reset,
    MergeNew,
    More,
}

#[derive(Debug)]
pub enum Job {
    Login {
        host: String,
        username: String,
        password: String,
    },
    LoadFilters,
    LoadFeed {
        kind: FeedLoadKind,
        page_after: Option<EntityLink>,
        q: Option<String>,
    },
    LoadEntity {
        entity: EntityRef,
    },
    LoadMoreComments {
        content_type: String,
        id: String,
        page_after: EntityLink,
    },
}

#[derive(Debug)]
pub enum JobResult {
    LoginOk(Config),
    LoginErr(String),
    FiltersOk {
        filters: Vec<NotificationFilter>,
        refreshed: Option<Config>,
    },
    FiltersErr {
        message: String,
        need_login: bool,
    },
    FeedOk {
        kind: FeedLoadKind,
        page: FeedPage,
        refreshed: Option<Config>,
    },
    FeedErr {
        message: String,
        need_login: bool,
    },
    EntityOk {
        detail: EntityDetail,
        refreshed: Option<Config>,
    },
    EntityErr {
        message: String,
        need_login: bool,
    },
    CommentsMoreOk {
        page: CommentsPage,
        refreshed: Option<Config>,
    },
    CommentsMoreErr {
        message: String,
        need_login: bool,
    },
}

pub struct App {
    pub screen: Screen,
    pub config: Config,
    pub client: MegaplanClient,
    pub should_quit: bool,

    pub login_field: LoginField,
    pub login_host: String,
    pub login_username: String,
    pub login_password: String,
    pub login_error: Option<String>,
    pub login_busy: bool,

    pub items: Vec<Notification>,
    pub selected: usize,
    pub has_more: bool,
    pub loading: bool,
    pub loading_more: bool,
    pub status: String,
    pub last_refresh: Option<Instant>,

    pub filters: Vec<NotificationFilter>,
    pub filter_picker_open: bool,
    pub filter_selected: usize,
    pub filters_loading: bool,

    pub theme_picker_open: bool,
    pub theme_selected: usize,

    pub refresh_picker_open: bool,
    pub refresh_selected: usize,

    pub logout_confirm_open: bool,

    pub feed_search_open: bool,
    /// Applied server-side search query (`q` on /notification/activity).
    pub feed_search: String,
    /// Buffer while the search dialog is open.
    pub feed_search_input: String,

    pub detail: Option<EntityDetail>,
    /// Cursor line index inside the detail card (not a blind viewport offset).
    pub detail_scroll: u16,
    /// Total wrapped lines — refreshed by the detail view each frame.
    pub detail_line_count: u16,
    /// Visible height of the detail body — for PageUp/PageDown.
    pub detail_view_height: u16,
    pub detail_loading: bool,
    pub detail_comments_loading: bool,
}

impl App {
    pub fn new(config: Config, client: MegaplanClient) -> Self {
        let logged_in = config.is_logged_in();
        let login_host = config.host.clone();
        Self {
            screen: if logged_in {
                Screen::Feed
            } else {
                Screen::Login
            },
            config,
            client,
            should_quit: false,
            login_field: LoginField::Host,
            login_host,
            login_username: String::new(),
            login_password: String::new(),
            login_error: None,
            login_busy: false,
            items: Vec::new(),
            selected: 0,
            has_more: false,
            loading: false,
            loading_more: false,
            status: if logged_in {
                "Загрузка…".into()
            } else {
                "Введите данные аккаунта Мегаплана".into()
            },
            last_refresh: None,
            filters: Vec::new(),
            filter_picker_open: false,
            filter_selected: 0,
            filters_loading: false,
            theme_picker_open: false,
            theme_selected: 0,
            refresh_picker_open: false,
            refresh_selected: 0,
            logout_confirm_open: false,
            feed_search_open: false,
            feed_search: String::new(),
            feed_search_input: String::new(),
            detail: None,
            detail_scroll: 0,
            detail_line_count: 0,
            detail_view_height: 0,
            detail_loading: false,
            detail_comments_loading: false,
        }
    }

    pub fn palette(&self) -> crate::theme::Palette {
        self.config.color_theme.palette()
    }

    pub fn bootstrap_job(&self) -> Option<Job> {
        if self.screen == Screen::Feed {
            Some(Job::LoadFilters)
        } else {
            None
        }
    }

    pub fn current_filter_title(&self) -> String {
        self.filters
            .iter()
            .find(|f| f.id == self.config.filter_id)
            .map(|f| f.display_title())
            .unwrap_or_else(|| {
                match self.config.filter_id.as_str() {
                    "all" => "Все".into(),
                    "unread" => "Непрочитанные".into(),
                    "read" => "Прочитанные".into(),
                    other if !other.is_empty() => other.to_string(),
                    _ => "Все".into(),
                }
            })
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Option<Job> {
        // Ctrl+C / Ctrl+С (same physical key on Russian layout)
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if let KeyCode::Char(c) = key.code {
                if matches!(c, 'c' | 'C' | 'с' | 'С') {
                    self.should_quit = true;
                    return None;
                }
            }
        }

        match self.screen {
            Screen::Login => self.on_login_key(key),
            Screen::Detail => self.on_detail_key(crate::keys::map_cmd_key(key)),
            Screen::Feed if self.logout_confirm_open => {
                self.on_logout_confirm_key(crate::keys::map_cmd_key(key));
                None
            }
            // Free-text search: do not remap typed characters.
            Screen::Feed if self.feed_search_open => self.on_feed_search_key(key),
            Screen::Feed if self.theme_picker_open => {
                self.on_theme_picker_key(crate::keys::map_cmd_key(key));
                None
            }
            Screen::Feed if self.refresh_picker_open => {
                self.on_refresh_picker_key(crate::keys::map_cmd_key(key));
                None
            }
            Screen::Feed if self.filter_picker_open => {
                self.on_filter_picker_key(crate::keys::map_cmd_key(key))
            }
            Screen::Feed => self.on_feed_key(crate::keys::map_cmd_key(key)),
        }
    }

    fn on_login_key(&mut self, key: KeyEvent) -> Option<Job> {
        if self.login_busy {
            return None;
        }
        match key.code {
            KeyCode::Esc => {
                self.should_quit = true;
                None
            }
            // q / й — quit without remapping the whole login input.
            KeyCode::Char('q' | 'й' | 'Й') if key.modifiers.is_empty() => {
                self.should_quit = true;
                None
            }
            KeyCode::Tab | KeyCode::Down => {
                self.login_field = match self.login_field {
                    LoginField::Host => LoginField::Username,
                    LoginField::Username => LoginField::Password,
                    LoginField::Password => LoginField::Host,
                };
                None
            }
            KeyCode::BackTab | KeyCode::Up => {
                self.login_field = match self.login_field {
                    LoginField::Host => LoginField::Password,
                    LoginField::Username => LoginField::Host,
                    LoginField::Password => LoginField::Username,
                };
                None
            }
            KeyCode::Enter => {
                if matches!(self.login_field, LoginField::Password) {
                    self.submit_login()
                } else {
                    self.login_field = match self.login_field {
                        LoginField::Host => LoginField::Username,
                        LoginField::Username => LoginField::Password,
                        LoginField::Password => LoginField::Password,
                    };
                    None
                }
            }
            KeyCode::Backspace => {
                self.edit_login_field(|s| {
                    s.pop();
                });
                None
            }
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.edit_login_field(|s| s.push(c));
                None
            }
            _ => None,
        }
    }

    fn edit_login_field(&mut self, f: impl FnOnce(&mut String)) {
        match self.login_field {
            LoginField::Host => f(&mut self.login_host),
            LoginField::Username => f(&mut self.login_username),
            LoginField::Password => f(&mut self.login_password),
        }
    }

    fn submit_login(&mut self) -> Option<Job> {
        let host = self.login_host.trim().to_string();
        let username = self.login_username.trim().to_string();
        let password = self.login_password.clone();
        if host.is_empty() || username.is_empty() || password.is_empty() {
            self.login_error = Some("Заполните host, логин и пароль".into());
            return None;
        }
        self.login_busy = true;
        self.login_error = None;
        self.status = "Авторизация…".into();
        Some(Job::Login {
            host,
            username,
            password,
        })
    }

    fn on_feed_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
                None
            }
            KeyCode::Esc => {
                self.should_quit = true;
                None
            }
            KeyCode::Char('L') => {
                self.open_logout_confirm();
                None
            }
            KeyCode::Char('/') => {
                self.open_feed_search();
                None
            }
            KeyCode::Char('f') => self.open_filter_picker(),
            KeyCode::Char('t') => {
                self.open_theme_picker();
                None
            }
            KeyCode::Char('a') => {
                self.open_refresh_picker();
                None
            }
            KeyCode::Char('v') => {
                self.toggle_layout();
                None
            }
            KeyCode::Char('r') => self.refresh_job(),
            KeyCode::Enter => self.open_selected_entity(),
            KeyCode::Char('o') => {
                self.open_selected_in_browser();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_selection(1);
                self.maybe_load_more()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_selection(-1);
                None
            }
            KeyCode::PageDown => {
                self.move_selection(10);
                self.maybe_load_more()
            }
            KeyCode::PageUp => {
                self.move_selection(-10);
                None
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_selection(10);
                self.maybe_load_more()
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_selection(-10);
                None
            }
            KeyCode::Home => {
                self.selected = 0;
                None
            }
            KeyCode::End => {
                if !self.items.is_empty() {
                    self.selected = self.items.len() - 1;
                }
                self.maybe_load_more()
            }
            _ => None,
        }
    }

    fn open_selected_entity(&mut self) -> Option<Job> {
        let Some(item) = self.items.get(self.selected) else {
            self.status = "Нет выбранного уведомления".into();
            return None;
        };
        let Some(entity) = item.subject_ref() else {
            self.status = "У уведомления нет связанной сущности".into();
            return None;
        };
        self.detail = None;
        self.detail_scroll = 0;
        self.detail_line_count = 0;
        self.detail_view_height = 0;
        self.detail_loading = true;
        self.detail_comments_loading = false;
        self.screen = Screen::Detail;
        self.status = format!("Загрузка {} #{}…", entity.content_type, entity.id);
        Some(Job::LoadEntity { entity })
    }

    fn open_selected_in_browser(&mut self) {
        let Some(item) = self.items.get(self.selected) else {
            self.status = "Нет выбранного уведомления".into();
            return;
        };
        let Some(url) = item.browser_url(&self.config.host, &self.config.filter_id) else {
            self.status = "Не удалось построить ссылку".into();
            return;
        };
        match crate::url::open_in_browser(&url) {
            Ok(()) => {
                self.status = format!("Открыто: {url}");
            }
            Err(e) => {
                self.status = e;
            }
        }
    }

    fn on_detail_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace => {
                self.screen = Screen::Feed;
                self.detail = None;
                self.detail_loading = false;
                self.detail_comments_loading = false;
                self.detail_scroll = 0;
                self.detail_line_count = 0;
                self.detail_view_height = 0;
                self.update_status_bar();
                None
            }
            KeyCode::Char('o') => {
                self.open_selected_in_browser();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_detail_cursor(1);
                self.maybe_load_more_comments()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_detail_cursor(-1);
                None
            }
            KeyCode::PageDown => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(step);
                self.maybe_load_more_comments()
            }
            KeyCode::PageUp => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(-step);
                None
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(step);
                self.maybe_load_more_comments()
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(-step);
                None
            }
            KeyCode::Home => {
                self.detail_scroll = 0;
                self.update_detail_status();
                None
            }
            KeyCode::End => {
                self.detail_scroll = self.detail_max_cursor();
                self.update_detail_status();
                self.maybe_load_more_comments()
            }
            _ => None,
        }
    }

    fn maybe_load_more_comments(&mut self) -> Option<Job> {
        let detail = self.detail.as_ref()?;
        if !detail.comments_has_more || self.detail_comments_loading || self.detail_loading {
            return None;
        }
        let near_end = self.detail_scroll as u32 + self.detail_view_height as u32 + 3
            >= self.detail_line_count as u32;
        if !near_end {
            return None;
        }
        let last = detail.comments.last()?;
        let page_after = EntityLink {
            content_type: "Comment".into(),
            id: last.id.clone(),
        };
        let content_type = detail.content_type.clone();
        let id = detail.id.clone();
        self.detail_comments_loading = true;
        self.status = format!(
            "{} · догрузка комментариев…",
            detail.title
        );
        Some(Job::LoadMoreComments {
            content_type,
            id,
            page_after,
        })
    }

    fn detail_max_cursor(&self) -> u16 {
        self.detail_line_count.saturating_sub(1)
    }

    fn detail_page_step(&self) -> u16 {
        self.detail_view_height.max(1).saturating_sub(1).max(1)
    }

    fn move_detail_cursor(&mut self, delta: i32) {
        let max = self.detail_max_cursor() as i32;
        let next = (self.detail_scroll as i32 + delta).clamp(0, max);
        self.detail_scroll = next as u16;
        self.update_detail_status();
    }

    pub(crate) fn update_detail_status(&mut self) {
        let Some(detail) = &self.detail else {
            return;
        };
        let total = self.detail_line_count.max(1);
        let line = (self.detail_scroll + 1).min(total);
        let more = if detail.comments_has_more {
            if self.detail_comments_loading {
                " · +комм…"
            } else {
                " · +комм ↓"
            }
        } else {
            ""
        };
        self.status = format!(
            "{} · {} комм.{more} · строка {line}/{total} · j/k курсор · o браузер · Esc назад",
            detail.title,
            detail.comments.len()
        );
    }

    fn toggle_layout(&mut self) {
        self.config.feed_layout = self.config.feed_layout.toggle();
        let _ = self.config.save();
        self.update_status_bar();
    }

    fn open_logout_confirm(&mut self) {
        self.filter_picker_open = false;
        self.theme_picker_open = false;
        self.refresh_picker_open = false;
        self.feed_search_open = false;
        self.logout_confirm_open = true;
    }

    fn on_logout_confirm_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                self.logout_confirm_open = false;
                self.logout();
            }
            KeyCode::Esc
            | KeyCode::Char('n')
            | KeyCode::Char('N')
            | KeyCode::Char('q')
            | KeyCode::Char('L') => {
                self.logout_confirm_open = false;
                self.update_status_bar();
            }
            _ => {}
        }
    }

    fn open_theme_picker(&mut self) {
        self.filter_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
        self.theme_picker_open = true;
        self.sync_theme_selection();
    }

    fn sync_theme_selection(&mut self) {
        self.theme_selected = crate::theme::ColorTheme::ALL
            .iter()
            .position(|t| *t == self.config.color_theme)
            .unwrap_or(0);
    }

    fn on_theme_picker_key(&mut self, key: KeyEvent) {
        use crate::theme::ColorTheme;
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('t') => {
                self.theme_picker_open = false;
                self.update_status_bar();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.theme_selected = (self.theme_selected + 1).min(ColorTheme::ALL.len() - 1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.theme_selected = self.theme_selected.saturating_sub(1);
            }
            KeyCode::Home => self.theme_selected = 0,
            KeyCode::End => self.theme_selected = ColorTheme::ALL.len() - 1,
            KeyCode::Enter => {
                if let Some(theme) = ColorTheme::ALL.get(self.theme_selected).copied() {
                    self.config.color_theme = theme;
                    let _ = self.config.save();
                }
                self.theme_picker_open = false;
                self.update_status_bar();
            }
            _ => {}
        }
    }

    fn open_refresh_picker(&mut self) {
        self.filter_picker_open = false;
        self.theme_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
        self.refresh_picker_open = true;
        self.sync_refresh_selection();
    }

    fn sync_refresh_selection(&mut self) {
        self.refresh_selected = crate::config::RefreshInterval::ALL
            .iter()
            .position(|i| *i == self.config.refresh_interval)
            .unwrap_or(0);
    }

    fn on_refresh_picker_key(&mut self, key: KeyEvent) {
        use crate::config::RefreshInterval;
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('a') => {
                self.refresh_picker_open = false;
                self.update_status_bar();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.refresh_selected =
                    (self.refresh_selected + 1).min(RefreshInterval::ALL.len() - 1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.refresh_selected = self.refresh_selected.saturating_sub(1);
            }
            KeyCode::Home => self.refresh_selected = 0,
            KeyCode::End => self.refresh_selected = RefreshInterval::ALL.len() - 1,
            KeyCode::Enter => {
                if let Some(interval) = RefreshInterval::ALL.get(self.refresh_selected).copied() {
                    self.config.refresh_interval = interval;
                    let _ = self.config.save();
                }
                self.refresh_picker_open = false;
                self.update_status_bar();
            }
            _ => {}
        }
    }

    fn open_filter_picker(&mut self) -> Option<Job> {
        self.theme_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
        self.filter_picker_open = true;
        self.sync_filter_selection();
        if self.filters.is_empty() && !self.filters_loading {
            self.filters_loading = true;
            self.status = "Загрузка фильтров…".into();
            Some(Job::LoadFilters)
        } else {
            None
        }
    }

    fn on_filter_picker_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('f') => {
                self.filter_picker_open = false;
                self.update_status_bar();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.filters.is_empty() {
                    self.filter_selected =
                        (self.filter_selected + 1).min(self.filters.len() - 1);
                }
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.filter_selected = self.filter_selected.saturating_sub(1);
                None
            }
            KeyCode::Home => {
                self.filter_selected = 0;
                None
            }
            KeyCode::End => {
                if !self.filters.is_empty() {
                    self.filter_selected = self.filters.len() - 1;
                }
                None
            }
            KeyCode::Enter => self.apply_selected_filter(),
            KeyCode::Char('r') => {
                self.filters_loading = true;
                self.status = "Обновление фильтров…".into();
                Some(Job::LoadFilters)
            }
            _ => None,
        }
    }

    fn apply_selected_filter(&mut self) -> Option<Job> {
        let Some(filter) = self.filters.get(self.filter_selected) else {
            return None;
        };
        let id = filter.id.clone();
        if id == self.config.filter_id {
            self.filter_picker_open = false;
            self.update_status_bar();
            return None;
        }
        self.config.filter_id = id;
        let _ = self.config.save();
        self.filter_picker_open = false;
        self.items.clear();
        self.selected = 0;
        self.loading = true;
        self.status = format!("Фильтр: {}…", self.current_filter_title());
        Some(self.load_feed_job(FeedLoadKind::Reset, None))
    }

    fn open_feed_search(&mut self) {
        self.filter_picker_open = false;
        self.theme_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_input = self.feed_search.clone();
        self.feed_search_open = true;
    }

    fn on_feed_search_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc => {
                self.feed_search_open = false;
                self.update_status_bar();
                None
            }
            KeyCode::Enter => {
                let next = self.feed_search_input.trim().to_string();
                self.feed_search_open = false;
                if next == self.feed_search {
                    self.update_status_bar();
                    return None;
                }
                self.feed_search = next;
                self.items.clear();
                self.selected = 0;
                self.loading = true;
                self.status = if self.feed_search.is_empty() {
                    "Сброс поиска…".into()
                } else {
                    format!("Поиск: {}…", self.feed_search)
                };
                Some(self.load_feed_job(FeedLoadKind::Reset, None))
            }
            KeyCode::Backspace => {
                self.feed_search_input.pop();
                None
            }
            KeyCode::Char('u' | 'г' | 'Г') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.feed_search_input.clear();
                None
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                self.feed_search_input.push(c);
                None
            }
            _ => None,
        }
    }

    fn feed_search_param(&self) -> Option<String> {
        let q = self.feed_search.trim();
        if q.is_empty() {
            None
        } else {
            Some(q.to_string())
        }
    }

    fn load_feed_job(&self, kind: FeedLoadKind, page_after: Option<EntityLink>) -> Job {
        Job::LoadFeed {
            kind,
            page_after,
            q: self.feed_search_param(),
        }
    }

    fn sync_filter_selection(&mut self) {
        self.filter_selected = self
            .filters
            .iter()
            .position(|f| f.id == self.config.filter_id)
            .unwrap_or(0);
    }

    fn move_selection(&mut self, delta: isize) {
        if self.items.is_empty() {
            self.selected = 0;
            return;
        }
        let len = self.items.len() as isize;
        let next = (self.selected as isize + delta).clamp(0, len - 1);
        self.selected = next as usize;
    }

    pub fn refresh_job(&mut self) -> Option<Job> {
        if self.loading || self.loading_more || self.login_busy {
            return None;
        }
        self.loading = true;
        self.status = "Обновление…".into();
        Some(self.load_feed_job(FeedLoadKind::Reset, None))
    }

    fn soft_refresh_job(&mut self) -> Option<Job> {
        if self.loading
            || self.loading_more
            || self.login_busy
            || self.filter_picker_open
            || self.theme_picker_open
            || self.refresh_picker_open
            || self.logout_confirm_open
            || self.feed_search_open
        {
            return None;
        }
        self.loading = true;
        self.status = "Автообновление…".into();
        Some(self.load_feed_job(FeedLoadKind::MergeNew, None))
    }

    fn maybe_load_more(&mut self) -> Option<Job> {
        if !self.has_more || self.loading_more || self.loading || self.items.is_empty() {
            return None;
        }
        let near_end = self.selected + 5 >= self.items.len();
        if !near_end {
            return None;
        }
        let page_after = self.items.last().map(|n| n.link());
        self.loading_more = true;
        self.status = "Догрузка…".into();
        Some(self.load_feed_job(FeedLoadKind::More, page_after))
    }

    pub fn tick_job(&mut self) -> Option<Job> {
        if self.screen != Screen::Feed
            || self.loading
            || self.loading_more
            || self.login_busy
            || self.detail_loading
            || self.filter_picker_open
            || self.theme_picker_open
            || self.refresh_picker_open
            || self.logout_confirm_open
            || self.feed_search_open
        {
            return None;
        }
        let interval = self.config.refresh_interval.duration();
        let due = match self.last_refresh {
            Some(t) => t.elapsed() >= interval,
            None => false,
        };
        if due {
            self.soft_refresh_job()
        } else {
            None
        }
    }

    fn update_status_bar(&mut self) {
        let count = self.items.len();
        let filter = self.current_filter_title();
        let layout = self.config.feed_layout.label();
        let theme = self.config.color_theme.label();
        let refresh = self.config.refresh_interval.label();
        let search = if self.feed_search.is_empty() {
            String::new()
        } else {
            format!(" · поиск «{}»", self.feed_search)
        };
        self.status = format!(
            "[{filter}] · {count} · {layout} · {theme} · авто {refresh}{search} · / поиск · Enter · o · f · t · a · v · r · L · q"
        );
    }

    pub fn apply_result(&mut self, result: JobResult) -> Option<Job> {
        match result {
            JobResult::LoginOk(cfg) => {
                self.login_busy = false;
                self.login_password.clear();
                self.login_error = None;
                self.config = cfg;
                if let Err(e) = self.config.save() {
                    self.status = format!("Вошли, но не сохранили конфиг: {e}");
                } else {
                    self.status = "Вход выполнен".into();
                }
                self.screen = Screen::Feed;
                self.items.clear();
                self.filters.clear();
                self.selected = 0;
                self.filters_loading = true;
                Some(Job::LoadFilters)
            }
            JobResult::LoginErr(msg) => {
                self.login_busy = false;
                self.login_error = Some(msg.clone());
                self.status = msg;
                None
            }
            JobResult::FiltersOk { filters, refreshed } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.filters_loading = false;
                self.filters = filters;
                if !self.filters.iter().any(|f| f.id == self.config.filter_id) {
                    if let Some(all) = self.filters.iter().find(|f| f.id == "all") {
                        self.config.filter_id = all.id.clone();
                        let _ = self.config.save();
                    } else if let Some(first) = self.filters.first() {
                        self.config.filter_id = first.id.clone();
                        let _ = self.config.save();
                    }
                }
                self.sync_filter_selection();
                if self.filter_picker_open {
                    self.status = format!("Фильтры: {} шт. · Enter выбрать · Esc", self.filters.len());
                    None
                } else {
                    self.loading = true;
                    self.status = format!("Фильтр: {}…", self.current_filter_title());
                    Some(self.load_feed_job(FeedLoadKind::Reset, None))
                }
            }
            JobResult::FiltersErr {
                message,
                need_login,
            } => {
                self.filters_loading = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                    None
                } else if !self.filter_picker_open {
                    // Still try to load feed with saved filter id.
                    self.loading = true;
                    Some(self.load_feed_job(FeedLoadKind::Reset, None))
                } else {
                    None
                }
            }
            JobResult::FeedOk {
                kind,
                page,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.loading = false;
                self.loading_more = false;
                self.last_refresh = Some(Instant::now());

                match kind {
                    FeedLoadKind::Reset => {
                        self.has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(
                                !page.items.is_empty() && page.items.len() as u32 >= PAGE_LIMIT,
                            );
                        let stay_top = self.selected == 0;
                        let old_id = self.items.get(self.selected).map(|n| n.id.clone());
                        self.items = page.items;
                        if stay_top || old_id.is_none() {
                            self.selected = 0;
                        } else if let Some(id) = old_id {
                            self.selected = self
                                .items
                                .iter()
                                .position(|n| n.id == id)
                                .unwrap_or(0);
                        }
                    }
                    FeedLoadKind::MergeNew => {
                        let existing: std::collections::HashSet<_> =
                            self.items.iter().map(|n| n.id.clone()).collect();
                        let mut new_items: Vec<_> = page
                            .items
                            .into_iter()
                            .filter(|n| !existing.contains(&n.id))
                            .collect();
                        if !new_items.is_empty() {
                            let added = new_items.len();
                            new_items.append(&mut self.items);
                            self.items = new_items;
                            if self.selected > 0 {
                                self.selected += added;
                            }
                        }
                    }
                    FeedLoadKind::More => {
                        self.has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(
                                !page.items.is_empty() && page.items.len() as u32 >= PAGE_LIMIT,
                            );
                        let existing: std::collections::HashSet<_> =
                            self.items.iter().map(|n| n.id.clone()).collect();
                        for item in page.items {
                            if !existing.contains(&item.id) {
                                self.items.push(item);
                            }
                        }
                    }
                }

                self.update_status_bar();
                None
            }
            JobResult::FeedErr {
                message,
                need_login,
            } => {
                self.loading = false;
                self.loading_more = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
            JobResult::EntityOk { detail, refreshed } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.detail_loading = false;
                self.detail_comments_loading = false;
                self.detail_scroll = 0;
                self.detail_line_count = 0;
                self.detail = Some(detail);
                self.screen = Screen::Detail;
                self.update_detail_status();
                None
            }
            JobResult::EntityErr {
                message,
                need_login,
            } => {
                self.detail_loading = false;
                self.detail_comments_loading = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                } else {
                    self.screen = Screen::Feed;
                    self.detail = None;
                }
                None
            }
            JobResult::CommentsMoreOk { page, refreshed } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.detail_comments_loading = false;
                if let Some(detail) = self.detail.as_mut() {
                    let existing: std::collections::HashSet<_> =
                        detail.comments.iter().map(|c| c.id.clone()).collect();
                    for c in page.items {
                        if !existing.contains(&c.id) {
                            detail.comments.push(c);
                        }
                    }
                    detail.comments_has_more = page.has_more;
                }
                self.update_detail_status();
                None
            }
            JobResult::CommentsMoreErr {
                message,
                need_login,
            } => {
                self.detail_comments_loading = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
        }
    }

    fn logout(&mut self) {
        self.reset_session();
        self.login_error = None;
        self.status = "Вы вышли из аккаунта".into();
    }

    fn force_relogin(&mut self, message: String) {
        self.reset_session();
        self.login_error = Some(message);
    }

    fn reset_session(&mut self) {
        self.config.clear_tokens();
        let _ = self.config.save();
        self.items.clear();
        self.selected = 0;
        self.has_more = false;
        self.loading = false;
        self.loading_more = false;
        self.last_refresh = None;
        self.filters.clear();
        self.filter_selected = 0;
        self.filter_picker_open = false;
        self.filters_loading = false;
        self.theme_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
        self.feed_search.clear();
        self.feed_search_input.clear();
        self.detail = None;
        self.detail_scroll = 0;
        self.detail_line_count = 0;
        self.detail_view_height = 0;
        self.detail_loading = false;
        self.detail_comments_loading = false;
        self.login_host = self.config.host.clone();
        self.login_username.clear();
        self.login_password.clear();
        self.login_busy = false;
        self.login_field = if self.login_host.is_empty() {
            LoginField::Host
        } else {
            LoginField::Username
        };
        self.screen = Screen::Login;
    }
}

pub async fn run_job(client: &MegaplanClient, cfg: &Config, job: Job) -> JobResult {
    match job {
        Job::Login {
            host,
            username,
            password,
        } => match client.login(&host, &username, &password, cfg).await {
            Ok(cfg) => JobResult::LoginOk(cfg),
            Err(e) => JobResult::LoginErr(format_err(e)),
        },
        Job::LoadFilters => match client.filters(cfg).await {
            Ok((filters, refreshed)) => JobResult::FiltersOk { filters, refreshed },
            Err(ApiError::Unauthorized) => JobResult::FiltersErr {
                message: "Сессия истекла — войдите снова".into(),
                need_login: true,
            },
            Err(e) => JobResult::FiltersErr {
                message: format_err(e),
                need_login: false,
            },
        },
        Job::LoadFeed {
            kind,
            page_after,
            q,
        } => {
            match client
                .activity(cfg, PAGE_LIMIT, page_after.as_ref(), q.as_deref())
                .await
            {
                Ok((page, refreshed)) => JobResult::FeedOk {
                    kind,
                    page,
                    refreshed,
                },
                Err(ApiError::Unauthorized) => JobResult::FeedErr {
                    message: "Сессия истекла — войдите снова".into(),
                    need_login: true,
                },
                Err(e) => JobResult::FeedErr {
                    message: format_err(e),
                    need_login: false,
                },
            }
        }
        Job::LoadEntity { entity } => match client.entity_detail(cfg, &entity).await {
            Ok((detail, refreshed)) => JobResult::EntityOk { detail, refreshed },
            Err(ApiError::Unauthorized) => JobResult::EntityErr {
                message: "Сессия истекла — войдите снова".into(),
                need_login: true,
            },
            Err(e) => JobResult::EntityErr {
                message: format_err(e),
                need_login: false,
            },
        },
        Job::LoadMoreComments {
            content_type,
            id,
            page_after,
        } => match client
            .entity_comments(cfg, &content_type, &id, Some(&page_after))
            .await
        {
            Ok((page, refreshed)) => JobResult::CommentsMoreOk { page, refreshed },
            Err(ApiError::Unauthorized) => JobResult::CommentsMoreErr {
                message: "Сессия истекла — войдите снова".into(),
                need_login: true,
            },
            Err(e) => JobResult::CommentsMoreErr {
                message: format_err(e),
                need_login: false,
            },
        },
    }
}

fn format_err(err: ApiError) -> String {
    match err {
        ApiError::Unauthorized => "Не авторизован".into(),
        ApiError::Http { status, body } => {
            let short = body.chars().take(120).collect::<String>();
            format!("HTTP {status}: {short}")
        }
        ApiError::Reqwest(e) => format!("Сеть: {e}"),
        ApiError::Json(e) => format!("JSON: {e}"),
    }
}
