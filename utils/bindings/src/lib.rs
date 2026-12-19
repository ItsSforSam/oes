//! There are a few things we need to keep in sync with userland, such as `errno` values,
//! and any functionality developed in C (non-existent currently)
//!
#![no_std]
#![feature(linkage)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]


pub mod shared;

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
