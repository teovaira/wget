//! The library behind the `wget` program. It holds all the logic, so that `main` stays a thin
//! entry point and every part can be tested on its own.

#![allow(unused_variables)]

pub mod app;
pub mod background;
pub mod cli;
pub mod config;
pub mod download;
pub mod error;
pub mod filter;
pub mod mirror;
pub mod output;
pub mod paths;
