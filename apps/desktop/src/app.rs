use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::alert::AlertController;
use crate::autostart;
use crate::battery::{self, BatterySnapshot, Subscription};
use crate::config::{self, Config};
use crate::tray::{MenuCommand, Tray};
use nobattery_core::{TriggerEngine, TriggerEvent};

pub struct Args {
    pub help: bool,
    pub fake_battery: Option<u8>,
}

impl Args {
    pub fn parse() -> Self {
        let mut help = false;
        let mut fake_battery = None;
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-h" | "--help" => help = true,
                "--fake-battery" => {
                    fake_battery = iter.next().and_then(|s| s.parse().ok());
                }
                other if other.starts_with("--fake-battery=") => {
                    fake_battery = other.split_once('=').and_then(|(_, v)| v.parse().ok());
                }
                _ => {}
            }
        }
        Self { help, fake_battery }
    }
}

#[derive(Debug)]
pub enum UserEvent {
    Battery(BatterySnapshot),
    Menu(String),
}

pub fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    gtk::init()?;

    let mut builder = EventLoop::<UserEvent>::with_user_event();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory);
        builder.with_default_menu(false);
    }
    let event_loop = builder.build()?;
    let proxy = event_loop.create_proxy();

    let menu_proxy = proxy.clone();
    thread::spawn(move || {
        let rx = tray_icon::menu::MenuEvent::receiver();
        while let Ok(event) = rx.recv() {
            let _ = menu_proxy.send_event(UserEvent::Menu(event.id.as_ref().to_string()));
        }
    });

    let config = config::load();
    let mut app = App {
        proxy,
        engine: TriggerEngine::new(config.trigger()),
        alerts: AlertController::new(&config),
        config,
        args,
        tray: None,
        _subscription: None,
        paused: false,
        last_snap: None,
        started: false,
        pending_menu_reopen: None,
    };

    event_loop.run_app(&mut app)?;
    Ok(())
}

struct App {
    proxy: EventLoopProxy<UserEvent>,
    config: Config,
    args: Args,
    engine: TriggerEngine,
    alerts: AlertController,
    tray: Option<Tray>,
    _subscription: Option<Subscription>,
    paused: bool,
    last_snap: Option<BatterySnapshot>,
    started: bool,
    pending_menu_reopen: Option<Instant>,
}

impl App {
    fn start_services(&mut self) {
        match Tray::new(&self.config, self.paused) {
            Ok(tray) => self.tray = Some(tray),
            Err(err) => eprintln!("nobattery: tray icon failed: {err}"),
        }

        let proxy = self.proxy.clone();
        let on_change: battery::SnapshotFn = Arc::new(move |snap| {
            let _ = proxy.send_event(UserEvent::Battery(snap));
        });
        self._subscription = Some(battery::start(on_change, self.args.fake_battery));
        self.refresh_status();
    }

    fn on_battery(&mut self, event_loop: &ActiveEventLoop, snap: BatterySnapshot) {
        self.last_snap = Some(snap);
        let event = self.engine.evaluate(snap);
        self.handle_trigger(event_loop, event);
        self.refresh_status();
    }

    fn handle_trigger(&mut self, event_loop: &ActiveEventLoop, event: TriggerEvent) {
        match event {
            TriggerEvent::None => {}
            TriggerEvent::CrossedBelow => {
                if !self.paused {
                    self.alerts.start(event_loop);
                }
            }
            TriggerEvent::Recovered => self.alerts.stop(),
        }
    }

