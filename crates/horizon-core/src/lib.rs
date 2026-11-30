pub mod backend;
pub mod controller;
pub mod diagnostics;
pub mod domain;
pub mod model;
pub mod repository;

#[cfg(windows)]
pub mod supervisor;

#[cfg(windows)]
pub mod worker_ipc;

pub mod completion;
pub mod delivery;
#[cfg(windows)]
pub mod inference;

pub mod telemetry;

#[cfg(windows)]
pub mod benchmark;
