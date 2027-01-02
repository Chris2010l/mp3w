use owo_colors::OwoColorize;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static VERBOSE: OnceLock<AtomicBool> = OnceLock::new();
static LOGGER: OnceLock<Logger> = OnceLock::new();

pub struct Logger;

impl Logger {
    fn verbose_flag() -> &'static AtomicBool {
        VERBOSE.get_or_init(|| AtomicBool::new(false))
    }

    pub fn init_global(verbose: bool) {
        Self::verbose_flag().store(verbose, Ordering::Relaxed);
        let _ = LOGGER.set(Self);
    }

    pub fn global() -> &'static Logger {
        LOGGER.get_or_init(|| Self)
    }

    pub fn is_verbose(&self) -> bool {
        Self::verbose_flag().load(Ordering::Relaxed)
    }

    pub fn info(&self, msg: &str) {
        eprintln!("{} {msg}", "Info:".green())
    }

    pub fn verbose(&self, msg: &str) {
        if self.is_verbose() {
            eprintln!("{} {msg}", "Verbose".cyan())
        }
    }

    pub fn warn(&self, msg: &str) {
        eprintln!("{} {msg}", "Warn:".yellow())
    }

    pub fn error(&self, msg: &str) {
        eprintln!("{} {msg}", "Error:".red())
    }
}

macro_rules! define_log_fns {
    ($(($fn_name:ident, $method:ident)),* $(,)?) => {
        $(
            pub fn $fn_name(msg: &str) {
                Logger::global().$method(msg);
            }
        )*
    };
}

pub fn log_fatal(msg: &str) -> ! {
    Logger::global().error(msg);
    panic!("{msg}");
}

define_log_fns!(
    (log_info, info),
    (log_verbose, verbose),
    (log_warn, warn),
    (log_error, error)
);
