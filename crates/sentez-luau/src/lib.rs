//! Luau scripting layer.
//!
//! Layout (add new engine API in the matching place, never in `runtime.rs`):
//!
//! * `api/`        — engine members implemented in Rust, one file per service/class, each
//!   exposing `register(&mut Registry)`. Reflection decides what *exists*;
//!   the registry decides what is *implemented*.
//! * `luau/`       — engine members implemented in Luau (`prelude.luau`: task library,
//!   WaitForChild, TweenService...). Preferred for anything that yields.
//! * `datatypes/`  — Vector3, CFrame, Color3, UDim2, Enum... as Luau userdata.
//! * `instance.rs` — the `Instance` userdata: reflection-driven `__index` / `__newindex`.
//! * `signals.rs`  — `RBXScriptSignal` / `RBXScriptConnection` and the event hub.
//! * `scheduler.rs`— the `task` scheduler (wait / spawn / delay / defer).

mod api;
mod budget;
mod config;
mod convert;
mod datatypes;
mod diagnostics;
mod error_text;
mod feel;
mod files;
mod gameplay;
mod globals;
mod instance;
pub mod joints;
mod log;
mod number_format;
mod physics_step;
mod report;
mod runtime;
mod scheduler;
mod shared;
mod signals;
mod syntax;

pub use api::coverage::{coverage_report, CoverageReport};
pub use budget::{Abort, AbortKind, Budget};
pub use diagnostics::Bridge;
pub use gameplay::user_input_service::proximity_prompt::PromptView;
pub use log::{LogContext, LogKind, LogLine, OutputLog};
pub use report::{FailureStage, ScriptFailure, StartReport};
pub use runtime::{LuauRuntime, RunMode};
pub use syntax::{check_syntax, SyntaxIssue};