    fn on_menu(&mut self, event_loop: &ActiveEventLoop, id: &str) {
        let Some(cmd) = MenuCommand::from_id(id) else {
            return;
        };
        match cmd {
            MenuCommand::Threshold(pct) => {
                self.config.threshold_percent = pct;
                self.persist_and_reeval(event_loop);
            }
            MenuCommand::Sound => {
                self.config.sound = !self.config.sound;
                self.persist();
                if !self.config.sound {
                    crate::alert::sound::stop();
                }
            }
            MenuCommand::Flash => {
                self.config.flash = !self.config.flash;
                self.persist();
                if !self.config.flash {
                    self.alerts.stop_flash();
                }
            }
            MenuCommand::IgnoreCharging => {
                self.config.ignore_when_charging = !self.config.ignore_when_charging;
                self.persist_and_reeval(event_loop);
            }
            MenuCommand::Duration(secs) => {
                self.config.flash_duration_secs = secs;
                self.persist();
            }
            MenuCommand::ChooseSound(name) => {
                self.config.sound_name = name;
                self.config.sound = true;
                self.persist();
                crate::alert::sound::preview(&self.config.sound_name);
                if self.alerts.is_active() {
                    crate::alert::sound::stop();
                    crate::alert::sound::start(&self.config.sound_name);
                }
                self.pending_menu_reopen = Some(Instant::now() + Duration::from_millis(80));
            }
            MenuCommand::Pause => {
                self.paused = !self.paused;
                if self.paused {
                    self.alerts.stop();
                } else if let Some(snap) = self.last_snap {
                    self.engine.set_latched(false);
                    let event = self.engine.evaluate(snap);
                    self.handle_trigger(event_loop, event);
                }
            }
            MenuCommand::Test => self.alerts.start(event_loop),
            MenuCommand::Dismiss => self.alerts.stop(),
            MenuCommand::Autostart => {
                let next = !autostart::is_enabled();
                if let Err(err) = autostart::set_enabled(next) {
                    eprintln!("nobattery: start at login failed: {err}");
                }
            }
            MenuCommand::OpenConfig => {
                let path = config::config_path();
                if !path.exists() {
                    let _ = config::save(&self.config);
                }
                config::open_path(&path);
            }
            MenuCommand::Quit => event_loop.exit(),
        }
        self.sync_tray();
        self.refresh_status();
    }

    fn persist(&mut self) {
        if let Err(err) = config::save(&self.config) {
            eprintln!("nobattery: could not save config: {err}");
        }
        self.alerts.apply_config(&self.config);
    }

    fn persist_and_reeval(&mut self, event_loop: &ActiveEventLoop) {
        self.engine.set_config(self.config.trigger());
        self.persist();
        if let Some(snap) = self.last_snap {
            let event = self.engine.evaluate(snap);
            self.handle_trigger(event_loop, event);
        }
    }

    fn sync_tray(&self) {
        if let Some(tray) = &self.tray {
            tray.sync(&self.config, self.paused);
        }
    }

    fn refresh_status(&self) {
        let Some(tray) = &self.tray else {
            return;
        };
        tray.set_live(
            self.last_snap,
            &self.config,
            self.paused,
            self.alerts.is_active(),
        );
    }

    fn apply_wake_policy(&self, event_loop: &ActiveEventLoop) {
        let alert_wake = self.alerts.next_wake();
        let menu_wake = self.pending_menu_reopen;
        match (alert_wake, menu_wake) {
            (Some(a), Some(b)) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(a.min(b)));
            }
            (Some(a), None) | (None, Some(a)) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(a));
            }
            (None, None) => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        if !self.started {
            self.started = true;
            self.start_services();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            }
            | WindowEvent::CloseRequested => {
                if self.alerts.owns(window_id) {
                    self.alerts.stop();
                    self.apply_wake_policy(event_loop);
                }
            }
            WindowEvent::RedrawRequested => self.alerts.redraw(window_id),
            WindowEvent::Resized(_) => self.alerts.redraw(window_id),
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Battery(snap) => self.on_battery(event_loop, snap),
            UserEvent::Menu(id) => self.on_menu(event_loop, &id),
        }
        self.apply_wake_policy(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(when) = self.pending_menu_reopen {
            if Instant::now() >= when {
                self.pending_menu_reopen = None;
                if let Some(tray) = &self.tray {
                    tray.reopen_menu();
                }
            }
        }
        let alerting = self.alerts.is_active();
        if alerting {
            self.alerts.tick(event_loop);
        }
        if alerting != self.alerts.is_active() {
            self.refresh_status();
        }
        self.apply_wake_policy(event_loop);
    }
}
