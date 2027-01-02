//! "Window colours": a window of its own, opened from Personalization. Click a part of the preview, pick its colour, apply
//! it to Windows. The WinRust themes can fill every part at once.
use super::*;
use std::cell::RefCell;
use windows_sys::Win32::Graphics::Gdi::{GetStockObject, GetSysColor, SetSysColors};
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS};
use winrust_common::style::{self as st, ALL, PALS};

mod agent;
mod apply;
mod files;
mod model;
mod paint;
mod scene;
mod window;
use model::{Colors, Part};

pub(crate) use agent::{ARG as AGENT_ARG, run as run_agent};
pub(super) use window::open;

fn sc(dpi: i32, v: i32) -> i32 {
    v * dpi / 96
}
