//! Presentation core: the [`Shell`] entity owns the single [`AppState`], drains
//! input batches, runs effects and keeps the theme/i18n globals in sync.

pub(crate) mod actions;
pub(crate) use actions as actions_impl;
mod i18n;

pub use actions::{bind_keys, register_actions};
pub use i18n::{Locale, t, translator};

use gamepad_core::settings::{Debouncer, SettingsRepository};
use gamepad_core::{Action, AppState, Effect, InputEvent};
use gamepad_i18n::I18n;
use gamepad_infra::BackendHandle;
use gamepad_theme::{SystemAppearance, ThemeId};
use gamepad_ui::theme::Theme;
use gpui::{
    App, AppContext, ClickEvent, Context, Entity, FocusHandle, Subscription, Task, WeakEntity,
    Window, WindowAppearance,
};
use std::sync::Arc;
use std::time::Duration;

/// Adapters the shell talks to (composition root wiring).
#[derive(Clone)]
pub struct Services {
    /// Settings persistence.
    pub settings: Arc<dyn SettingsRepository>,
    /// Input backend commands.
    pub backend: BackendHandle,
    /// OS locale at start-up.
    pub os_locale: Option<String>,
}

/// Root entity of the window.
pub struct Shell {
    pub(crate) state: AppState,
    pub(crate) services: Services,
    pub(crate) focus: FocusHandle,
    appearance: SystemAppearance,
    debouncer: Debouncer,
    _input: Task<()>,
    _appearance: Subscription,
}

fn system_appearance(a: WindowAppearance) -> SystemAppearance {
    match a {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => SystemAppearance::Dark,
        WindowAppearance::Light | WindowAppearance::VibrantLight => SystemAppearance::Light,
    }
}

impl Shell {
    /// Creates the shell, starts draining `events` and installs globals.
    pub fn new(
        state: AppState,
        services: Services,
        events: flume::Receiver<InputEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // FR-002-04: drain everything pending, apply in order, notify once.
        let input = cx.spawn(async move |this: WeakEntity<Shell>, cx| {
            while let Ok(first) = events.recv_async().await {
                let mut batch = Vec::with_capacity(64);
                batch.push(first);
                batch.extend(events.try_iter());
                let alive = this.update(cx, |shell, cx| {
                    shell.state.apply_batch(batch);
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        // FR-005-03: follow OS appearance live.
        let appearance = cx.observe_window_appearance(window, |shell, window, cx| {
            shell.appearance = system_appearance(window.appearance());
            shell.sync_globals(cx);
            cx.notify();
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let shell = Self {
            state,
            services,
            focus,
            appearance: system_appearance(window.appearance()),
            debouncer: Debouncer::default(),
            _input: input,
            _appearance: appearance,
        };
        shell.sync_globals(cx);
        shell
    }

    /// Applies an action and runs its effect (FR-007-07).
    pub fn dispatch(&mut self, action: Action, cx: &mut Context<Self>) {
        if let Some(effect) = self.state.apply(action) {
            self.run(effect, cx);
        }
        self.sync_globals(cx);
        cx.notify();
    }

    /// Effective theme.
    pub fn theme_id(&self) -> ThemeId {
        self.state.settings().theme.resolve(self.appearance)
    }

    fn run(&mut self, effect: Effect, cx: &mut Context<Self>) {
        match effect {
            Effect::PersistSettings => {
                // FR-007-05: debounce bursts (slider drags) into one write.
                let generation = self.debouncer.bump();
                cx.spawn(async move |this: WeakEntity<Shell>, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(Debouncer::DELAY_MS))
                        .await;
                    let job = this
                        .update(cx, |shell, _| {
                            shell.debouncer.is_latest(generation).then(|| {
                                (
                                    shell.services.settings.clone(),
                                    shell.state.settings().clone(),
                                )
                            })
                        })
                        .ok()
                        .flatten();
                    if let Some((repo, settings)) = job {
                        let saved = cx
                            .background_executor()
                            .spawn(async move { repo.save(&settings) })
                            .await;
                        if let Err(e) = saved {
                            log::warn!("cannot save settings: {e}");
                        }
                    }
                })
                .detach();
            }
            Effect::Rumble {
                id,
                strong,
                weak,
                duration_ms,
            } => {
                self.services.backend.rumble(id, strong, weak, duration_ms);
            }
        }
    }

    /// Derives theme and language from settings + OS and installs them (SSOT: never stored).
    fn sync_globals(&self, cx: &mut App) {
        Theme::apply(self.theme_id(), cx);
        let i18n = I18n::from_preference(
            self.state.settings().language,
            self.services.os_locale.as_deref(),
        );
        if cx.try_global::<Locale>().map(|l| l.0) != Some(i18n) {
            cx.set_global(Locale(i18n));
            gamepad_ui::font::set_language(i18n.language().code(), cx);
            cx.refresh_windows();
        }
    }
}

/// Cheap handle views use to send actions to the shell.
#[derive(Clone)]
pub struct Dispatch(pub WeakEntity<Shell>);

impl Dispatch {
    /// From the shell entity.
    pub fn new(shell: &Entity<Shell>) -> Self {
        Self(shell.downgrade())
    }

    /// Sends an action.
    pub fn send(&self, action: Action, cx: &mut App) {
        if let Err(e) = self.0.update(cx, |shell, cx| shell.dispatch(action, cx)) {
            log::debug!("shell gone: {e}");
        }
    }

    /// Click handler sending `action`.
    pub fn on_click(
        &self,
        action: Action,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let this = self.clone();
        move |_, _, cx| this.send(action.clone(), cx)
    }
}

/// Builds the shell entity (used by `main`).
pub fn new_shell(
    state: AppState,
    services: Services,
    events: flume::Receiver<InputEvent>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Shell> {
    cx.new(|cx| Shell::new(state, services, events, window, cx))
}
