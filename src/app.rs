use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::api::chats::{ChatItem, ChatsPage, CHATS_PAGE_LIMIT, CHATS_SEARCH_LIMIT};
use crate::api::client::MegaplanClient;
use crate::api::entity::{CommentsPage, EntityDetail};
use crate::api::feed::FeedPage;
use crate::api::processes::{
    DealItem, DealsPage, ProcessFilterItem, ProgramItem, DEALS_PAGE_LIMIT,
};
use crate::api::types::{EntityLink, Notification, NotificationFilter};
use crate::api::ApiError;
use crate::config::Config;
use crate::url::EntityRef;

pub const PAGE_LIMIT: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Login,
    Feed,
    Chats,
    Processes,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailReturn {
    Feed,
    Chats,
    Processes,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatLoadKind {
    Reset,
    More,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealLoadKind {
    Reset,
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
    LoadChats {
        kind: ChatLoadKind,
        page_after: Option<EntityLink>,
        q: Option<String>,
    },
    LoadPrograms,
    LoadProcessFilters {
        program_id: String,
    },
    LoadDeals {
        kind: DealLoadKind,
        page_after: Option<EntityLink>,
    },
    LoadEntity {
        entity: EntityRef,
    },
    /// Create/reopen a private Topic with an employee, then open its detail.
    StartChat {
        employee_id: String,
    },
    LoadMoreComments {
        content_type: String,
        id: String,
        page_after: EntityLink,
    },
    /// Mark the selected topic read without opening it.
    MarkChatRead {
        id: String,
        unread_count: u64,
    },
    /// Set Topic notifications (`subscribed`) on or off.
    SetTopicSubscribed {
        id: String,
        subscribed: bool,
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
    ChatsOk {
        kind: ChatLoadKind,
        page: ChatsPage,
        refreshed: Option<Config>,
    },
    ChatsErr {
        message: String,
        need_login: bool,
    },
    ProgramsOk {
        programs: Vec<ProgramItem>,
        refreshed: Option<Config>,
    },
    ProgramsErr {
        message: String,
        need_login: bool,
    },
    ProcessFiltersOk {
        filters: Vec<ProcessFilterItem>,
        refreshed: Option<Config>,
    },
    ProcessFiltersErr {
        message: String,
        need_login: bool,
    },
    DealsOk {
        kind: DealLoadKind,
        page: DealsPage,
        refreshed: Option<Config>,
    },
    DealsErr {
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
    ChatReadOk {
        id: String,
        refreshed: Option<Config>,
    },
    ChatReadErr {
        id: String,
        unread: bool,
        unread_count: u64,
        message: String,
        need_login: bool,
    },
    TopicSubscribedOk {
        id: String,
        subscribed: bool,
        refreshed: Option<Config>,
    },
    TopicSubscribedErr {
        id: String,
        /// Value to restore after a failed toggle.
        subscribed: bool,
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

    pub chat_items: Vec<ChatItem>,
    pub chat_selected: usize,
    pub chat_has_more: bool,
    pub chat_loading: bool,
    pub chat_loading_more: bool,
    pub chats_loaded: bool,
    pub chat_search_open: bool,
    /// Applied server-side chat search (`querySearch` via /autocomplete).
    pub chat_search: String,
    pub chat_search_input: String,
    /// Topic id whose mark-as-read request is in flight.
    pub chat_reading_id: Option<String>,
    /// Topic id whose notification toggle is in flight.
    pub chat_subscribing_id: Option<String>,

    pub programs: Vec<ProgramItem>,
    pub scheme_picker_open: bool,
    pub scheme_selected: usize,
    pub programs_loading: bool,

    pub process_filters: Vec<ProcessFilterItem>,
    pub process_filter_picker_open: bool,
    pub process_filter_selected: usize,
    pub process_filters_loading: bool,

    pub deal_items: Vec<DealItem>,
    pub deal_selected: usize,
    pub deal_has_more: bool,
    pub deal_loading: bool,
    pub deal_loading_more: bool,
    pub processes_loaded: bool,

    pub detail: Option<EntityDetail>,
    /// Where Esc from detail returns (`Feed`, `Chats`, or `Processes`).
    pub detail_return: DetailReturn,
    /// Cursor line index inside the detail card (not a blind viewport offset).
    pub detail_scroll: u16,
    /// Total wrapped lines — refreshed by the detail view each frame.
    pub detail_line_count: u16,
    /// Visible height of the detail body — for PageUp/PageDown.
    pub detail_view_height: u16,
    pub detail_loading: bool,
    pub detail_comments_loading: bool,
    /// Open a chat on the latest messages.
    pub detail_stick_bottom: bool,
    /// Older chat messages were prepended; keep the cursor on the same lines.
    pub detail_prepend_scroll: bool,
    /// After prepending older chat messages, stay at the top.
    pub detail_prepend_to_top: bool,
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
            chat_items: Vec::new(),
            chat_selected: 0,
            chat_has_more: false,
            chat_loading: false,
            chat_loading_more: false,
            chats_loaded: false,
            chat_search_open: false,
            chat_search: String::new(),
            chat_search_input: String::new(),
            chat_reading_id: None,
            chat_subscribing_id: None,
            programs: Vec::new(),
            scheme_picker_open: false,
            scheme_selected: 0,
            programs_loading: false,
            process_filters: Vec::new(),
            process_filter_picker_open: false,
            process_filter_selected: 0,
            process_filters_loading: false,
            deal_items: Vec::new(),
            deal_selected: 0,
            deal_has_more: false,
            deal_loading: false,
            deal_loading_more: false,
            processes_loaded: false,
            detail: None,
            detail_return: DetailReturn::Feed,
            detail_scroll: 0,
            detail_line_count: 0,
            detail_view_height: 0,
            detail_loading: false,
            detail_comments_loading: false,
            detail_stick_bottom: false,
            detail_prepend_scroll: false,
            detail_prepend_to_top: false,
        }
    }

    pub fn detail_is_chat(&self) -> bool {
        self.detail
            .as_ref()
            .is_some_and(|d| d.content_type == "Topic")
            || (self.detail_loading && self.detail_return == DetailReturn::Chats)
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
            Screen::Feed | Screen::Chats | Screen::Processes | Screen::Detail
                if self.theme_picker_open =>
            {
                self.on_theme_picker_key(crate::keys::map_cmd_key(key));
                None
            }
            Screen::Detail => self.on_detail_key(crate::keys::map_cmd_key(key)),
            Screen::Feed | Screen::Chats | Screen::Processes if self.logout_confirm_open => {
                self.on_logout_confirm_key(crate::keys::map_cmd_key(key));
                None
            }
            // Free-text search: do not remap typed characters.
            Screen::Feed if self.feed_search_open => self.on_feed_search_key(key),
            Screen::Feed if self.refresh_picker_open => {
                self.on_refresh_picker_key(crate::keys::map_cmd_key(key));
                None
            }
            Screen::Feed if self.filter_picker_open => {
                self.on_filter_picker_key(crate::keys::map_cmd_key(key))
            }
            Screen::Feed => self.on_feed_key(crate::keys::map_cmd_key(key)),
            Screen::Chats if self.chat_search_open => self.on_chat_search_key(key),
            Screen::Chats => self.on_chats_key(crate::keys::map_cmd_key(key)),
            Screen::Processes if self.scheme_picker_open => {
                self.on_scheme_picker_key(crate::keys::map_cmd_key(key))
            }
            Screen::Processes if self.process_filter_picker_open => {
                self.on_process_filter_picker_key(crate::keys::map_cmd_key(key))
            }
            Screen::Processes => self.on_processes_key(crate::keys::map_cmd_key(key)),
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
            KeyCode::Tab => self.switch_to_chats(),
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

    fn on_chats_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                None
            }
            KeyCode::Tab => self.switch_to_processes(),
            KeyCode::Char('L') => {
                self.open_logout_confirm();
                None
            }
            KeyCode::Char('/') => {
                self.open_chat_search();
                None
            }
            KeyCode::Char('t') => {
                self.open_theme_picker();
                None
            }
            KeyCode::Char('r') => self.refresh_chats_job(),
            KeyCode::Enter => self.open_selected_chat(),
            KeyCode::Char(' ') => self.mark_selected_chat_read(),
            KeyCode::Char('n') => self.toggle_selected_chat_notifications(),
            KeyCode::Char('o') => {
                self.open_selected_chat_in_browser();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_chat_selection(1);
                self.maybe_load_more_chats()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_chat_selection(-1);
                None
            }
            KeyCode::PageDown => {
                self.move_chat_selection(10);
                self.maybe_load_more_chats()
            }
            KeyCode::PageUp => {
                self.move_chat_selection(-10);
                None
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_chat_selection(10);
                self.maybe_load_more_chats()
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_chat_selection(-10);
                None
            }
            KeyCode::Home => {
                self.chat_selected = 0;
                None
            }
            KeyCode::End => {
                if !self.chat_items.is_empty() {
                    self.chat_selected = self.chat_items.len() - 1;
                }
                self.maybe_load_more_chats()
            }
            _ => None,
        }
    }

    fn switch_to_chats(&mut self) -> Option<Job> {
        self.close_feed_overlays();
        self.close_process_overlays();
        self.chat_search_open = false;
        self.screen = Screen::Chats;
        if !self.chats_loaded {
            self.chat_loading = true;
            self.status = "Загрузка чатов…".into();
            Some(self.load_chats_job(ChatLoadKind::Reset, None))
        } else {
            self.update_chats_status_bar();
            None
        }
    }

    fn switch_to_processes(&mut self) -> Option<Job> {
        self.chat_search_open = false;
        self.close_process_overlays();
        self.screen = Screen::Processes;
        self.enter_processes()
    }

    fn switch_to_feed(&mut self) {
        self.chat_search_open = false;
        self.close_process_overlays();
        self.screen = Screen::Feed;
        self.update_status_bar();
    }

    fn close_feed_overlays(&mut self) {
        self.filter_picker_open = false;
        self.theme_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
    }

    fn close_process_overlays(&mut self) {
        self.scheme_picker_open = false;
        self.process_filter_picker_open = false;
        self.theme_picker_open = false;
        self.logout_confirm_open = false;
    }

    fn enter_processes(&mut self) -> Option<Job> {
        if self.config.process_program_id.is_empty() || self.programs.is_empty() {
            self.programs_loading = true;
            self.status = "Загрузка схем…".into();
            Some(Job::LoadPrograms)
        } else if !self.processes_loaded {
            self.deal_loading = true;
            self.status = format!("Загрузка процессов · {}…", self.current_program_title());
            Some(self.load_deals_job(DealLoadKind::Reset, None))
        } else {
            self.update_processes_status_bar();
            None
        }
    }

    fn on_processes_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                None
            }
            KeyCode::Tab => {
                self.switch_to_feed();
                None
            }
            KeyCode::Char('L') => {
                self.open_logout_confirm();
                None
            }
            KeyCode::Char('s') => self.open_scheme_picker(),
            KeyCode::Char('f') => self.open_process_filter_picker(),
            KeyCode::Char('t') => {
                self.open_theme_picker();
                None
            }
            KeyCode::Char('r') => self.refresh_deals_job(),
            KeyCode::Enter => self.open_selected_deal(),
            KeyCode::Char('o') => {
                self.open_selected_deal_in_browser();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_deal_selection(1);
                self.maybe_load_more_deals()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_deal_selection(-1);
                None
            }
            KeyCode::PageDown => {
                self.move_deal_selection(10);
                self.maybe_load_more_deals()
            }
            KeyCode::PageUp => {
                self.move_deal_selection(-10);
                None
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_deal_selection(10);
                self.maybe_load_more_deals()
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.move_deal_selection(-10);
                None
            }
            KeyCode::Home => {
                self.deal_selected = 0;
                None
            }
            KeyCode::End => {
                if !self.deal_items.is_empty() {
                    self.deal_selected = self.deal_items.len() - 1;
                }
                self.maybe_load_more_deals()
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
        self.begin_detail(DetailReturn::Feed, entity)
    }

    fn mark_selected_chat_read(&mut self) -> Option<Job> {
        let Some(item) = self.chat_items.get(self.chat_selected) else {
            self.status = "Нет выбранного чата".into();
            return None;
        };
        if !item.is_topic() {
            self.status = "Сначала откройте чат с сотрудником · Enter".into();
            return None;
        }
        if self.chat_reading_id.is_some() {
            return None;
        }
        if !item.unread && item.unread_count == 0 {
            self.status = format!("«{}» уже прочитан", item.title);
            return None;
        }
        let id = item.id.clone();
        let title = item.title.clone();
        let unread_count = item.unread_count;
        if let Some(chat) = self.chat_items.get_mut(self.chat_selected) {
            chat.unread = false;
            chat.unread_count = 0;
        }
        self.chat_reading_id = Some(id.clone());
        self.status = format!("Прочтение «{title}»…");
        Some(Job::MarkChatRead { id, unread_count })
    }

    fn toggle_selected_chat_notifications(&mut self) -> Option<Job> {
        let Some(item) = self.chat_items.get(self.chat_selected) else {
            self.status = "Нет выбранного чата".into();
            return None;
        };
        if !item.is_topic() {
            self.status = "Сначала откройте чат с сотрудником · Enter".into();
            return None;
        }
        let id = item.id.clone();
        let title = item.title.clone();
        let subscribed = !item.subscribed;
        self.begin_topic_subscribe(id, title, subscribed)
    }

    fn toggle_open_chat_notifications(&mut self) -> Option<Job> {
        let Some(detail) = self.detail.as_ref() else {
            return None;
        };
        if detail.content_type != "Topic" {
            return None;
        }
        let id = detail.id.clone();
        let title = detail.title.clone();
        let subscribed = !detail.subscribed;
        self.begin_topic_subscribe(id, title, subscribed)
    }

    fn begin_topic_subscribe(&mut self, id: String, title: String, subscribed: bool) -> Option<Job> {
        if self.chat_subscribing_id.is_some() {
            return None;
        }
        self.set_topic_subscribed_local(&id, subscribed);
        self.chat_subscribing_id = Some(id.clone());
        self.status = if subscribed {
            format!("Включение уведомлений «{title}»…")
        } else {
            format!("Отключение уведомлений «{title}»…")
        };
        Some(Job::SetTopicSubscribed { id, subscribed })
    }

    fn set_topic_subscribed_local(&mut self, id: &str, subscribed: bool) {
        if let Some(chat) = self.chat_items.iter_mut().find(|c| c.id == id && c.is_topic()) {
            chat.subscribed = subscribed;
        }
        if let Some(detail) = self.detail.as_mut() {
            if detail.content_type == "Topic" && detail.id == id {
                detail.subscribed = subscribed;
            }
        }
    }

    fn open_selected_chat(&mut self) -> Option<Job> {
        let Some(item) = self.chat_items.get(self.chat_selected) else {
            self.status = "Нет выбранного чата".into();
            return None;
        };
        if !item.is_topic() {
            let employee_id = item.id.clone();
            self.detail = None;
            self.detail_return = DetailReturn::Chats;
            self.detail_scroll = 0;
            self.detail_line_count = 0;
            self.detail_view_height = 0;
            self.detail_loading = true;
            self.detail_comments_loading = false;
            self.detail_stick_bottom = false;
            self.detail_prepend_scroll = false;
            self.detail_prepend_to_top = false;
            self.screen = Screen::Detail;
            self.status = format!("Открытие чата с {}…", item.title);
            return Some(Job::StartChat { employee_id });
        }
        let link = item.link();
        let entity = EntityRef {
            content_type: link.content_type,
            id: link.id,
            subject: None,
        };
        self.begin_detail(DetailReturn::Chats, entity)
    }

    fn begin_detail(&mut self, ret: DetailReturn, entity: EntityRef) -> Option<Job> {
        self.detail = None;
        self.detail_return = ret;
        self.detail_scroll = 0;
        self.detail_line_count = 0;
        self.detail_view_height = 0;
        self.detail_loading = true;
        self.detail_comments_loading = false;
        self.detail_stick_bottom = false;
        self.detail_prepend_scroll = false;
        self.detail_prepend_to_top = false;
        self.screen = Screen::Detail;
        self.status = if entity.content_type == "Topic" {
            let title = self
                .chat_items
                .iter()
                .find(|c| c.id == entity.id)
                .map(|c| c.title.as_str())
                .unwrap_or(entity.id.as_str());
            format!("Загрузка чата «{title}»…")
        } else {
            format!("Загрузка {} #{}…", entity.content_type, entity.id)
        };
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
        self.open_url(&url);
    }

    fn open_selected_chat_in_browser(&mut self) {
        let Some(item) = self.chat_items.get(self.chat_selected) else {
            self.status = "Нет выбранного чата".into();
            return;
        };
        let url = item.browser_url(&self.config.host);
        self.open_url(&url);
    }

    fn open_selected_deal(&mut self) -> Option<Job> {
        let Some(item) = self.deal_items.get(self.deal_selected) else {
            self.status = "Нет выбранного процесса".into();
            return None;
        };
        let link = item.link();
        let entity = EntityRef {
            content_type: link.content_type,
            id: link.id,
            subject: None,
        };
        self.begin_detail(DetailReturn::Processes, entity)
    }

    fn open_selected_deal_in_browser(&mut self) {
        let Some(item) = self.deal_items.get(self.deal_selected) else {
            self.status = "Нет выбранного процесса".into();
            return;
        };
        let url = item.browser_url(&self.config.host);
        self.open_url(&url);
    }

    fn open_detail_in_browser(&mut self) {
        if matches!(
            self.detail_return,
            DetailReturn::Chats | DetailReturn::Processes
        ) {
            if let Some(detail) = &self.detail {
                let entity = EntityRef {
                    content_type: detail.content_type.clone(),
                    id: detail.id.clone(),
                    subject: None,
                };
                if let Some(url) = crate::url::entity_browser_url(&self.config.host, &entity) {
                    self.open_url(&url);
                    return;
                }
            }
        }
        self.open_selected_in_browser();
    }

    fn open_url(&mut self, url: &str) {
        match crate::url::open_in_browser(url) {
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
                let ret = self.detail_return;
                self.detail = None;
                self.detail_loading = false;
                self.detail_comments_loading = false;
                self.detail_stick_bottom = false;
                self.detail_prepend_scroll = false;
                self.detail_prepend_to_top = false;
                self.detail_scroll = 0;
                self.detail_line_count = 0;
                self.detail_view_height = 0;
                match ret {
                    DetailReturn::Feed => {
                        self.screen = Screen::Feed;
                        self.update_status_bar();
                    }
                    DetailReturn::Chats => {
                        self.screen = Screen::Chats;
                        self.update_chats_status_bar();
                    }
                    DetailReturn::Processes => {
                        self.screen = Screen::Processes;
                        self.update_processes_status_bar();
                    }
                }
                None
            }
            KeyCode::Char('o') => {
                self.open_detail_in_browser();
                None
            }
            KeyCode::Char('t') => {
                self.open_theme_picker();
                None
            }
            KeyCode::Char('n') => self.toggle_open_chat_notifications(),
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_detail_cursor(1);
                self.maybe_load_more_comments()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_detail_cursor(-1);
                self.maybe_load_more_comments()
            }
            KeyCode::PageDown => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(step);
                self.maybe_load_more_comments()
            }
            KeyCode::PageUp => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(-step);
                self.maybe_load_more_comments()
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(step);
                self.maybe_load_more_comments()
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let step = self.detail_page_step() as i32;
                self.move_detail_cursor(-step);
                self.maybe_load_more_comments()
            }
            KeyCode::Home => {
                self.detail_scroll = 0;
                self.update_detail_status();
                self.maybe_load_more_comments()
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
        let chat = detail.content_type == "Topic";
        let near_edge = if chat {
            self.detail_scroll <= 3
        } else {
            self.detail_scroll as u32 + self.detail_view_height as u32 + 3
                >= self.detail_line_count as u32
        };
        if !near_edge {
            return None;
        }
        let anchor = if chat {
            detail.comments.first()?
        } else {
            detail.comments.last()?
        };
        let page_after = EntityLink {
            content_type: "Comment".into(),
            id: anchor.id.clone(),
        };
        let content_type = detail.content_type.clone();
        let id = detail.id.clone();
        self.detail_comments_loading = true;
        self.detail_prepend_to_top = chat && self.detail_scroll <= 3;
        self.status = if chat {
            format!("{} · догрузка сообщений…", detail.title)
        } else {
            format!("{} · догрузка комментариев…", detail.title)
        };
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
        let chat = detail.content_type == "Topic";
        let more = if detail.comments_has_more {
            if self.detail_comments_loading {
                if chat { " · раньше…" } else { " · +комм…" }
            } else if chat {
                " · раньше ↑"
            } else {
                " · +комм ↓"
            }
        } else {
            ""
        };
        let back = match self.detail_return {
            DetailReturn::Feed => "лента",
            DetailReturn::Chats => "чаты",
            DetailReturn::Processes => "процессы",
        };
        let unit = if chat { "сообщ." } else { "комм." };
        let notify = if chat { " · n уведомления" } else { "" };
        self.status = format!(
            "{} · {} {unit}{more} · строка {line}/{total} · j/k курсор{notify} · o браузер · Esc {back}",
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
        self.chat_search_open = false;
        self.scheme_picker_open = false;
        self.process_filter_picker_open = false;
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
                self.refresh_list_status();
            }
            _ => {}
        }
    }

    fn refresh_list_status(&mut self) {
        match self.screen {
            Screen::Chats => self.update_chats_status_bar(),
            Screen::Processes => self.update_processes_status_bar(),
            _ => self.update_status_bar(),
        }
    }

    fn open_theme_picker(&mut self) {
        self.filter_picker_open = false;
        self.refresh_picker_open = false;
        self.logout_confirm_open = false;
        self.feed_search_open = false;
        self.chat_search_open = false;
        self.scheme_picker_open = false;
        self.process_filter_picker_open = false;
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
                self.close_theme_picker();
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
                self.close_theme_picker();
            }
            _ => {}
        }
    }

    fn close_theme_picker(&mut self) {
        self.theme_picker_open = false;
        match self.screen {
            Screen::Detail => self.update_detail_status(),
            Screen::Chats => self.update_chats_status_bar(),
            Screen::Processes => self.update_processes_status_bar(),
            _ => self.update_status_bar(),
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

    fn open_chat_search(&mut self) {
        self.logout_confirm_open = false;
        self.chat_search_input = self.chat_search.clone();
        self.chat_search_open = true;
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

    fn on_chat_search_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc => {
                self.chat_search_open = false;
                self.update_chats_status_bar();
                None
            }
            KeyCode::Enter => {
                let next = self.chat_search_input.trim().to_string();
                self.chat_search_open = false;
                if next == self.chat_search {
                    self.update_chats_status_bar();
                    return None;
                }
                self.chat_search = next;
                self.chat_items.clear();
                self.chat_selected = 0;
                self.chat_loading = true;
                self.status = if self.chat_search.is_empty() {
                    "Сброс поиска чатов…".into()
                } else {
                    format!("Поиск чатов: {}…", self.chat_search)
                };
                Some(self.load_chats_job(ChatLoadKind::Reset, None))
            }
            KeyCode::Backspace => {
                self.chat_search_input.pop();
                None
            }
            KeyCode::Char('u' | 'г' | 'Г') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.chat_search_input.clear();
                None
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                self.chat_search_input.push(c);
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

    fn chat_search_param(&self) -> Option<String> {
        let q = self.chat_search.trim();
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

    fn load_chats_job(&self, kind: ChatLoadKind, page_after: Option<EntityLink>) -> Job {
        Job::LoadChats {
            kind,
            page_after,
            q: self.chat_search_param(),
        }
    }

    fn load_deals_job(&self, kind: DealLoadKind, page_after: Option<EntityLink>) -> Job {
        Job::LoadDeals { kind, page_after }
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

    fn move_chat_selection(&mut self, delta: isize) {
        if self.chat_items.is_empty() {
            self.chat_selected = 0;
            return;
        }
        let len = self.chat_items.len() as isize;
        let next = (self.chat_selected as isize + delta).clamp(0, len - 1);
        self.chat_selected = next as usize;
    }

    fn move_deal_selection(&mut self, delta: isize) {
        if self.deal_items.is_empty() {
            self.deal_selected = 0;
            return;
        }
        let len = self.deal_items.len() as isize;
        let next = (self.deal_selected as isize + delta).clamp(0, len - 1);
        self.deal_selected = next as usize;
    }

    pub fn refresh_job(&mut self) -> Option<Job> {
        if self.loading || self.loading_more || self.login_busy {
            return None;
        }
        self.loading = true;
        self.status = "Обновление…".into();
        Some(self.load_feed_job(FeedLoadKind::Reset, None))
    }

    fn refresh_chats_job(&mut self) -> Option<Job> {
        if self.chat_loading || self.chat_loading_more || self.login_busy {
            return None;
        }
        self.chat_loading = true;
        self.status = if self.chat_search.is_empty() {
            "Обновление чатов…".into()
        } else {
            format!("Обновление поиска «{}»…", self.chat_search)
        };
        Some(self.load_chats_job(ChatLoadKind::Reset, None))
    }

    fn refresh_deals_job(&mut self) -> Option<Job> {
        if self.deal_loading || self.deal_loading_more || self.login_busy {
            return None;
        }
        if self.config.process_program_id.is_empty() {
            self.programs_loading = true;
            self.status = "Загрузка схем…".into();
            return Some(Job::LoadPrograms);
        }
        self.deal_loading = true;
        self.status = format!(
            "Обновление процессов · {}…",
            self.current_program_title()
        );
        Some(self.load_deals_job(DealLoadKind::Reset, None))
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

    fn maybe_load_more_chats(&mut self) -> Option<Job> {
        if !self.chat_has_more
            || self.chat_loading_more
            || self.chat_loading
            || self.chat_items.is_empty()
        {
            return None;
        }
        let near_end = self.chat_selected + 5 >= self.chat_items.len();
        if !near_end {
            return None;
        }
        // Cursor must be a regular chat — corporate (pinned-for-all) live outside attachedFirst.
        let page_after = self
            .chat_items
            .iter()
            .rev()
            .find(|c| !c.pinned_for_all)
            .map(|c| c.link());
        self.chat_loading_more = true;
        self.status = "Догрузка чатов…".into();
        Some(self.load_chats_job(ChatLoadKind::More, page_after))
    }

    fn maybe_load_more_deals(&mut self) -> Option<Job> {
        if !self.deal_has_more
            || self.deal_loading_more
            || self.deal_loading
            || self.deal_items.is_empty()
        {
            return None;
        }
        let near_end = self.deal_selected + 5 >= self.deal_items.len();
        if !near_end {
            return None;
        }
        let page_after = self.deal_items.last().map(|d| d.link());
        self.deal_loading_more = true;
        self.status = "Догрузка процессов…".into();
        Some(self.load_deals_job(DealLoadKind::More, page_after))
    }

    fn open_scheme_picker(&mut self) -> Option<Job> {
        self.process_filter_picker_open = false;
        self.theme_picker_open = false;
        self.logout_confirm_open = false;
        self.scheme_picker_open = true;
        self.sync_scheme_selection();
        if self.programs.is_empty() && !self.programs_loading {
            self.programs_loading = true;
            self.status = "Загрузка схем…".into();
            Some(Job::LoadPrograms)
        } else {
            None
        }
    }

    fn sync_scheme_selection(&mut self) {
        self.scheme_selected = self
            .programs
            .iter()
            .position(|p| p.id == self.config.process_program_id)
            .unwrap_or(0);
    }

    fn on_scheme_picker_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('s') => {
                self.scheme_picker_open = false;
                self.update_processes_status_bar();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.programs.is_empty() {
                    self.scheme_selected =
                        (self.scheme_selected + 1).min(self.programs.len() - 1);
                }
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scheme_selected = self.scheme_selected.saturating_sub(1);
                None
            }
            KeyCode::Home => {
                self.scheme_selected = 0;
                None
            }
            KeyCode::End => {
                if !self.programs.is_empty() {
                    self.scheme_selected = self.programs.len() - 1;
                }
                None
            }
            KeyCode::Enter => self.apply_selected_scheme(),
            KeyCode::Char('r') => {
                self.programs_loading = true;
                self.status = "Обновление схем…".into();
                Some(Job::LoadPrograms)
            }
            _ => None,
        }
    }

    fn apply_selected_scheme(&mut self) -> Option<Job> {
        let Some(program) = self.programs.get(self.scheme_selected) else {
            return None;
        };
        let id = program.id.clone();
        if id == self.config.process_program_id && !self.process_filters.is_empty() {
            self.scheme_picker_open = false;
            self.update_processes_status_bar();
            return None;
        }
        self.config.process_program_id = id.clone();
        self.config.process_filter_id = "all".into();
        let _ = self.config.save();
        self.scheme_picker_open = false;
        self.process_filters.clear();
        self.deal_items.clear();
        self.deal_selected = 0;
        self.processes_loaded = false;
        self.process_filters_loading = true;
        self.status = format!("Фильтры схемы «{}»…", self.current_program_title());
        Some(Job::LoadProcessFilters { program_id: id })
    }

    fn open_process_filter_picker(&mut self) -> Option<Job> {
        self.scheme_picker_open = false;
        self.theme_picker_open = false;
        self.logout_confirm_open = false;
        if self.config.process_program_id.is_empty() {
            self.status = "Сначала выберите схему (s)".into();
            return self.open_scheme_picker();
        }
        self.process_filter_picker_open = true;
        self.sync_process_filter_selection();
        if self.process_filters.is_empty() && !self.process_filters_loading {
            let program_id = self.config.process_program_id.clone();
            self.process_filters_loading = true;
            self.status = "Загрузка фильтров процессов…".into();
            Some(Job::LoadProcessFilters { program_id })
        } else {
            None
        }
    }

    fn sync_process_filter_selection(&mut self) {
        self.process_filter_selected = self
            .process_filters
            .iter()
            .position(|f| f.id == self.config.process_filter_id)
            .unwrap_or(0);
    }

    fn on_process_filter_picker_key(&mut self, key: KeyEvent) -> Option<Job> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('f') => {
                self.process_filter_picker_open = false;
                self.update_processes_status_bar();
                None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.process_filters.is_empty() {
                    self.process_filter_selected = (self.process_filter_selected + 1)
                        .min(self.process_filters.len() - 1);
                }
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.process_filter_selected = self.process_filter_selected.saturating_sub(1);
                None
            }
            KeyCode::Home => {
                self.process_filter_selected = 0;
                None
            }
            KeyCode::End => {
                if !self.process_filters.is_empty() {
                    self.process_filter_selected = self.process_filters.len() - 1;
                }
                None
            }
            KeyCode::Enter => self.apply_selected_process_filter(),
            KeyCode::Char('r') => {
                let program_id = self.config.process_program_id.clone();
                self.process_filters_loading = true;
                self.status = "Обновление фильтров процессов…".into();
                Some(Job::LoadProcessFilters { program_id })
            }
            _ => None,
        }
    }

    fn apply_selected_process_filter(&mut self) -> Option<Job> {
        let Some(filter) = self.process_filters.get(self.process_filter_selected) else {
            return None;
        };
        let id = filter.id.clone();
        if id == self.config.process_filter_id {
            self.process_filter_picker_open = false;
            self.update_processes_status_bar();
            return None;
        }
        self.config.process_filter_id = id;
        let _ = self.config.save();
        self.process_filter_picker_open = false;
        self.deal_items.clear();
        self.deal_selected = 0;
        self.deal_loading = true;
        self.status = format!(
            "Процессы · {} · {}…",
            self.current_program_title(),
            self.current_process_filter_title()
        );
        Some(self.load_deals_job(DealLoadKind::Reset, None))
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
            "лента · [{filter}] · {count} · {layout} · {theme} · авто {refresh}{search} · / поиск · Enter · o · Tab чаты · f · t · a · v · r · L · q"
        );
    }

    fn update_chats_status_bar(&mut self) {
        let count = self.chat_items.len();
        let more = if self.chat_loading_more {
            " · +"
        } else if self.chat_has_more {
            " · ↓"
        } else {
            ""
        };
        let search = if self.chat_search.is_empty() {
            String::new()
        } else {
            format!(" · поиск «{}»", self.chat_search)
        };
        self.status = format!(
            "чаты · {count}{more}{search} · / поиск · Space прочитать · Enter открыть · n уведомления · o · Tab процессы · r · L · q"
        );
    }

    fn update_processes_status_bar(&mut self) {
        let count = self.deal_items.len();
        let more = if self.deal_loading_more {
            " · +"
        } else if self.deal_has_more {
            " · ↓"
        } else {
            ""
        };
        let scheme = self.current_program_title();
        let filter = self.current_process_filter_title();
        self.status = format!(
            "процессы · [{scheme}] · [{filter}] · {count}{more} · s схема · f фильтр · Enter · o · Tab лента · r · L · q"
        );
    }

    pub fn current_program_title(&self) -> String {
        self.programs
            .iter()
            .find(|p| p.id == self.config.process_program_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| {
                if self.config.process_program_id.is_empty() {
                    "—".into()
                } else {
                    self.config.process_program_id.clone()
                }
            })
    }

    pub fn current_process_filter_title(&self) -> String {
        self.process_filters
            .iter()
            .find(|f| f.id == self.config.process_filter_id)
            .map(|f| f.display_title().to_string())
            .unwrap_or_else(|| {
                match self.config.process_filter_id.as_str() {
                    "all" => "Все".into(),
                    other if !other.is_empty() => other.to_string(),
                    _ => "Все".into(),
                }
            })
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
                self.chat_items.clear();
                self.chat_selected = 0;
                self.chat_has_more = false;
                self.chat_loading = false;
                self.chat_loading_more = false;
                self.chats_loaded = false;
                self.chat_search_open = false;
                self.chat_search.clear();
                self.chat_search_input.clear();
                self.chat_reading_id = None;
                self.chat_subscribing_id = None;
                self.clear_processes_state();
                self.detail_return = DetailReturn::Feed;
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
            JobResult::ChatsOk {
                kind,
                page,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.chat_loading = false;
                self.chat_loading_more = false;
                self.chats_loaded = true;

                let page_limit = if self.chat_search.is_empty() {
                    CHATS_PAGE_LIMIT
                } else {
                    CHATS_SEARCH_LIMIT
                };
                match kind {
                    ChatLoadKind::Reset => {
                        let regular_count = page
                            .items
                            .iter()
                            .filter(|c| !c.pinned_for_all)
                            .count() as u32;
                        self.chat_has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(regular_count > 0 && regular_count >= page_limit);
                        let stay_top = self.chat_selected == 0;
                        let old_id = self
                            .chat_items
                            .get(self.chat_selected)
                            .map(|c| c.id.clone());
                        self.chat_items = page.items;
                        if stay_top || old_id.is_none() {
                            self.chat_selected = 0;
                        } else if let Some(id) = old_id {
                            self.chat_selected = self
                                .chat_items
                                .iter()
                                .position(|c| c.id == id)
                                .unwrap_or(0);
                        }
                    }
                    ChatLoadKind::More => {
                        self.chat_has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(
                                !page.items.is_empty() && page.items.len() as u32 >= page_limit,
                            );
                        let existing: std::collections::HashSet<_> =
                            self.chat_items.iter().map(|c| c.id.clone()).collect();
                        for item in page.items {
                            if !existing.contains(&item.id) {
                                self.chat_items.push(item);
                            }
                        }
                    }
                }

                if self.screen == Screen::Chats {
                    self.update_chats_status_bar();
                }
                None
            }
            JobResult::ChatsErr {
                message,
                need_login,
            } => {
                self.chat_loading = false;
                self.chat_loading_more = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
            JobResult::ChatReadOk { id, refreshed } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.chat_reading_id = None;
                if let Some(chat) = self.chat_items.iter_mut().find(|c| c.id == id) {
                    chat.unread = false;
                    chat.unread_count = 0;
                }
                if self.screen == Screen::Chats {
                    self.update_chats_status_bar();
                }
                None
            }
            JobResult::ChatReadErr {
                id,
                unread,
                unread_count,
                message,
                need_login,
            } => {
                self.chat_reading_id = None;
                if let Some(chat) = self.chat_items.iter_mut().find(|c| c.id == id) {
                    chat.unread = unread;
                    chat.unread_count = unread_count;
                }
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
            JobResult::TopicSubscribedOk {
                id,
                subscribed,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.chat_subscribing_id = None;
                self.set_topic_subscribed_local(&id, subscribed);
                if self.screen == Screen::Chats {
                    self.update_chats_status_bar();
                } else if self.screen == Screen::Detail {
                    self.update_detail_status();
                }
                None
            }
            JobResult::TopicSubscribedErr {
                id,
                subscribed,
                message,
                need_login,
            } => {
                self.chat_subscribing_id = None;
                self.set_topic_subscribed_local(&id, subscribed);
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
            JobResult::ProgramsOk {
                programs,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.programs_loading = false;
                self.programs = programs;
                if self.programs.is_empty() {
                    self.config.process_program_id.clear();
                    let _ = self.config.save();
                    self.deal_items.clear();
                    self.processes_loaded = true;
                    self.status = "Нет активных схем процессов · s обновить".into();
                    return None;
                }
                if !self
                    .programs
                    .iter()
                    .any(|p| p.id == self.config.process_program_id)
                {
                    self.config.process_program_id = self.programs[0].id.clone();
                    self.config.process_filter_id = "all".into();
                    let _ = self.config.save();
                }
                self.sync_scheme_selection();
                if self.scheme_picker_open {
                    self.status = format!(
                        "Схемы: {} шт. · Enter выбрать · Esc",
                        self.programs.len()
                    );
                    None
                } else {
                    let program_id = self.config.process_program_id.clone();
                    self.process_filters_loading = true;
                    self.status = format!("Фильтры схемы «{}»…", self.current_program_title());
                    Some(Job::LoadProcessFilters { program_id })
                }
            }
            JobResult::ProgramsErr {
                message,
                need_login,
            } => {
                self.programs_loading = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                }
                None
            }
            JobResult::ProcessFiltersOk {
                filters,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.process_filters_loading = false;
                self.process_filters = filters;
                if !self
                    .process_filters
                    .iter()
                    .any(|f| f.id == self.config.process_filter_id)
                {
                    if let Some(all) = self.process_filters.iter().find(|f| f.id == "all") {
                        self.config.process_filter_id = all.id.clone();
                    } else if let Some(first) = self.process_filters.first() {
                        self.config.process_filter_id = first.id.clone();
                    } else {
                        self.config.process_filter_id = "all".into();
                    }
                    let _ = self.config.save();
                }
                self.sync_process_filter_selection();
                if self.process_filter_picker_open {
                    self.status = format!(
                        "Фильтры: {} шт. · Enter выбрать · Esc",
                        self.process_filters.len()
                    );
                    None
                } else if self.scheme_picker_open {
                    None
                } else {
                    self.deal_loading = true;
                    self.status = format!(
                        "Процессы · {} · {}…",
                        self.current_program_title(),
                        self.current_process_filter_title()
                    );
                    Some(self.load_deals_job(DealLoadKind::Reset, None))
                }
            }
            JobResult::ProcessFiltersErr {
                message,
                need_login,
            } => {
                self.process_filters_loading = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                    None
                } else if !self.process_filter_picker_open && !self.scheme_picker_open {
                    self.deal_loading = true;
                    Some(self.load_deals_job(DealLoadKind::Reset, None))
                } else {
                    None
                }
            }
            JobResult::DealsOk {
                kind,
                page,
                refreshed,
            } => {
                if let Some(cfg) = refreshed {
                    self.config = cfg;
                    let _ = self.config.save();
                }
                self.deal_loading = false;
                self.deal_loading_more = false;
                self.processes_loaded = true;

                match kind {
                    DealLoadKind::Reset => {
                        self.deal_has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(
                                !page.items.is_empty()
                                    && page.items.len() as u32 >= DEALS_PAGE_LIMIT,
                            );
                        let stay_top = self.deal_selected == 0;
                        let old_id = self
                            .deal_items
                            .get(self.deal_selected)
                            .map(|d| d.id.clone());
                        self.deal_items = page.items;
                        if stay_top || old_id.is_none() {
                            self.deal_selected = 0;
                        } else if let Some(id) = old_id {
                            self.deal_selected = self
                                .deal_items
                                .iter()
                                .position(|d| d.id == id)
                                .unwrap_or(0);
                        }
                    }
                    DealLoadKind::More => {
                        self.deal_has_more = page
                            .pagination
                            .as_ref()
                            .and_then(|p| p.has_more_next)
                            .unwrap_or(
                                !page.items.is_empty()
                                    && page.items.len() as u32 >= DEALS_PAGE_LIMIT,
                            );
                        let existing: std::collections::HashSet<_> =
                            self.deal_items.iter().map(|d| d.id.clone()).collect();
                        for item in page.items {
                            if !existing.contains(&item.id) {
                                self.deal_items.push(item);
                            }
                        }
                    }
                }

                if self.screen == Screen::Processes {
                    self.update_processes_status_bar();
                }
                None
            }
            JobResult::DealsErr {
                message,
                need_login,
            } => {
                self.deal_loading = false;
                self.deal_loading_more = false;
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
                self.detail_prepend_scroll = false;
                self.detail_prepend_to_top = false;
                let mut detail = detail;
                if detail.content_type == "Topic" {
                    detail.comments.reverse();
                    self.detail_stick_bottom = true;
                    if let Some(chat) = self
                        .chat_items
                        .iter_mut()
                        .find(|c| c.is_topic() && c.id == detail.id)
                    {
                        chat.subscribed = detail.subscribed;
                    }
                } else {
                    self.detail_stick_bottom = false;
                }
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
                self.detail_stick_bottom = false;
                self.detail_prepend_scroll = false;
                self.detail_prepend_to_top = false;
                self.status = message.clone();
                if need_login {
                    self.force_relogin(message);
                } else {
                    self.detail = None;
                    match self.detail_return {
                        DetailReturn::Feed => {
                            self.screen = Screen::Feed;
                            self.update_status_bar();
                        }
                        DetailReturn::Chats => {
                            self.screen = Screen::Chats;
                            self.update_chats_status_bar();
                        }
                        DetailReturn::Processes => {
                            self.screen = Screen::Processes;
                            self.update_processes_status_bar();
                        }
                    }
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
                    if detail.content_type == "Topic" {
                        let mut older: Vec<_> = page
                            .items
                            .into_iter()
                            .filter(|c| !existing.contains(&c.id))
                            .collect();
                        older.reverse();
                        older.append(&mut detail.comments);
                        detail.comments = older;
                        self.detail_prepend_scroll = true;
                    } else {
                        for c in page.items {
                            if !existing.contains(&c.id) {
                                detail.comments.push(c);
                            }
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
                self.detail_prepend_to_top = false;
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
        self.chat_items.clear();
        self.chat_selected = 0;
        self.chat_has_more = false;
        self.chat_loading = false;
        self.chat_loading_more = false;
        self.chats_loaded = false;
        self.chat_search_open = false;
        self.chat_search.clear();
        self.chat_search_input.clear();
        self.chat_reading_id = None;
        self.chat_subscribing_id = None;
        self.clear_processes_state();
        self.detail = None;
        self.detail_return = DetailReturn::Feed;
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

    fn clear_processes_state(&mut self) {
        self.programs.clear();
        self.scheme_picker_open = false;
        self.scheme_selected = 0;
        self.programs_loading = false;
        self.process_filters.clear();
        self.process_filter_picker_open = false;
        self.process_filter_selected = 0;
        self.process_filters_loading = false;
        self.deal_items.clear();
        self.deal_selected = 0;
        self.deal_has_more = false;
        self.deal_loading = false;
        self.deal_loading_more = false;
        self.processes_loaded = false;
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
        Job::LoadChats {
            kind,
            page_after,
            q,
        } => {
            let limit = if q.as_ref().is_some_and(|s| !s.is_empty()) {
                CHATS_SEARCH_LIMIT
            } else {
                CHATS_PAGE_LIMIT
            };
            match client
                .chats(cfg, limit, page_after.as_ref(), q.as_deref())
                .await
            {
                Ok((page, refreshed)) => JobResult::ChatsOk {
                    kind,
                    page,
                    refreshed,
                },
                Err(ApiError::Unauthorized) => JobResult::ChatsErr {
                    message: "Сессия истекла — войдите снова".into(),
                    need_login: true,
                },
                Err(e) => JobResult::ChatsErr {
                    message: format_err(e),
                    need_login: false,
                },
            }
        }
        Job::LoadPrograms => match client.programs(cfg).await {
            Ok((programs, refreshed)) => JobResult::ProgramsOk {
                programs,
                refreshed,
            },
            Err(ApiError::Unauthorized) => JobResult::ProgramsErr {
                message: "Сессия истекла — войдите снова".into(),
                need_login: true,
            },
            Err(e) => JobResult::ProgramsErr {
                message: format_err(e),
                need_login: false,
            },
        },
        Job::LoadProcessFilters { program_id } => {
            match client.process_filters(cfg, &program_id).await {
                Ok((filters, refreshed)) => JobResult::ProcessFiltersOk {
                    filters,
                    refreshed,
                },
                Err(ApiError::Unauthorized) => JobResult::ProcessFiltersErr {
                    message: "Сессия истекла — войдите снова".into(),
                    need_login: true,
                },
                Err(e) => JobResult::ProcessFiltersErr {
                    message: format_err(e),
                    need_login: false,
                },
            }
        }
        Job::LoadDeals { kind, page_after } => {
            let program_id = cfg.process_program_id.clone();
            let filter_id = if cfg.process_filter_id.is_empty() {
                "all".to_string()
            } else {
                cfg.process_filter_id.clone()
            };
            if program_id.is_empty() {
                JobResult::DealsErr {
                    message: "Не выбрана схема процессов".into(),
                    need_login: false,
                }
            } else {
                match client
                    .deals(
                        cfg,
                        &program_id,
                        &filter_id,
                        DEALS_PAGE_LIMIT,
                        page_after.as_ref(),
                    )
                    .await
                {
                    Ok((page, refreshed)) => JobResult::DealsOk {
                        kind,
                        page,
                        refreshed,
                    },
                    Err(ApiError::Unauthorized) => JobResult::DealsErr {
                        message: "Сессия истекла — войдите снова".into(),
                        need_login: true,
                    },
                    Err(e) => JobResult::DealsErr {
                        message: format_err(e),
                        need_login: false,
                    },
                }
            }
        }
        Job::StartChat { employee_id } => match client.start_chat(cfg, &employee_id).await {
            Ok((entity, refreshed_start)) => {
                let cfg_for_detail = refreshed_start.as_ref().unwrap_or(cfg);
                match client.entity_detail(cfg_for_detail, &entity).await {
                    Ok((detail, refreshed_detail)) => JobResult::EntityOk {
                        detail,
                        refreshed: refreshed_detail.or(refreshed_start),
                    },
                    Err(ApiError::Unauthorized) => JobResult::EntityErr {
                        message: "Сессия истекла — войдите снова".into(),
                        need_login: true,
                    },
                    Err(e) => JobResult::EntityErr {
                        message: format_err(e),
                        need_login: false,
                    },
                }
            }
            Err(ApiError::Unauthorized) => JobResult::EntityErr {
                message: "Сессия истекла — войдите снова".into(),
                need_login: true,
            },
            Err(e) => JobResult::EntityErr {
                message: format_err(e),
                need_login: false,
            },
        },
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
        Job::MarkChatRead { id, unread_count } => {
            match client.mark_chat_read(cfg, &id, unread_count).await {
                Ok(refreshed) => JobResult::ChatReadOk { id, refreshed },
                Err(ApiError::Unauthorized) => JobResult::ChatReadErr {
                    id,
                    unread: true,
                    unread_count,
                    message: "Сессия истекла — войдите снова".into(),
                    need_login: true,
                },
                Err(e) => JobResult::ChatReadErr {
                    id,
                    unread: true,
                    unread_count,
                    message: format_err(e),
                    need_login: false,
                },
            }
        }
        Job::SetTopicSubscribed { id, subscribed } => {
            match client.set_topic_subscribed(cfg, &id, subscribed).await {
                Ok(refreshed) => JobResult::TopicSubscribedOk {
                    id,
                    subscribed,
                    refreshed,
                },
                Err(ApiError::Unauthorized) => JobResult::TopicSubscribedErr {
                    id,
                    subscribed: !subscribed,
                    message: "Сессия истекла — войдите снова".into(),
                    need_login: true,
                },
                Err(e) => JobResult::TopicSubscribedErr {
                    id,
                    subscribed: !subscribed,
                    message: format_err(e),
                    need_login: false,
                },
            }
        }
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
