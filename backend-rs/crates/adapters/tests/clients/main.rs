//! Clients of outside services, against local stand-ins.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod code_execution;
mod llm;
mod upstream;
mod websearch;
mod youtube;
