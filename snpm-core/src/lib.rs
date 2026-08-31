mod atomic;
pub mod cache;
pub mod config;
pub mod console;
mod copying;
pub mod error;
pub mod http;
pub mod lifecycle;
pub mod linker;
pub mod lockfile;
pub mod node;
pub mod operations;
pub mod patch;
pub mod platform;
pub mod project;
pub mod protocols;
pub mod registry;
pub mod resolve;
pub mod script_env;
pub mod store;
pub mod version;
pub mod workspace;

pub use config::{HoistingMode, LinkBackend, OfflineMode, SnpmConfig};
pub use error::SnpmError;
pub use project::Project;
pub use workspace::Workspace;

pub type Result<T> = std::result::Result<T, SnpmError>;
