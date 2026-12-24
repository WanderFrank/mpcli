mod api;
mod app;
mod config;
mod keys;
mod theme;
mod ui;
mod url;

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use tokio::sync::mpsc;

use api::client::MegaplanClient;
use app::{run_job, App, Job, JobResult};
use config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load().unwrap_or_default();
    let client = MegaplanClient::new()?;
    let mut app = App::new(config, client.clone());

    let mut terminal = setup_terminal()?;
    let (job_tx, mut job_rx) = mpsc::unbounded_channel::<JobResult>();

    if let Some(job) = app.bootstrap_job() {
        spawn_job(app.client.clone(), app.config.clone(), job, job_tx.clone());
        app.filters_loading = true;
        app.loading = true;
    }

    let result = run_loop(&mut terminal, &mut app, &mut job_rx, job_tx).await;
    restore_terminal(&mut terminal)?;
    result
}

async fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    job_rx: &mut mpsc::UnboundedReceiver<JobResult>,
    job_tx: mpsc::UnboundedSender<JobResult>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut tick = tokio::time::interval(Duration::from_millis(200));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        terminal.draw(|frame| ui::draw(frame, app))?;

        if app.should_quit {
            break;
        }

        tokio::select! {
            _ = tick.tick() => {
                while event::poll(Duration::from_millis(0))? {
                    if let Event::Key(key) = event::read()? {
                        if key.kind == KeyEventKind::Press {
                            if let Some(job) = app.on_key(key) {
                                dispatch(app, job, &job_tx);
                            }
                        }
                    }
                }
                if let Some(job) = app.tick_job() {
                    dispatch(app, job, &job_tx);
                }
            }
            Some(result) = job_rx.recv() => {
                if let Some(job) = app.apply_result(result) {
                    dispatch(app, job, &job_tx);
                }
            }
        }
    }
    Ok(())
}

fn dispatch(app: &mut App, job: Job, job_tx: &mpsc::UnboundedSender<JobResult>) {
    match &job {
        Job::LoadFeed { kind, .. } => match kind {
            app::FeedLoadKind::More => app.loading_more = true,
            app::FeedLoadKind::Reset | app::FeedLoadKind::MergeNew => app.loading = true,
        },
        Job::LoadChats { kind, .. } => match kind {
            app::ChatLoadKind::More => app.chat_loading_more = true,
            app::ChatLoadKind::Reset => app.chat_loading = true,
        },
        Job::LoadFilters => {
            app.filters_loading = true;
        }
        Job::LoadPrograms => {
            app.programs_loading = true;
        }
        Job::LoadProcessFilters { .. } => {
            app.process_filters_loading = true;
        }
        Job::LoadDeals { kind, .. } => match kind {
            app::DealLoadKind::More => app.deal_loading_more = true,
            app::DealLoadKind::Reset => app.deal_loading = true,
        },
        Job::LoadEntity { .. } | Job::StartChat { .. } => {
            app.detail_loading = true;
        }
        Job::LoadMoreComments { .. } => {
            app.detail_comments_loading = true;
        }
        Job::MarkChatRead { .. } | Job::SetTopicSubscribed { .. } => {}
        Job::Login { .. } => {
            app.login_busy = true;
        }
    }
    spawn_job(app.client.clone(), app.config.clone(), job, job_tx.clone());
}

fn spawn_job(
    client: MegaplanClient,
    config: Config,
    job: Job,
    job_tx: mpsc::UnboundedSender<JobResult>,
) {
    tokio::spawn(async move {
        let result = run_job(&client, &config, job).await;
        let _ = job_tx.send(result);
    });
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    Ok(Terminal::new(backend)?)
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
